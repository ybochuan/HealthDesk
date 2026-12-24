use super::*;
use crate::error_codes as ec;
use sha2::{Digest, Sha256};
pub const MIGRATE:&str="BEGIN IMMEDIATE;
CREATE TABLE reports(id TEXT PRIMARY KEY,digest TEXT UNIQUE NOT NULL,pdf BLOB NOT NULL,metadata TEXT NOT NULL);
PRAGMA user_version=2; COMMIT;";
const LIMIT: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LabRow {
    pub page: u16,
    pub rect: [u16; 4],
    pub metric: String,
    pub date: String,
    pub value: String,
    pub unit: String,
    pub context: String,
    pub range: String,
    pub flag: String,
    /// OCR recognition confidence (0..=1); absent for PDF.js text-layer candidates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub index: usize,
    pub row: LabRow,
    pub skip: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub operation: String,
    pub index: usize,
    pub expected: usize,
    pub action: String,
    pub row: Option<LabRow>,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    change: Change,
    at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub id: String,
    name: String,
    pages: u16,
    candidates: Vec<LabRow>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    ocr_issues: std::collections::BTreeMap<u16, String>,
    pub decisions: Vec<Decision>,
    #[serde(default)]
    pub revisions: Vec<Revision>,
    // Import time followed by the timestamp of each append-only decision.
    audit: Vec<String>,
}
fn stamp(db: &Connection) -> Result<String> {
    db.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
        r.get(0)
    })
    .storage()
}
fn digest(bytes: &[u8]) -> Result<String> {
    if bytes.len() > LIMIT
        || !bytes.starts_with(b"%PDF-")
        || !bytes[bytes.len().saturating_sub(1024)..]
            .windows(5)
            .any(|w| w == b"%%EOF")
    {
        return Err(ec::REPORT_PDF_INVALID);
    }
    Ok(Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
impl LabRow {
    fn valid(&self, pages: u16) -> bool {
        self.validate(pages, false)
    }
    fn validate(&self, pages: u16, pending: bool) -> bool {
        let [x, y, w, h] = self.rect.map(u32::from);
        self.page > 0
            && self.page <= pages
            && w > 0
            && h > 0
            && x + w <= 1000
            && y + h <= 1000
            && [
                &self.metric,
                &self.unit,
                &self.context,
                &self.range,
                &self.flag,
            ]
            .iter()
            .all(|s| {
                s.trim() == s.as_str()
                    && s.chars().count() <= 96
                    && !s.chars().any(char::is_control)
            })
            && !self.metric.is_empty()
            && !self.unit.is_empty()
            && self
                .confidence
                .is_none_or(|c| c.is_finite() && (0.0..=1.0).contains(&c))
            && decimal(&self.value)
            && ((pending && self.confidence.is_some() && self.date.is_empty())
                || (self.date.len() == 10
                    && NaiveDate::parse_from_str(&self.date, "%Y-%m-%d")
                        .is_ok_and(|d| d.to_string() == self.date)))
    }
}
impl Report {
    fn valid(&self) -> bool {
        if !is_id(&self.id)
            || self.name.trim().is_empty()
            || self.name.chars().count() > 255
            || self.name.contains(['/', '\\'])
            || self.name.chars().any(char::is_control)
            || !(1..=40).contains(&self.pages)
            || self.ocr_issues.iter().any(|(&page, state)| {
                !(1..=self.pages).contains(&page)
                    || !matches!(state.as_str(), "noCandidates" | "failed")
                    || self.candidates.iter().any(|row| row.page == page)
            })
            || self.candidates.len() > 500
            || self.decisions.len() > 500
            || self.audit.len() != 1 + self.decisions.len()
            || !self.candidates.iter().all(|r| r.validate(self.pages, true))
        {
            return false;
        }
        let mut next = self.candidates.len();
        let mut seen = std::collections::HashSet::new();
        for d in &self.decisions {
            if !seen.insert(d.index) || d.index > next || !d.row.validate(self.pages, d.skip) {
                return false;
            }
            if d.index == next {
                if d.skip || next >= 500 {
                    return false;
                }
                next += 1
            } else if d.skip && self.candidates.get(d.index) != Some(&d.row) {
                return false;
            }
        }
        // Reconstruct each row independently. Only a correction may carry new fields.
        let mut states: std::collections::HashMap<_, _> = self
            .decisions
            .iter()
            .filter(|d| !d.skip)
            .map(|d| (d.index, (1usize, false, &d.row)))
            .collect();
        let mut operations = std::collections::HashSet::new();
        for revision in &self.revisions {
            let c = &revision.change;
            let Some((version, voided, current)) = states.get_mut(&c.index) else {
                return false;
            };
            if c.expected != *version
                || !is_id(&c.operation)
                || !operations.insert(&c.operation)
                || c.reason.trim().is_empty()
                || c.reason.chars().count() > 200
                || c.reason.chars().any(char::is_control)
                || chrono::DateTime::parse_from_rfc3339(&revision.at).is_err()
            {
                return false;
            }
            match (c.action.as_str(), *voided, &c.row) {
                ("correct", false, Some(row))
                    if row.valid(self.pages)
                        && row != *current
                        && row.page == current.page
                        && row.rect == current.rect =>
                {
                    *current = row
                }
                ("voidResult", false, None) => *voided = true,
                ("reinstate", true, None) => *voided = false,
                _ => return false,
            }
            *version += 1;
        }
        true
    }
    /// Replay one confirmed row's revisions into its current version, void flag and value.
    pub(super) fn result(&self, index: usize) -> Option<(usize, bool, &LabRow)> {
        let confirmed = self
            .decisions
            .iter()
            .find(|d| d.index == index && !d.skip)?;
        let mut state = (1usize, false, &confirmed.row);
        for revision in &self.revisions {
            let change = &revision.change;
            if change.index != index {
                continue;
            }
            if let Some(row) = &change.row {
                state.2 = row;
            }
            state.1 = change.action == "voidResult";
            state.0 += 1;
        }
        Some(state)
    }
}
fn parse(id: &str, raw: &str) -> Result<Report> {
    let r: Report = serde_json::from_str(raw).map_err(|_| ec::INPUT_INVALID)?;
    if r.id != id || !r.valid() {
        return Err(ec::INPUT_INVALID);
    }
    Ok(r)
}
/// Read metadata for one explicitly selected report from the current member. Never
/// fetch its PDF or enumerate other reports. Bound allocation before reading the TEXT.
pub(super) fn selected_metadata(db: &Connection, id: &str) -> Result<Report> {
    use rusqlite::OptionalExtension;
    let raw: String = db.query_row(
        "SELECT metadata FROM reports WHERE id=?1 AND length(CAST(metadata AS BLOB))<=?2",
        params![id, 8 * 1024 * 1024], |r| r.get(0),
    ).optional().storage()?.ok_or(ec::RECORD_STATE_CONFLICT)?;
    parse(id, &raw)
}
pub(super) fn body_keys(db: &Connection) -> Result<Vec<String>> {
    let mut keys = Vec::new();
    for report in list(db, None)? {
        let mut active = std::collections::BTreeSet::new();
        for d in report.decisions {
            if !d.skip { active.insert(d.index); }
        }
        for r in report.revisions {
            if r.change.action == "voidResult" { active.remove(&r.change.index); }
            else { active.insert(r.change.index); }
        }
        keys.extend(active.into_iter().map(|i|format!("report:{}:{i}",report.id)));
    }
    Ok(keys)
}

pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<Report>> {
    if db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?
        == 1
    {
        return Ok(vec![]);
    }
    let mut q = db
        .prepare("SELECT id,metadata FROM reports ORDER BY rowid")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    let mut result = vec![];
    while let Some(row) = rows.next().storage()? {
        let id: String = row.get(0).storage()?;
        let raw: String = row.get(1).storage()?;
        let report = parse(&id, &raw)?;
        if let Some(target) = copy {
            let bytes = original(db, &id)?;
            target
                .execute(
                    "INSERT INTO reports(id,digest,pdf,metadata) VALUES(?,?,?,?)",
                    params![id, digest(&bytes)?, bytes, raw],
                )
                .storage()?;
        }
        result.push(report)
    }
    result.reverse();
    Ok(result)
}
pub fn check_copy(source: &Connection, target: &Connection, id: &str) -> Result<()> {
    if original(source, id)? != original(target, id)? {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}
fn original(db: &Connection, id: &str) -> Result<Vec<u8>> {
    let (hash, bytes): (String, Vec<u8>) = db
        .query_row(
            "SELECT digest,pdf FROM reports WHERE id=? AND length(pdf)<=?",
            params![id, LIMIT],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| ec::INPUT_INVALID)?;
    if digest(&bytes)? != hash {
        return Err(ec::INPUT_INVALID);
    }
    Ok(bytes)
}
impl Vault {
    pub fn import_pdf(
        &mut self,
        token: &str,
        name: String,
        pages: u16,
        pdf: Vec<u8>,
        candidates: Vec<LabRow>,
        ocr_issues: std::collections::BTreeMap<u16, String>,
    ) -> Result<Report> {
        let guard = self.operation_guard(token)?;
        let tx = self.db(token)?.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
        let hash = digest(&pdf)?;
        let r = Report {
            id: id()?,
            name,
            pages,
            candidates,
            ocr_issues,
            decisions: vec![],
            revisions: vec![],
            audit: vec![stamp(&tx)?],
        };
        if !r.valid() {
            return Err(ec::REPORT_PDF_INPUT_INVALID);
        }
        if tx.execute("INSERT INTO reports(id,digest,pdf,metadata) VALUES(?,?,?,?) ON CONFLICT(digest) DO NOTHING",params![r.id,hash,pdf,serde_json::to_string(&r).storage()?]).storage()?==0{return Err(ec::REPORT_PDF_DUPLICATE)}
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(r)
    }
    pub fn pdf(&mut self, token: &str, id: &str) -> Result<Vec<u8>> {
        let guard = self.operation_guard(token)?;
        let bytes = original(self.db(token)?, id)?;
        guard.check()?;
        Ok(bytes)
    }
    pub fn review(&mut self, token: &str, id: &str, d: Decision) -> Result<Report> {
        self.update_report(token, id, |r, db| {
            if r.decisions.iter().any(|old| old.index == d.index) {
                return Err(ec::RECORD_STATE_CONFLICT);
            }
            r.decisions.push(d);
            r.audit.push(stamp(db)?);
            Ok(true)
        })
    }
    pub fn revise(&mut self, token: &str, id: &str, change: Change) -> Result<Report> {
        self.update_report(token, id, |r, db| {
            if let Some(old) = r
                .revisions
                .iter()
                .find(|v| v.change.operation == change.operation)
            {
                return if old.change == change {
                    Ok(false)
                } else {
                    Err(ec::OPERATION_CONFLICT)
                };
            }
            // State, version and operation mismatches are conflicts; bad field content is input.
            if !is_id(&change.operation) {
                return Err(ec::REPORT_PDF_INPUT_INVALID);
            }
            let Some((version, voided, current)) = r.result(change.index) else {
                return Err(ec::RECORD_STATE_CONFLICT);
            };
            if change.expected != version {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            let allowed = match (change.action.as_str(), voided, &change.row) {
                ("correct", false, Some(row)) => {
                    if row.page != current.page || row.rect != current.rect {
                        return Err(ec::REPORT_PDF_INPUT_INVALID);
                    }
                    true
                }
                ("voidResult", false, None) | ("reinstate", true, None) => true,
                ("correct", false, None)
                | ("voidResult", false, Some(_))
                | ("reinstate", true, Some(_)) => return Err(ec::REPORT_PDF_INPUT_INVALID),
                _ => false,
            };
            if !allowed {
                return Err(ec::RECORD_STATE_CONFLICT);
            }
            r.revisions.push(Revision {
                change,
                at: stamp(db)?,
            });
            Ok(true)
        })
    }
    fn update_report(
        &mut self,
        token: &str,
        id: &str,
        update: impl FnOnce(&mut Report, &Connection) -> Result<bool>,
    ) -> Result<Report> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let raw: String = tx
            .query_row("SELECT metadata FROM reports WHERE id=?", [id], |r| {
                r.get(0)
            })
            .storage()?;
        let mut r = parse(id, &raw)?;
        if !update(&mut r, &tx)? {
            guard.check()?;
            return Ok(r);
        }
        if !r.valid() {
            return Err(ec::REPORT_PDF_INPUT_INVALID);
        }
        tx.execute(
            "UPDATE reports SET metadata=? WHERE id=?",
            params![serde_json::to_string(&r).storage()?, id],
        )
        .storage()?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(r)
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    #[test]
    fn lifecycle_invalidation_before_report_commit_rolls_back() -> Result<()> {
        let root = std::env::temp_dir().join(format!("hd-ia2-report-{}", id()?));
        let result = (|| {
            let barrier = AccessBarrier::new();
            let mut accounts = Accounts::new_with_barrier(root.clone(), barrier.clone())?;
            let pass = "Synthetic report lifecycle!";
            let family = accounts.authenticate("Synthetic family",pass,true)?;
            let session = accounts.enter(&family.token,&family.self_member_id)?;
            let report = accounts.current()?.import_pdf(
                &session.token, "Synthetic report.pdf".into(), 3,
                include_bytes!("../../../p0/fixtures/sample.pdf").to_vec(),
                Vec::new(),Default::default())?;
            // The native signal may change while a writer still owns the connection.
            let returned = accounts.current()?.update_report(&session.token, &report.id, |r,_| {
                r.name = "Should not commit.pdf".into();
                barrier.invalidate();
                Ok(true)
            });
            assert!(matches!(returned, Err(ec::SESSION_LOCKED)));
            assert!(accounts.current().is_err());
            let resumed = accounts.resume_locked(pass)?;
            assert_eq!(resumed.reports,vec![report]);
            Ok(())
        })();
        let _=fs::remove_dir_all(root);
        result
    }
}
