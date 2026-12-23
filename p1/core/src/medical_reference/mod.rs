//! Read-only, public, offline reference content. No member DB, Vault, HTTP, or health records.
//! An updated file may enter `open` only after the updater verifies its signed manifest.
use rusqlite::{Connection, OptionalExtension, MAIN_DB};
use serde_json::{json, Value as V};
use std::{collections::BTreeSet, fs::File, io::Read, path::Path};
use healthdesk::error_codes as ec;

type Res<T> = Result<T, &'static str>;
const INVALID: &str = ec::REFERENCE_INVALID_PACK;
const UNAVAILABLE: &str = ec::INTERNAL_UNAVAILABLE;
const MAX_FILE: usize = 16 * 1024 * 1024;
const APP_ID: u32 = 0x48444d52;
const SCHEMA: &str = include_str!("../../medical-reference/schema.sql");
const BUILTIN: &[u8] = include_bytes!("../../medical-reference/medical-reference.sqlite");

pub struct Catalog {
    db: Connection,
    version: u32,
}
fn yes(v: bool) -> Res<()> {
    if v {
        Ok(())
    } else {
        Err(INVALID)
    }
}
fn parse(raw: &str) -> Res<V> {
    serde_json::from_str(raw).map_err(|_| INVALID)
}
fn text(v: &V, n: usize, empty: bool) -> Res<&str> {
    let s = v.as_str().ok_or(INVALID)?;
    yes(s.len() <= n && (empty || !s.trim().is_empty()) && !s.chars().any(char::is_control))?;
    Ok(s)
}
fn key(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
fn list(v: &V, min: usize, max: usize) -> Res<&Vec<V>> {
    let a = v.as_array().ok_or(INVALID)?;
    yes((min..=max).contains(&a.len()))?;
    Ok(a)
}
fn obj(v: &V, required: &str, optional: &str) -> Res<()> {
    let o = v.as_object().ok_or(INVALID)?;
    yes(required.split(' ').all(|s| o.contains_key(s))
        && o.keys().all(|s| {
            required
                .split(' ')
                .chain(optional.split(' '))
                .any(|k| k == s)
        }))
}
fn source(v: &V, id: &str) -> Res<()> {
    obj(v, "id titleZh titleEn publisher version url locator", "")?;
    yes(key(id) && v["id"].as_str() == Some(id))?;
    for k in ["titleZh", "titleEn", "publisher", "version", "locator"] {
        text(&v[k], 1024, false)?;
    }
    let u = text(&v["url"], 1024, false)?;
    let tail = u.strip_prefix("https://").ok_or(INVALID)?;
    let host = tail.split(['/', '?', '#']).next().ok_or(INVALID)?;
    yes(!host.is_empty()
        && !host.contains('@')
        && !u.contains('\\')
        && !u.chars().any(char::is_whitespace))
}
fn decimal(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let (a, b) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    !a.is_empty()
        && (a == "0" || !a.starts_with('0'))
        && a.bytes().all(|c| c.is_ascii_digit())
        && b.is_none_or(|b| !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit()))
}
// Exact comparison of canonical decimal strings already checked by decimal().
fn decimal_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    fn parts(s: &str) -> (bool, &str, &str) {
        let sign = s.starts_with('-');
        let (int, frac) = s
            .trim_start_matches('-')
            .split_once('.')
            .unwrap_or((s.trim_start_matches('-'), ""));
        let frac = frac.trim_end_matches('0');
        (sign && (int != "0" || !frac.is_empty()), int, frac)
    }
    let (an, ai, af) = parts(a);
    let (bn, bi, bf) = parts(b);
    if an != bn {
        return bn.cmp(&an);
    }
    let cmp = ai.len().cmp(&bi.len()).then(ai.cmp(bi)).then(af.cmp(bf));
    if an {
        cmp.reverse()
    } else {
        cmp
    }
}
fn bound(v: Option<&V>) -> Res<Option<(&str, bool)>> {
    let Some(b) = v else { return Ok(None) };
    obj(b, "value inclusive", "")?;
    let s = text(&b["value"], 32, false)?;
    yes(decimal(s))?;
    Ok(Some((s, b["inclusive"].as_bool().ok_or(INVALID)?)))
}
fn rules(v: &V, id: &str, refs: &BTreeSet<&str>, rule_ids: &mut BTreeSet<String>) -> Res<()> {
    for r in list(v, 0, 128)? {
        obj(r,"id indicatorId status unit requiredContext kind labelZh labelEn noteZh noteEn sourceId locator","lower upper")?;
        let rid = text(&r["id"], 96, false)?;
        yes(key(rid) && rule_ids.insert(rid.to_owned()) && r["indicatorId"].as_str() == Some(id))?;
        let compare = match r["status"].as_str() {
            Some("informational") => false,
            Some("comparable") => true,
            _ => return Err(INVALID),
        };
        yes(matches!(r["kind"].as_str(), Some("interval" | "threshold")))?;
        text(&r["unit"], 128, !compare)?;
        for k in ["labelZh", "labelEn", "noteZh", "noteEn", "locator"] {
            text(&r[k], 8192, false)?;
        }
        yes(refs.contains(r["sourceId"].as_str().ok_or(INVALID)?))?;
        let ctx = r["requiredContext"].as_object().ok_or(INVALID)?;
        yes(ctx.len() <= 32 && (!compare || !ctx.is_empty()))?;
        for (k, v) in ctx {
            yes(key(k))?;
            text(v, 256, false)?;
        }
        let lo = bound(r.get("lower"))?;
        let hi = bound(r.get("upper"))?;
        if let (Some((a, ai)), Some((b, bi))) = (lo, hi) {
            let d = decimal_cmp(a, b);
            yes(d.is_lt() || d.is_eq() && ai && bi)?;
        }
        if compare {
            yes((lo.is_some() || hi.is_some())
                && ((lo.is_some() && hi.is_some()) == (r["kind"] == "interval")))?;
        }
    }
    Ok(())
}
fn indicator(
    v: &V,
    id: &str,
    category: &str,
    lookup: &str,
    sources: &BTreeSet<String>,
    rule_ids: &mut BTreeSet<String>,
) -> Res<()> {
    obj(
        v,
        "id category nameZh nameEn aliases unit summaryZh summaryEn sections sourceIds rules",
        "",
    )?;
    yes(key(id) && key(category) && v["id"] == id && v["category"] == category)?;
    text(&v["unit"], 128, true)?;
    for k in ["summaryZh", "summaryEn"] {
        text(&v[k], 8192, false)?;
    }
    let mut terms = vec![id];
    for k in ["nameZh", "nameEn"] {
        terms.push(text(&v[k], 512, false)?);
    }
    for a in list(&v["aliases"], 0, 80)? {
        terms.push(text(a, 512, false)?);
    }
    let mut seen = BTreeSet::new();
    let mut index = String::from("\x1f");
    for term in terms {
        let t = term.trim().to_ascii_lowercase();
        if seen.insert(t.clone()) {
            index.push_str(&t);
            index.push('\x1f');
        }
    }
    yes(index == lookup)?;
    let mut refs = BTreeSet::new();
    for s in list(&v["sourceIds"], 1, 128)? {
        let s = s.as_str().ok_or(INVALID)?;
        yes(sources.contains(s) && refs.insert(s))?;
    }
    for sec in list(&v["sections"], 1, 64)? {
        obj(sec, "titleZh titleEn bodyZh bodyEn", "")?;
        for k in ["titleZh", "titleEn", "bodyZh", "bodyEn"] {
            text(&sec[k], 8192, false)?;
        }
    }
    rules(&v["rules"], id, &refs, rule_ids)
}

// Search folding is for discovery only. The signed lookup and strict reading-to-indicator
// comparison remain unchanged. Do not discard arbitrary punctuation or infer synonyms.
fn search_fold(s: &str) -> String {
    let mapped: String = s
        .chars()
        .map(|c| match c {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
            '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}' | '\u{2014}' | '\u{2212}' => '-',
            _ => c,
        })
        .flat_map(char::to_lowercase)
        .collect();
    mapped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn search_compact(s: &str) -> String {
    s.chars().filter(|c| *c != ' ' && *c != '-').collect()
}

struct SearchQuery {
    folded: String,
    compact: String,
    words: Vec<String>,
}

impl SearchQuery {
    fn new(q: &str) -> Self {
        let folded = search_fold(q);
        let compact = search_compact(&folded);
        let words = folded
            .split_whitespace()
            .map(search_compact)
            .filter(|w| !w.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Self { folded, compact, words }
    }

    fn rank(&self, lookup: &str) -> Option<u8> {
        if self.folded.is_empty() {
            return Some(0);
        }
        if self.compact.is_empty() {
            return None;
        }
        let mut best = None;
        let mut all_words = vec![false; self.words.len()];
        for raw in lookup.split('\x1f').filter(|v| !v.is_empty()) {
            let folded = search_fold(raw);
            let compact = search_compact(&folded);
            let rank = if folded == self.folded {
                return Some(0);
            } else if compact == self.compact {
                Some(1)
            } else if folded.starts_with(&self.folded) || compact.starts_with(&self.compact) {
                Some(2)
            } else if folded.contains(&self.folded) || compact.contains(&self.compact) {
                Some(3)
            } else {
                None
            };
            if let Some(rank) = rank {
                best = Some(best.map_or(rank, |old: u8| old.min(rank)));
            }
            // A bounded all-word fallback matches only indexed public terms of this same indicator.
            // It never grants an association with a person's reading.
            if (2..=16).contains(&self.words.len()) {
                for (matched, word) in all_words.iter_mut().zip(&self.words) {
                    *matched |= compact.contains(word);
                }
            }
        }
        best.or_else(|| {
            ((2..=16).contains(&self.words.len()) && all_words.iter().all(|v| *v)).then_some(4)
        })
    }
}

impl Catalog {
    pub fn builtin() -> Res<Self> {
        let mut db = Connection::open_in_memory().map_err(|_| UNAVAILABLE)?;
        db.deserialize_bytes(MAIN_DB, BUILTIN)
            .map_err(|_| INVALID)?;
        Self::checked(db)
    }
    pub fn open(path: &Path) -> Res<Self> {
        // A bounded snapshot has no path/URI interpretation, journal, WAL, or later file mutation.
        let f = File::open(path).map_err(|_| UNAVAILABLE)?;
        let m = f.metadata().map_err(|_| UNAVAILABLE)?;
        yes(m.is_file() && (100..=MAX_FILE as u64).contains(&m.len()))?;
        let mut data = Vec::with_capacity(m.len() as usize);
        f.take((MAX_FILE + 1) as u64)
            .read_to_end(&mut data)
            .map_err(|_| UNAVAILABLE)?;
        yes((100..=MAX_FILE).contains(&data.len())
            && data.starts_with(b"SQLite format 3\0")
            && data[18..20] == [1, 1])?;
        let mut db = Connection::open_in_memory().map_err(|_| UNAVAILABLE)?;
        db.deserialize_read_exact(MAIN_DB, &data[..], data.len(), true)
            .map_err(|_| INVALID)?;
        Self::checked(db)
    }
    pub fn validate(path: &Path) -> Res<u32> {
        Ok(Self::open(path)?.version())
    }
    pub fn version(&self) -> u32 {
        self.version
    }
    fn checked(db: Connection) -> Res<Self> {
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")
            .map_err(|_| INVALID)?;
        let num = |sql| {
            db.query_row(sql, [], |r| r.get::<_, u32>(0))
                .map_err(|_| INVALID)
        };
        yes(num("PRAGMA application_id")? == APP_ID && num("PRAGMA user_version")? == 1)?;
        // Require the known materialized schema: reject extra tables, views, triggers or code.
        let expected: BTreeSet<&str> = SCHEMA
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        let actual: BTreeSet<String> = {
            let mut st = db
                .prepare("SELECT sql FROM sqlite_schema")
                .map_err(|_| INVALID)?;
            let rows = st
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|_| INVALID)?;
            rows.collect::<rusqlite::Result<_>>().map_err(|_| INVALID)?
        };
        yes(expected
            .iter()
            .map(|s| s.to_string())
            .collect::<BTreeSet<_>>()
            == actual)?;
        let ok: String = db
            .query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))
            .map_err(|_| INVALID)?;
        yes(ok == "ok" && num("SELECT count(*) FROM meta")? == 1)?;
        let version = num("SELECT version FROM meta WHERE id=1")?;
        yes(version > 0)?;
        for s in [
            "SELECT count(*) FROM sources",
            "SELECT count(*) FROM indicators",
        ] {
            yes((1..=4096).contains(&num(s)?))?;
        }
        let mut refs = BTreeSet::new();
        let mut rule_ids = BTreeSet::new();
        {
            let mut st = db
                .prepare("SELECT id,payload FROM sources")
                .map_err(|_| INVALID)?;
            let mut rows = st.query([]).map_err(|_| INVALID)?;
            while let Some(row) = rows.next().map_err(|_| INVALID)? {
                let id: String = row.get(0).map_err(|_| INVALID)?;
                let raw: String = row.get(1).map_err(|_| INVALID)?;
                source(&parse(&raw)?, &id)?;
                refs.insert(id);
            }
        }
        {
            let mut st = db
                .prepare("SELECT id,category,lookup,payload FROM indicators")
                .map_err(|_| INVALID)?;
            let mut rows = st.query([]).map_err(|_| INVALID)?;
            while let Some(row) = rows.next().map_err(|_| INVALID)? {
                let f = |n| row.get::<_, String>(n).map_err(|_| INVALID);
                indicator(
                    &parse(&f(3)?)?,
                    &f(0)?,
                    &f(1)?,
                    &f(2)?,
                    &refs,
                    &mut rule_ids,
                )?;
            }
        }
        Ok(Self { db, version })
    }
    pub fn metadata(&self) -> Res<V> {
        let mut st = self
            .db
            .prepare("SELECT DISTINCT category FROM indicators ORDER BY category")
            .map_err(|_| INVALID)?;
        let categories = st
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|_| INVALID)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|_| INVALID)?;
        let count = |sql| {
            self.db
                .query_row(sql, [], |r| r.get::<_, i64>(0))
                .map_err(|_| INVALID)
        };
        Ok(
            json!({"schemaVersion":1,"version":self.version,"categories":categories,"indicatorCount":count("SELECT count(*) FROM indicators")?,"sourceCount":count("SELECT count(*) FROM sources")?}),
        )
    }
    pub fn search(&self, q: &str, category: Option<&str>, limit: usize, offset: usize) -> Res<V> {
        let category = category.unwrap_or("");
        if q.len() > 512
            || q.chars().any(char::is_control)
            || (!category.is_empty() && !key(category))
            || offset > 4096
            || !(1..=100).contains(&limit)
        {
            return Err(ec::INPUT_INVALID);
        }
        let query = SearchQuery::new(q);
        // No schema change: reuse the authenticated, validated lookup, filter by bound
        // category and rank at most 4096 rows. Read only the requested summaries.
        let mut st = self.db
            .prepare("SELECT id, lookup FROM indicators WHERE (?1='' OR category=?1)")
            .map_err(|_| INVALID)?;
        let mut rows = st.query([category]).map_err(|_| INVALID)?;
        let mut ranked = vec![];
        while let Some(row) = rows.next().map_err(|_| INVALID)? {
            let lookup: String = row.get(1).map_err(|_| INVALID)?;
            if let Some(rank) = query.rank(&lookup) {
                ranked.push((rank, row.get::<_, String>(0).map_err(|_| INVALID)?));
            }
        }
        ranked.sort_unstable(); // rank, then stable ID for reproducible pagination
        let total = ranked.len();
        let mut items = vec![];
        let mut payload = self.db
            .prepare("SELECT payload FROM indicators WHERE id=?1")
            .map_err(|_| INVALID)?;
        for (_, id) in ranked.iter().skip(offset).take(limit) {
            let raw: String = payload.query_row([id], |r| r.get(0)).map_err(|_| INVALID)?;
            let mut v = parse(&raw)?;
            let o = v.as_object_mut().ok_or(INVALID)?;
            for k in ["sections", "rules", "sourceIds"] {
                o.remove(k);
            }
            items.push(v);
        }
        Ok(json!({"items":items,"total":total}))
    }
    pub fn detail(&self, id: &str) -> Res<V> {
        if !key(id) {
            return Err(ec::INPUT_INVALID);
        }
        let raw = self
            .db
            .query_row("SELECT payload FROM indicators WHERE id=?1", [id], |r| {
                r.get::<_, String>(0)
            })
            .optional()
            .map_err(|_| INVALID)?
            .ok_or(ec::REFERENCE_NOT_FOUND)?;
        let mut v = parse(&raw)?;
        let mut sources = vec![];
        let mut s = self
            .db
            .prepare("SELECT payload FROM sources WHERE id=?1")
            .map_err(|_| INVALID)?;
        for id in list(&v["sourceIds"], 1, 128)? {
            let raw: String = s
                .query_row([id.as_str().ok_or(INVALID)?], |r| r.get(0))
                .map_err(|_| INVALID)?;
            sources.push(parse(&raw)?);
        }
        v["sources"] = V::Array(sources);
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtin_is_public_bilingual_and_readonly() {
        let db = Catalog::builtin().unwrap();
        assert!(db.version() > 0);
        let info = db.metadata().unwrap();
        assert!(info["sourceCount"].as_u64().unwrap() > 0);
        let search = db.search("", None, 1, 0).unwrap();
        assert_eq!(search["items"].as_array().unwrap().len(), 1);
        let summary = &search["items"][0];
        assert!(summary.get("sections").is_none());
        let detail = db.detail(summary["id"].as_str().unwrap()).unwrap();
        assert!(detail["sources"][0]["url"]
            .as_str()
            .unwrap()
            .starts_with("https://"));
        let match_q = db
            .search(summary["nameZh"].as_str().unwrap(), None, 5, 0)
            .unwrap();
        assert_eq!(match_q["items"][0]["id"], summary["id"]);
        assert_eq!(db.search("%_&", None, 5, 0).unwrap()["total"], 0);
        assert!(db.search("\0", None, 1, 0).is_err());
        assert!(db.search("", None, 0, 0).is_err());
        assert!(db
            .db
            .execute("UPDATE meta SET version=version+1", [])
            .is_err());
    }
    #[test]
    fn search_tolerates_fullwidth_spacing_and_punctuation_without_fuzzy_identity() {
        let db = Catalog::builtin().unwrap();
        for (query, id) in [
            ("ＨｂＡ１ｃ", "hba1c"),
            ("Hb A1c", "hba1c"),
            (" LDL C ", "ldl-c"),
            ("LDL–C", "ldl-c"),
            ("糖化　血红蛋白", "hba1c"),
            ("cholesterol LDL", "ldl-c"),
            ("Gamma glutamyl", "ggt"),
            ("HDL C", "hdl-c"),
            ("non HDL C", "non-hdl-c"),
        ] {
            let r = db.search(query, None, 20, 0).unwrap();
            assert_eq!(r["items"][0]["id"], id, "query: {query}");
            assert!(r["items"][0].get("sections").is_none());
        }
        for query in ["%_&", "—", "ldx", "cholesterol urine"] {
            assert_eq!(db.search(query, None, 20, 0).unwrap()["total"], 0, "query: {query}");
        }
        assert_eq!(db.search("LDL C", Some("glycemia"), 20, 0).unwrap()["total"], 0);
        let page1 = db.search("胆固醇", Some("lipids"), 1, 0).unwrap();
        let page2 = db.search("胆固醇", Some("lipids"), 2, 1).unwrap();
        let all = db.search("胆固醇", Some("lipids"), 20, 0).unwrap();
        assert_eq!(page1["total"], all["total"]);
        assert_eq!(page2["total"], all["total"]);
        assert_eq!(page1["items"][0], all["items"][0]);
        assert_eq!(page2["items"][0], all["items"][1]);
        assert_eq!(page2["items"][1], all["items"][2]);
    }
    #[test]
    fn wrong_pack_and_schema_rejected() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE unrelated(x);").unwrap();
        assert!(Catalog::checked(db).is_err());
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(SCHEMA).unwrap();
        db.execute_batch("PRAGMA application_id=1212435794; PRAGMA user_version=1; CREATE VIEW extra AS SELECT 1;").unwrap();
        assert!(Catalog::checked(db).is_err());
    }
    #[test]
    fn active_file_matches_builtin_and_cannot_introduce_an_invalid_index() {
        let dir = std::env::temp_dir().join(format!(
            "hd-medref-store-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("catalog.sqlite");
        std::fs::write(&path, BUILTIN).unwrap();
        let old = Catalog::open(&path).unwrap();
        assert_eq!(
            old.metadata().unwrap(),
            Catalog::builtin().unwrap().metadata().unwrap()
        );
        let db = Connection::open(&path).unwrap();
        db.execute(
            "UPDATE indicators SET lookup='bad' WHERE id=(SELECT min(id) FROM indicators)",
            [],
        )
        .unwrap();
        drop(db);
        assert!(Catalog::validate(&path).is_err());
        // Already active readers keep a genuine immutable snapshot.
        assert_eq!(old.version(), Catalog::builtin().unwrap().version());
        drop(old);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn decimal_comparison_is_exact() {
        assert!(decimal_cmp("10000000000000000", "9999999999999999").is_gt());
        assert!(decimal_cmp("-0.010", "-0.009").is_lt());
        assert!(decimal_cmp("0", "-0.00").is_eq());
    }
}
