//! Replay source operations independently of the materialized head and links.
use super::*;
use std::collections::BTreeMap;

pub(super) fn lookup(db: &Connection, op: &str) -> Result<Option<Receipt>> {
    let bytes = db
        .query_row(
            "SELECT receipt FROM sport_operation WHERE operation_id=?",
            [op],
            |r| r.get::<_, Vec<u8>>(0),
        )
        .optional()
        .storage()?;
    bytes
        .map(|b| serde_json::from_slice(&b).map_err(|_| BAD))
        .transpose()
}
pub(super) fn origin(db: &Connection, source: &str) -> Result<Receipt> {
    let sql = "SELECT commit_operation_id FROM sport_source
        JOIN sport_import_batch USING(batch_id) WHERE source_id=? AND revision=1";
    let op: String = db
        .query_row(sql, [source], |v| v.get(0))
        .optional()
        .storage()?
        .ok_or(CONFLICT)?;
    lookup(db, &op)?.ok_or(BAD)
}
pub(super) fn head(db: &Connection, activity: &str, before: usize) -> Result<(String, i64)> {
    db.query_row(
        "SELECT primary_source_id,active_event_seq FROM sport_activity_head WHERE activity_id=? AND head_revision=?",
        params![activity, before],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
    .storage()?
    .ok_or(CONFLICT)
}
pub(super) fn overlap(a: &Activity, b: &Activity) -> Result<()> {
    if a.kind != b.kind {
        return Err(BAD);
    }
    let (x, y) = a.range()?;
    let (u, v) = b.range()?;
    if x >= v || y <= u {
        return Err(ec::ACTIVITY_OVERLAP);
    }
    Ok(())
}
pub(super) fn advance(db: &Connection, r: &Receipt, primary: Option<&str>) -> Result<()> {
    let n = db
        .execute(
            "UPDATE sport_activity_head SET primary_source_id=coalesce(?,primary_source_id),
        active_event_seq=?,head_revision=head_revision+1 WHERE activity_id=? AND head_revision=?",
            params![primary, r.seq, r.activity, r.head_before],
        )
        .storage()?;
    if n != 1 {
        return Err(CONFLICT);
    }
    Ok(())
}

fn verify_origin(db: &Connection, r: &Receipt, part: [u8; 32], retired: bool) -> Result<()> {
    let ok = db
        .query_row(
            "SELECT EXISTS(
        SELECT 1 FROM sport_import_batch b
        JOIN sport_source s ON s.batch_id=b.batch_id AND s.file_sha256=b.file_manifest
        JOIN sport_link l ON l.source_id=s.source_id AND l.revision=s.revision
        WHERE b.commit_operation_id=? AND b.batch_id=? AND b.status=? AND b.receipt_sha256=? AND b.format=? AND b.parser_version=1
          AND s.source_id=? AND s.revision=1 AND s.partition_hash=? AND s.file_sha256=? AND s.content_sha256=?
          AND s.stable_record_locator=? AND s.parser_version=1 AND s.source_kind=b.format AND s.precision='s' AND s.quality=0
          AND l.activity_id=? AND l.action=? AND l.status=? AND l.event_seq=?)",
            params![
                r.operation,
                r.batch,
                if retired { "undone" } else { "confirmed" },
                digest(r)?,r.format.name(),
                r.source,
                part,
                r.file,
                r.facts,r.format.locator(),
                r.activity,
                r.action.name(),
                if retired { "retired" } else { "attached" },
                r.seq
            ],
            |v| v.get::<_, bool>(0),
        )
        .storage()?;
    if !ok {
        return Err(BAD);
    }
    ledger::read_facts(db, r)?;
    Ok(())
}

// The head version changes on *every* source action. The activity version changes
// only if the effective summary changes, never for a secondary source alone.
pub(super) fn audit(db: &Connection, profile: &str) -> Result<()> {
    if !installed(db)? {
        return Err(BAD);
    }
    audit_rows(db, profile)
}

pub(super) fn audit_rows(db: &Connection, profile: &str) -> Result<()> {
    let part = ledger::partition(profile)?;
    let events = list(db, None)?;
    let mut groups = BTreeMap::<String, BTreeMap<usize, Receipt>>::new();
    let mut q = db
        .prepare("SELECT operation_id,action,canonical_request_digest,expected_revision,batch_id,target,receipt FROM sport_operation")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    while let Some(v) = rows.next().storage()? {
        let bytes = v.get::<_, Vec<u8>>(6).storage()?;
        let r: Receipt = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
        if serde_json::to_vec(&r).storage()? != bytes
            || r.operation != v.get::<_, String>(0).storage()?
            || r.action.name() != v.get::<_, String>(1).storage()?
            || ledger::request(part, &r)? != v.get::<_, [u8; 32]>(2).storage()?
            || r.expected != v.get::<_, usize>(3).storage()?
            || r.batch != v.get::<_, String>(4).storage()?
            || r.activity != v.get::<_, String>(5).storage()?
            || ![&r.operation, &r.activity, &r.source, &r.batch]
                .iter()
                .all(|s| is_id(s))
            || groups
                .entry(r.activity.clone())
                .or_default()
                .insert(r.head_before, r)
                .is_some()
        {
            return Err(BAD);
        }
    }
    // The accepted formats cannot produce pause or derived intervals.
    if groups.is_empty()
        || db
            .prepare("SELECT 1 FROM sport_interval WHERE kind NOT IN ('lap','segment') OR origin!='SOURCE' OR coverage!='unknown'")
            .storage()?
            .exists([])
            .storage()?
    {
        return Err(BAD);
    }
    let (mut heads, mut sources) = (0usize, 0usize);
    for (activity, history) in groups {
        let mut active = Vec::<&Receipt>::new();
        let mut primary: Option<&Receipt> = None;
        let mut current_seq = 0;
        let mut event_count = 0;
        let mut last_expected = 0;
        for (version, (&before, r)) in history.iter().enumerate() {
            if version != before || r.expected > events.len() || r.expected < last_expected {
                return Err(BAD);
            }
            last_expected = r.expected;
            let old = primary;
            let mut transition = None;
            match r.action {
                Action::Import if before == 0 => {
                    active.push(r);
                    primary = Some(r);
                    transition = Some("create")
                }
                Action::Attach => {
                    overlap(&old.ok_or(BAD)?.projection, &r.projection)?;
                    active.push(r);
                }
                Action::Select | Action::Undo => {
                    let src = *active.iter().find(|s| s.source == r.source).ok_or(BAD)?;
                    if src.format != r.format
                        || src.batch != r.batch
                        || src.projection != r.projection
                        || src.file != r.file
                        || src.facts != r.facts
                        || src.offset != r.offset
                    {
                        return Err(BAD);
                    }
                    let previous = old.ok_or(BAD)?;
                    if r.action == Action::Select {
                        if previous.source == r.source {
                            return Err(BAD);
                        }
                        if previous.projection != r.projection {
                            transition = Some("correct")
                        }
                        primary = Some(src);
                    } else {
                        if active.pop().ok_or(BAD)?.source != r.source {
                            return Err(BAD);
                        }
                        if previous.source == r.source {
                            if !active.is_empty() {
                                return Err(BAD);
                            }
                            primary = None;
                            transition = Some("voidResult")
                        }
                    }
                }
                _ => return Err(BAD),
            }
            if let Some(action) = transition {
                let e = events.get(r.expected).ok_or(BAD)?;
                if e.edit.id != activity
                    || e.edit.operation != r.operation
                    || e.edit.action != action
                    || e.edit.row.as_ref() != primary.map(|s| &s.projection)
                    || e.edit.expected != event_count
                    || r.seq != r.expected as i64 + 1
                {
                    return Err(BAD);
                }
                current_seq = r.seq;
                event_count += 1;
            } else if r.seq != current_seq || r.expected < current_seq as usize {
                return Err(BAD);
            }
            let e = events.get((current_seq - 1) as usize).ok_or(BAD)?;
            if r.event_hash != digest(e)? {
                return Err(BAD);
            }
            let payload: String = db
                .query_row(
                    "SELECT payload FROM activity_events WHERE seq=?",
                    [r.seq],
                    |v| v.get(0),
                )
                .storage()?;
            if serde_json::to_string(e).storage()? != payload {
                return Err(BAD);
            }
        }
        if events.iter().filter(|e| e.edit.id == activity).count() != event_count {
            return Err(CONFLICT);
        }
        for r in history
            .values()
            .filter(|r| matches!(r.action, Action::Import | Action::Attach))
        {
            verify_origin(db, r, part, !active.iter().any(|s| s.source == r.source))?;
            sources += 1;
        }
        if let Some(r) = primary {
            if head(db, &activity, history.len())? != (r.source.clone(), current_seq) {
                return Err(BAD);
            }
            heads += 1;
        }
    }
    for (table, n) in [
        ("sport_activity_head", heads),
        ("sport_import_batch", sources),
        ("sport_source", sources),
        ("sport_session", sources),
        ("sport_link", sources),
    ] {
        if db
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |v| {
                v.get::<_, usize>(0)
            })
            .storage()?
            != n
        {
            return Err(BAD);
        }
    }
    Ok(())
}

impl<V: DerefMut<Target = Vault>> Desk<V> {
    pub(super) fn summary(&mut self, token: &str) -> Result<Vec<(String, i64)>> {
        let guard = self.auth(token)?;
        let db = self.vault.db(token)?;
        audit(db, &self.profile)?;
        let events = list(db, None)?;
        let mut result = vec![];
        for row in ordinary_export_records(&events)? {
            if let Some(source) = db
                .query_row(
                    "SELECT primary_source_id FROM sport_activity_head WHERE activity_id=?",
                    [row.id],
                    |v| v.get(0),
                )
                .optional()
                .storage()?
            {
                result.push((source, row.minutes));
            }
        }
        guard.check()?;
        Ok(result)
    }
    pub(super) fn select(
        &mut self,
        t: &str,
        op: &str,
        source: &str,
        before: usize,
    ) -> Result<Receipt> {
        self.change(t, op, source, before, Action::Select)
    }
    pub(super) fn undo(
        &mut self,
        t: &str,
        op: &str,
        batch: &str,
        before: usize,
    ) -> Result<Receipt> {
        self.change(t, op, batch, before, Action::Undo)
    }
    fn change(
        &mut self,
        t: &str,
        op: &str,
        target: &str,
        before: usize,
        action: Action,
    ) -> Result<Receipt> {
        let guard = self.auth(t)?;
        if !is_id(target) || !is_id(op) {
            return Err(BAD);
        }
        let fault = std::mem::take(&mut self.fault);
        let barrier = self.vault.barrier.clone();
        let tx = self
            .vault
            .db(t)?
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .storage()?;
        audit(&tx, &self.profile)?;
        if let Some(r) = lookup(&tx, op)? {
            if r.action != action
                || r.head_before != before
                || target
                    != if action == Action::Select {
                        &r.source
                    } else {
                        &r.batch
                    }
            {
                return Err(ec::OPERATION_CONFLICT);
            }
            guard.check()?;
            return Ok(r);
        }
        let source = if action == Action::Select {
            target.to_owned()
        } else {
            tx.query_row(
                "SELECT source_id FROM sport_source WHERE batch_id=?",
                [target],
                |v| v.get(0),
            )
            .optional()
            .storage()?
            .ok_or(CONFLICT)?
        };
        let src = origin(&tx, &source)?;
        let (primary, seq) = head(&tx, &src.activity, before)?;
        let mut events = list(&tx, None)?;
        if events.iter().any(|e| e.edit.operation == op) {
            return Err(ec::OPERATION_CONFLICT);
        }
        let mut r = Receipt {
            operation: op.into(),
            head_before: before,
            action,
            seq,
            expected: events.len(),
            ticket_hash: [0; 32],
            ..src
        };
        let current = events.get((seq - 1) as usize).ok_or(BAD)?;
        r.event_hash = digest(current)?;
        let mut update = None;
        if action == Action::Select {
            let attached = tx
                .prepare("SELECT 1 FROM sport_link WHERE source_id=? AND status='attached'")
                .storage()?
                .exists([&source])
                .storage()?;
            if primary == source || !attached {
                return Err(CONFLICT);
            }
            if current.edit.row.as_ref() != Some(&r.projection) {
                update = Some(("correct", Some(r.projection.clone())))
            }
        } else {
            if primary == source {
                if tx
                    .query_row(
                        "SELECT count(*) FROM sport_link WHERE activity_id=? AND status='attached'",
                        [&r.activity],
                        |v| v.get::<_, usize>(0),
                    )
                    .storage()?
                    != 1
                {
                    return Err(CONFLICT);
                }
                update = Some(("voidResult", None))
            }
            let links = tx.execute("UPDATE sport_link SET status='retired' WHERE source_id=? AND status='attached'", [&source]).storage()?;
            let batches = tx
                .execute("UPDATE sport_import_batch SET status='undone' WHERE batch_id=? AND status='confirmed'", [&r.batch])
                .storage()?;
            if links != 1 || batches != 1 {
                return Err(CONFLICT);
            }
        }
        if let Some((kind, row)) = update {
            let mut e = event(&tx, r.activity.clone(), op.into(), r.projection.clone())?;
            e.edit.expected = current.edit.expected + 1;
            e.edit.action = kind.into();
            e.edit.reason = r.batch.clone();
            e.edit.row = row;
            r.event_hash = digest(&e)?;
            events.push(e);
            validate(&events)?;
            insert(&tx, events.last().ok_or(BAD)?)?;
            r.seq = tx.last_insert_rowid();
        }
        if action == Action::Undo && primary == source {
            if tx
                .execute(
                    "DELETE FROM sport_activity_head WHERE activity_id=? AND head_revision=?",
                    params![r.activity, before],
                )
                .storage()?
                != 1
            {
                return Err(CONFLICT);
            }
        } else {
            advance(
                &tx,
                &r,
                (action == Action::Select).then_some(source.as_str()),
            )?
        }
        let now = tx
            .query_row("SELECT unixepoch()", [], |v| v.get(0))
            .storage()?;
        ledger::record(&tx, &r, ledger::partition(&self.profile)?, now)?;
        audit(&tx, &self.profile)?;
        if fault == Fault::AfterReceipt {
            return Err(ec::STORAGE_FAILED);
        }
        if fault == Fault::Revoke {
            barrier.invalidate()
        }
        guard.check()?;
        tx.commit().storage()?;
        if fault == Fault::LostResponse {
            return Err(ec::STORAGE_FAILED);
        }
        guard.check()?;
        Ok(r)
    }
}

// Snapshot source labels in the same native member as the event list.
// Keep identifiers and CAS versions out of all ordinary export payloads.
impl Vault {
    pub(crate) fn sport_export_heads(
        &mut self,
        token: &str,
        session: &crate::Session,
    ) -> Result<BTreeMap<String, (String, String, i64)>> {
        let tx = self.db(token)?.transaction().storage()?;
        let marker: i64 = tx
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .storage()?;
        let tables = tx
            .prepare("SELECT 1 FROM sqlite_schema WHERE type='table' AND name GLOB 'sport_*'")
            .storage()?
            .exists([])
            .storage()?;
        if marker != ISOLATED && !tables {
            return Ok(BTreeMap::new());
        }
        audit(&tx, &session.profile)?;
        if list(&tx, None)? != session.activities {
            return Err(CONFLICT);
        }
        let mut q=tx.prepare("SELECT h.activity_id,s.source_kind,s.source_id,h.head_revision
            FROM sport_activity_head h JOIN sport_source s ON h.primary_source_id=s.source_id AND h.revision=s.revision").storage()?;
        let mut heads = BTreeMap::new();
        let mut rows = q.query([]).storage()?;
        while let Some(r) = rows.next().storage()? {
            heads.insert(
                r.get(0).storage()?,
                (
                    r.get(1).storage()?,
                    r.get(2).storage()?,
                    r.get(3).storage()?,
                ),
            );
        }
        Ok(heads)
    }
}
