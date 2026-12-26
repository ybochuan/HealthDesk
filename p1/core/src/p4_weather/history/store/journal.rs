use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Hash, serde::Serialize, serde::Deserialize,
)]

pub(crate) enum Kind {
    Measurement,
    Sleep,
    Activity,
}
#[derive(
    Clone, Debug, PartialEq, Eq, Ord, PartialOrd, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub(crate) struct Target {
    pub kind: Kind,
    pub id: String,
    pub revision: usize,
    pub day: String,
}
#[derive(serde::Deserialize)]

enum Change {
    Create,
    Correct,
    VoidResult,
    Reinstate,
    SleepImport,
    SleepLink,
    SleepSelect,
    SleepUndo,
    TcxImport,
    TcxAttach,
    TcxSelect,
    TcxUndo,
}
// The existing health ledgers and W12 DDL use lower camel case. Accept only
// the exact case of the stored tag; IDs and revisions never undergo folding.
fn decode<T: serde::de::DeserializeOwned>(s: &str) -> Result<T> {
    if !s.as_bytes().first().is_some_and(u8::is_ascii_lowercase) {
        return Err(BAD);
    }
    let mut tag = s.to_owned();
    tag[..1].make_ascii_uppercase();
    serde_json::from_value(serde_json::Value::String(tag)).map_err(|_| BAD)
}
fn kind_name(k: Kind) -> Result<String> {
    let mut tag = serde_json::to_value(k)
        .storage()?
        .as_str()
        .ok_or(BAD)?
        .to_owned();
    tag[..1].make_ascii_lowercase();
    Ok(tag)
}
#[derive(Default)]
struct Ledger {
    history: HashSet<Target>,
    current: BTreeMap<(Kind, String), Target>,
}
impl Ledger {
    fn load(db: &Connection) -> Result<Self> {
        let mut out = Self::default();
        let mut days = HashMap::new();
        let mut record = |kind: Kind,
                          id: &str,
                          revision: usize,
                          action: Change,
                          day: Option<&str>|
         -> Result<()> {
            let key = (kind, id.to_owned());
            if !matches!(action, Change::SleepLink | Change::TcxAttach) {
                if let Some(d) = day {
                    days.insert(key.clone(), d.to_owned());
                }
            }
            if matches!(action, Change::VoidResult)
                || day.is_none() && matches!(action, Change::SleepUndo | Change::TcxUndo)
            {
                out.current.remove(&key);
            } else {
                let target = Target {
                    kind,
                    id: id.into(),
                    revision,
                    day: days.get(&key).ok_or(BAD)?.clone(),
                };
                out.history.insert(target.clone());
                out.current.insert(key, target);
            }
            Ok(())
        };
        let entries = crate::read(db)?;
        for e in &entries {
            record(Kind::Measurement, &e.id, 1, Change::Create, Some(&e.date))?;
        }
        for event in crate::daily::list(db, &entries, None)? {
            let e = event.edit;
            record(
                Kind::Measurement,
                &e.row.id,
                e.expected + 1,
                decode(&e.action)?,
                Some(&e.row.date),
            )?;
        }
        for event in crate::sleep::list(db, None)? {
            let (id, rev, action, day) = event.context_revision();
            record(Kind::Sleep, id, rev, decode(action)?, day)?;
        }
        for event in crate::activity::list(db, None)? {
            let (id, rev, action, day) = event.context_revision();
            record(Kind::Activity, id, rev, decode(action)?, day)?;
        }
        Ok(out)
    }
    fn live(&self, t: &Target) -> bool {
        self.current.get(&(t.kind, t.id.clone())) == Some(t)
    }
}
pub(crate) fn capacity(
    s: usize,
    l: usize,
    e: usize,
    active_s: usize,
    active_l: usize,
    on: bool,
) -> bool {
    s <= 4096
        && l <= 20480
        && e <= 65536
        && active_s <= s
        && active_l <= l
        && e + active_s + active_l + usize::from(on) <= 65536
}
pub(crate) fn enabled(db: &Connection) -> Result<bool> {
    db.query_row(
        "SELECT enabled FROM weather_history_settings_v1 WHERE slot=1 AND archive_kind=0",
        [],
        |r| r.get(0),
    )
    .storage()
}
fn target(r: &rusqlite::Row<'_>) -> Result<Target> {
    let rev: String = r.get(4).storage()?;
    let revision = rev.parse::<usize>().map_err(|_| BAD)?;
    if revision == 0 || revision.to_string() != rev {
        return Err(BAD);
    }
    Ok(Target {
        kind: decode(&r.get::<_, String>(2).storage()?)?,
        id: r.get(3).storage()?,
        revision,
        day: r.get(5).storage()?,
    })
}
struct SnapshotState {
    day: String,
    time: i64,
    dead: bool,
    seen: i64,
    revision: i64,
}
struct LinkState {
    snapshot: String,
    created: i64,
    changed: i64,
    actor: String,
    dead: bool,
    seen: u8,
}
#[derive(serde::Deserialize, PartialEq, Eq, Copy, Clone)]

enum Action {
    Enable,
    Disable,
    RestoreDisable,
    Save,
    Void,
    Revive,
    Link,
    Unlink,
}
// Not serde, not an authorization supplied by a renderer or by a manifest.
#[derive(Clone, Copy)]
pub(crate) enum HistoryAccess {
    Read,
    Archive,
    PrivateBackup,
    // Existing Restore has no proved same-account/recipient identity distinction.
    // It can only operate on our unrestricted fixture in its isolated build;
    // require both transfer permissions rather than treating either as authority.
    LegacyRestore,
}

pub(crate) fn verify_all(db: &Connection) -> Result<i64> {
    verify(db, None)
}

pub(crate) fn verify_for_action(db: &Connection, access: HistoryAccess) -> Result<i64> {
    verify(db, Some(access))
}

fn verify(db: &Connection, access: Option<HistoryAccess>) -> Result<i64> {
    if !schema::layout(db)? {
        return Err(BAD);
    }
    let (on, revision): (bool, i64) = db
        .query_row(
            "SELECT enabled,revision FROM weather_history_settings_v1 WHERE slot=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .storage()?;
    let mut snapshots = HashMap::new();
    let mut q = db
        .prepare("SELECT * FROM weather_history_v1 LIMIT 4097")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    while let Some(r) = rows.next().storage()? {
        if snapshots.len() == 4096 {
            return Err(BAD);
        }
        let evidence = validate_row(r)?;
        if let Some(access) = access {
            require_access(evidence, access)?;
        }
        snapshots.insert(
            r.get::<_, String>(0).storage()?,
            SnapshotState {
                day: r.get(6).storage()?,
                time: r.get(9).storage()?,
                dead: r.get(13).storage()?,
                revision: r.get(14).storage()?,
                seen: 0,
            },
        );
    }
    let mut links = HashMap::new();
    let mut q = db
        .prepare("SELECT *,reason_code='manual' FROM weather_context_link_v1 LIMIT 20481")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    let mut ledger = None;
    while let Some(r) = rows.next().storage()? {
        if links.len() == 20480 {
            return Err(BAD);
        }
        if ledger.is_none() {
            ledger = Some(Ledger::load(db)?);
        }
        let t = target(r)?;
        let id: String = r.get(0).storage()?;
        let snapshot: String = r.get(1).storage()?;
        let dead: bool = r.get(6).storage()?;
        if !crate::is_id(&id)
            || !ledger.as_ref().ok_or(BAD)?.history.contains(&t)
            || snapshots.get(&snapshot).ok_or(BAD)?.day != t.day
            || r.get::<_, i64>(7).storage()? != 1 + i64::from(dead)
            || !r.get::<_, bool>(12).storage()?
        {
            return Err(BAD);
        }
        links.insert(
            id,
            LinkState {
                snapshot,
                dead,
                created: r.get(8).storage()?,
                changed: r.get(9).storage()?,
                actor: r.get(10).storage()?,
                seen: 0,
            },
        );
    }
    let mut q=db.prepare("SELECT *,reason_code='manual' AND CASE object_kind
        WHEN 'settings' THEN action_code IN('enable','disable','restoreDisable') AND object_id='1'
        WHEN 'snapshot' THEN action_code IN('save','void','revive')
        WHEN 'link' THEN action_code IN('link','unlink') ELSE 0 END FROM weather_history_event_v1 ORDER BY seq LIMIT 65537").storage()?;
    let mut rows = q.query([]).storage()?;
    let (mut seq, mut rev, mut active, mut left, mut active_s, mut active_l) =
        (0usize, 1i64, false, 0usize, 0usize, 0usize);
    let mut group = None;
    let mut group_snapshot = None;
    while let Some(r) = rows.next().storage()? {
        seq += 1;
        let text = |i: usize| r.get::<_, String>(i).storage();
        let num = |i: usize| r.get::<_, i64>(i).storage();
        let op = text(1)?;
        let actor = text(10)?;
        let id = text(6)?;
        let at = num(9)?;
        let count = r.get::<_, usize>(3).storage()?;
        let action: Action = decode(&text(5)?)?;
        if seq > 65536
            || num(0)? != seq as i64
            || !crate::is_id(&op)
            || !crate::is_id(&actor)
            || !r.get::<_, bool>(12).storage()?
            || !(1..=17).contains(&count)
            || num(8)? != num(7)?.checked_add(1).ok_or(BAD)?
        {
            return Err(BAD);
        }
        if left == 0 {
            if count > 1 && !matches!(action, Action::Save | Action::Link | Action::Unlink)
                || count > 16 && action != Action::Save
            {
                return Err(BAD);
            }
            group = Some((
                op.clone(),
                actor.clone(),
                at,
                count,
                if action == Action::Save {
                    Action::Link
                } else {
                    action
                },
            ));
            group_snapshot = if action == Action::Save {
                Some(id.clone())
            } else {
                None
            };
            left = count;
        }
        let (oid, who, when, n, next) = group.as_ref().ok_or(BAD)?;
        if oid != &op
            || who != &actor
            || *when != at
            || *n != count
            || num(2)? != (count - left) as i64
            || left < count && *next != action
        {
            return Err(BAD);
        }
        left -= 1;
        match action {
            Action::Enable | Action::Disable | Action::RestoreDisable => {
                if num(7)? != rev || active == (action == Action::Enable) {
                    return Err(BAD);
                }
                rev = num(8)?;
                active = !active;
            }
            Action::Save | Action::Void | Action::Revive => {
                let s = snapshots.get_mut(&id).ok_or(BAD)?;
                if num(7)? != s.seen as i64 {
                    return Err(BAD);
                }
                match action {
                    Action::Save if s.seen == 0 && active && s.time == at => active_s += 1,
                    Action::Void if s.seen % 2 == 1 => active_s -= 1,
                    Action::Revive if active && s.seen > 0 && s.seen % 2 == 0 => active_s += 1,
                    _ => return Err(BAD),
                }
                s.seen += 1;
            }
            Action::Link | Action::Unlink => {
                let l = links.get_mut(&id).ok_or(BAD)?;
                if num(7)? != l.seen as i64
                    || group_snapshot.get_or_insert_with(|| l.snapshot.clone()) != &l.snapshot
                {
                    return Err(BAD);
                }
                match action {
                    Action::Link
                        if l.seen == 0
                            && active
                            && snapshots.get(&l.snapshot).ok_or(BAD)?.seen % 2 == 1
                            && l.created == at =>
                    {
                        active_l += 1
                    }
                    Action::Unlink if l.seen == 1 => active_l -= 1,
                    _ => return Err(BAD),
                }
                l.seen += 1;
                if l.seen == 1 + u8::from(l.dead) && (l.changed != at || l.actor != actor) {
                    return Err(BAD);
                }
            }
        }
        if !capacity(
            snapshots.len(),
            links.len(),
            seq,
            active_s,
            active_l,
            active,
        ) {
            return Err(BAD);
        }
    }
    if left != 0
        || rev != revision
        || active != on
        || snapshots
            .values()
            .any(|s| s.seen != s.revision || (s.seen % 2 == 0) != s.dead)
        || links.values().any(|l| l.seen != 1 + u8::from(l.dead))
    {
        return Err(BAD);
    }
    Ok(snapshots.len() as i64)
}

pub(crate) fn setting(
    tx: &Transaction<'_>,
    expected: i64,
    on: bool,
    restore: bool,
    actor: &str,
    time: i64,
) -> Result<()> {
    if on {
        require_fixture_access(HistoryAccess::Archive)?;
        verify_for_action(tx, HistoryAccess::Archive)?;
    } else {
        verify_all(tx)?;
    }
    if restore&&on || tx.execute("UPDATE weather_history_settings_v1 SET enabled=?1,revision=revision+1 WHERE revision=?2 AND enabled<>?1 AND archive_kind=0",params![on,expected]).storage()?!=1{return Err(ec::RECORD_REVISION_CONFLICT)}
    tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?1,0,1,'settings',CASE WHEN ?2 THEN 'enable' WHEN ?3 THEN 'restoreDisable' ELSE 'disable' END,'1',?4,?4+1,?5,?6,'manual')",params![crate::id()?,on,restore,expected,time,actor]).storage()?;
    if on {
        verify_for_action(tx, HistoryAccess::Archive)?;
    } else {
        verify_all(tx)?;
    }
    Ok(())
}
pub(crate) fn validate_targets(db: &Connection, day: &str, targets: &[Target]) -> Result<()> {
    if targets.is_empty() {
        return Ok(());
    }
    if targets.len() > 16 || targets.iter().collect::<HashSet<_>>().len() != targets.len() {
        return Err(BAD);
    }
    let ledger = Ledger::load(db)?;
    if targets.iter().any(|t| t.day != day || !ledger.live(t)) {
        return Err(BAD);
    }
    Ok(())
}
pub(crate) fn attach(
    tx: &Transaction<'_>,
    snapshot: &str,
    targets: &[Target],
    actor: &str,
    time: i64,
) -> Result<Vec<String>> {
    if !(1..=16).contains(&targets.len()) || !enabled(tx)? {
        return Err(BAD);
    }
    require_fixture_access(HistoryAccess::Archive)?;
    verify_for_action(tx, HistoryAccess::Archive)?;
    append_links(tx, snapshot, targets, actor, time, &crate::id()?, 0)
}
pub(super) fn append_links(
    tx: &Transaction<'_>,
    snapshot: &str,
    targets: &[Target],
    actor: &str,
    time: i64,
    op: &str,
    offset: usize,
) -> Result<Vec<String>> {
    let day: String = tx
        .query_row(
            "SELECT city_day FROM weather_history_v1 WHERE snapshot_id=? AND state=0",
            [snapshot],
            |r| r.get(0),
        )
        .storage()?;
    validate_targets(tx, &day, targets)?;
    let mut ids = vec![];
    for (i, t) in targets.iter().enumerate() {
        let id = crate::id()?;
        tx.execute(
            "INSERT INTO weather_context_link_v1 VALUES(?1,?2,?3,?4,?5,?6,0,1,?7,?7,?8,'manual')",
            params![
                id,
                snapshot,
                kind_name(t.kind)?,
                t.id,
                t.revision.to_string(),
                day,
                time,
                actor
            ],
        )
        .storage()?;
        tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?,?,?,'link','link',?,0,1,?,?,'manual')",params![op,i+offset,targets.len()+offset,id,time,actor]).storage()?;
        ids.push(id);
    }
    verify_for_action(tx, HistoryAccess::Archive)?;
    Ok(ids)
}
pub(crate) fn retire(
    tx: &Transaction<'_>,
    id: &str,
    link: bool,
    expected: i64,
    actor: &str,
    time: i64,
) -> Result<()> {
    require_fixture_access(HistoryAccess::Read)?;
    verify_for_action(tx, HistoryAccess::Read)?;
    let changed=if link{
        tx.execute("UPDATE weather_context_link_v1 SET state=1,revision=2,changed_at_ms=?,changed_actor=? WHERE link_id=? AND revision=? AND state=0",params![time,actor,id,expected])
    }else{
        tx.execute("UPDATE weather_history_v1 SET state=1,revision=revision+1 WHERE snapshot_id=? AND revision=? AND state=0",params![id,expected])
    }.storage()?;
    if changed != 1 {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?1,0,1,CASE WHEN ?2 THEN 'link' ELSE 'snapshot' END,CASE WHEN ?2 THEN 'unlink' ELSE 'void' END,?3,?6,?6+1,?4,?5,'manual')",params![crate::id()?,link,id,time,actor,expected]).storage()?;
    verify_for_action(tx, HistoryAccess::Read)?;
    Ok(())
}
pub(crate) fn resolve(db: &Connection, id: &str) -> Result<Option<Target>> {
    require_fixture_access(HistoryAccess::Read)?;
    verify_for_action(db, HistoryAccess::Read)?;
    let mut q=db.prepare("SELECT l.* FROM weather_context_link_v1 l JOIN weather_history_v1 s USING(snapshot_id) WHERE l.link_id=? AND l.state=0 AND s.state=0").storage()?;
    let mut rows = q.query([id]).storage()?;
    let Some(row) = rows.next().storage()? else {
        return Ok(None);
    };
    let t = target(row)?;
    Ok(Ledger::load(db)?.live(&t).then_some(t))
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Query {
    History {
        from: String,
        to: String,
        cities: Vec<String>,
        provider: Option<String>,
        basis: Option<i64>,
    },
    Targets(String),
    Links(String),
    Reverse(Target),
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) enum Item {
    Snapshot {
        id: String,
        day: String,
        at: i64,
        provider: String,
        city: String,
        basis: i64,
        voided: bool,
        revision: i64,
    },
    Target(Target),
    Link {
        id: String,
        snapshot: String,
        target: Target,
        stale: bool,
        unlinked: bool,
        revision: i64,
    },
}
#[derive(Clone)]
enum Key {
    Snapshot(String, i64, String),
    Link(String),
    Target(Kind, String),
}
struct Cursor {
    handle: String,
    session: String,
    query: Query,
    stamp: [i64; 5],
    key: Key,
}
#[derive(Default)]
pub(crate) struct Pages(Option<Cursor>);
fn day(s: &str) -> Result<chrono::NaiveDate> {
    let d = chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| BAD)?;
    if d.to_string() != s {
        return Err(BAD);
    }
    Ok(d)
}
impl Pages {
    pub(crate) fn page(
        &mut self,
        db: &Connection,
        session: &str,
        q: &Query,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<(Vec<Item>, Option<String>)> {
        if !(1..=50).contains(&limit) || session.is_empty() {
            return Err(BAD);
        }
        if !matches!(q, Query::Targets(_)) {
            if let Err(e) = require_fixture_access(HistoryAccess::Read) {
                self.0 = None;
                return Err(e);
            }
        }
        let exists = schema::layout(db)?;
        if !exists && !matches!(q, Query::Targets(_)) {
            return Err(BAD);
        }
        // Validate each delivered projection. Full audit replay remains mandatory
        // for mutation, backup and restore, never once per displayed item.
        // All five ledgers are append-only. This stamp is scoped to the open
        // native session, so a restored database cannot reuse an old cursor.
        let seq = if exists {
            db.query_row(
                "SELECT coalesce(max(seq),0) FROM weather_history_event_v1",
                [],
                |r| r.get::<_, i64>(0),
            )
            .storage()?
        } else {
            0
        };
        let stamp=db.query_row("SELECT ?1,
          (SELECT coalesce(max(seq),0) FROM measurements),(SELECT coalesce(max(seq),0) FROM daily_changes),
          (SELECT coalesce(max(seq),0) FROM sleep_events),(SELECT coalesce(max(seq),0) FROM activity_events)",[seq],
          |r|Ok([r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?])).storage()?;
        let after = if let Some(handle) = cursor {
            Some(
                self.0
                    .as_ref()
                    .filter(|c| {
                        c.handle == handle
                            && c.session == session
                            && c.query == *q
                            && c.stamp == stamp
                    })
                    .ok_or(ec::RECORD_REVISION_CONFLICT)?
                    .key
                    .clone(),
            )
        } else {
            None
        };
        let mut items = Vec::new();
        match q {
            Query::History {
                from,
                to,
                cities,
                provider,
                basis,
            } => {
                if !(0..366).contains(&(day(to)? - day(from)?).num_days())
                    || cities.len() > 8
                    || cities.iter().any(|s| {
                        s.is_empty() || s.len() > 16 || !s.bytes().all(|b| b.is_ascii_digit())
                    })
                    || provider
                        .as_ref()
                        .is_some_and(|p| !super::super::super::model::token(p, 64))
                    || basis.is_some_and(|b| !(0..=1).contains(&b))
                {
                    return Err(BAD);
                }
                let (date, time, id) = match after {
                    Some(Key::Snapshot(d, t, i)) => (d, t, i),
                    _ => (to.clone(), i64::MAX, String::new()),
                };
                let mut stmt=db.prepare("SELECT * FROM weather_history_v1
                  WHERE city_day BETWEEN ?1 AND ?2 AND (city_day,applicable_at_ms,snapshot_id)<(?3,?4,?5)
                  AND (?6 IS NULL OR provider_id=?6) AND (?7 IS NULL OR basis=?7)
                  AND (?8='[]' OR city_id IN (SELECT value FROM json_each(?8)))
                  ORDER BY city_day DESC,applicable_at_ms DESC,snapshot_id DESC LIMIT ?9").storage()?;
                let mut rows = stmt
                    .query(params![
                        from,
                        to,
                        date,
                        time,
                        id,
                        provider,
                        basis,
                        serde_json::to_string(cities).storage()?,
                        limit + 1
                    ])
                    .storage()?;
                while let Some(r) = rows.next().storage()? {
                    validate_projection_for_action(r, 0, HistoryAccess::Read)?;
                    items.push(Item::Snapshot {
                        id: r.get(0).storage()?,
                        day: r.get(6).storage()?,
                        at: r.get(7).storage()?,
                        provider: r.get(1).storage()?,
                        city: r.get(4).storage()?,
                        basis: r.get(3).storage()?,
                        voided: r.get(13).storage()?,
                        revision: r.get(14).storage()?,
                    });
                }
            }
            Query::Targets(d) => {
                day(d)?;
                let ledger = Ledger::load(db)?;
                let start = match after {
                    Some(Key::Target(k, id)) => std::ops::Bound::Excluded((k, id)),
                    _ => std::ops::Bound::Unbounded,
                };
                items.extend(
                    ledger
                        .current
                        .range((start, std::ops::Bound::Unbounded))
                        .filter(|(_, t)| &t.day == d)
                        .take(limit + 1)
                        .map(|(_, t)| Item::Target(t.clone())),
                );
            }
            Query::Links(_) | Query::Reverse(_) => {
                let ledger = Ledger::load(db)?;
                let last = match after {
                    Some(Key::Link(s)) => s,
                    _ => String::new(),
                };
                let (sid, kind, record, rev, date) = match q {
                    Query::Links(s) if crate::is_id(s) => (Some(s), None, None, None, None),
                    Query::Reverse(t) if ledger.history.contains(t) => (
                        None,
                        Some(kind_name(t.kind)?),
                        Some(&t.id),
                        Some(t.revision.to_string()),
                        Some(&t.day),
                    ),
                    _ => return Err(BAD),
                };
                let mut stmt=db.prepare("SELECT l.*,s.* FROM weather_context_link_v1 l JOIN weather_history_v1 s USING(snapshot_id)
                    WHERE l.link_id>?1 AND (l.snapshot_id=?2 OR (record_kind=?3 AND record_id=?4 AND expected_source_revision=?5 AND record_day=?6))
                    ORDER BY link_id LIMIT ?7").storage()?;
                let mut rows = stmt
                    .query(params![last, sid, kind, record, rev, date, limit + 1])
                    .storage()?;
                while let Some(r) = rows.next().storage()? {
                    let t = target(r)?;
                    validate_projection_for_action(r, 12, HistoryAccess::Read)?;
                    let unlinked: bool = r.get(6).storage()?;
                    if !ledger.history.contains(&t)
                        || t.day != r.get::<_, String>(18).storage()?
                        || r.get::<_, i64>(7).storage()? != 1 + i64::from(unlinked)
                    {
                        return Err(BAD);
                    }
                    items.push(Item::Link {
                        id: r.get(0).storage()?,
                        snapshot: r.get(1).storage()?,
                        stale: !ledger.live(&t) || r.get::<_, bool>(25).storage()?,
                        target: t,
                        unlinked: r.get(6).storage()?,
                        revision: r.get(7).storage()?,
                    });
                }
            }
        }
        self.0 = None;
        if items.len() > limit {
            items.pop();
            let key = match items.last().ok_or(BAD)? {
                Item::Snapshot { id, day, at, .. } => Key::Snapshot(day.clone(), *at, id.clone()),
                Item::Link { id, .. } => Key::Link(id.clone()),
                Item::Target(t) => Key::Target(t.kind, t.id.clone()),
            };
            self.0 = Some(Cursor {
                handle: crate::id()?,
                session: session.into(),
                query: q.clone(),
                stamp,
                key,
            });
        }
        Ok((items, self.0.as_ref().map(|c| c.handle.clone())))
    }
}

pub(crate) fn revive(
    tx: &Transaction<'_>,
    id: &str,
    expected: i64,
    actor: &str,
    time: i64,
) -> Result<()> {
    require_fixture_access(HistoryAccess::Archive)?;
    verify_for_action(tx, HistoryAccess::Archive)?;
    if !enabled(tx)?||tx.execute("UPDATE weather_history_v1 SET state=0,revision=revision+1 WHERE snapshot_id=? AND revision=? AND state=1",params![id,expected]).storage()?!=1{return Err(ec::RECORD_REVISION_CONFLICT)}
    tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?1,0,1,'snapshot','revive',?2,?3,?3+1,?4,?5,'manual')",params![crate::id()?,id,expected,time,actor]).storage()?;
    verify_for_action(tx, HistoryAccess::Archive)?;
    Ok(())
}
