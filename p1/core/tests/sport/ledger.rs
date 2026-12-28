use super::*;
use std::collections::BTreeMap;

pub(super) fn partition(profile: &str) -> Result<[u8; 32]> {
    digest(&("sport-v1", "local", "file", profile))
}
fn request(partition: [u8; 32], r: &Receipt) -> Result<[u8; 32]> {
    digest(&(
        "sportImport",
        VERSION,
        partition,
        r.file,
        "session/0",
        r.facts,
        r.offset,
        r.expected,
        r.ticket_hash,
    ))
}

pub(super) fn write(
    db: &Connection,
    r: &Receipt,
    part: [u8; 32],
    now: i64,
    s: &fit::Session,
    facts: &str,
    fault: Fault,
) -> Result<()> {
    let blob = serde_json::to_vec(r).storage()?;
    db.execute(
        "INSERT INTO sport_import_batch VALUES(?, ?,1,'FIT',?,'confirmed',?,?)",
        params![r.batch, now, r.file, r.operation, hash(&blob)],
    )
    .storage()?;
    db.execute("INSERT INTO sport_source VALUES(?,1,?,'FIT','local','file',?,?,'session/0',1,1,?,'s',0,'file')",
        params![r.source,r.batch,part,r.file,r.facts]).storage()?;
    let mut lines = facts.split_inclusive('\n');
    let summary = format!("{}{}", lines.next().ok_or(BAD)?, lines.next().ok_or(BAD)?);
    let row = project(s, r.offset)?;
    db.execute("INSERT INTO sport_session VALUES(?,1,'CYCLING','2',?,?,'confirmed-fixed-offset',?,?,?,?,?,NULL,?)",
        params![r.source,s.span.start_ms,s.span.end_ms,r.offset,r.offset,serde_json::to_vec(&row.midnights).storage()?,
        s.span.end_ms-s.span.start_ms,s.span.timer_ms,summary.as_bytes()]).storage()?;
    for (ordinal, lap) in s.laps.iter().enumerate() {
        db.execute(
            "INSERT INTO sport_interval VALUES(?,1,'lap',?,?,?,?,'SOURCE','unknown')",
            params![
                r.source,
                ordinal,
                lap.start_ms - s.span.start_ms,
                lap.end_ms - s.span.start_ms,
                lines.next().ok_or(BAD)?.as_bytes()
            ],
        )
        .storage()?;
    }
    // Keep the original interleaving index, including missing readings and endpoint points.
    let mut groups = BTreeMap::<&str, Vec<(usize, u64, &str)>>::new();
    for (index, p) in s.samples.iter().enumerate() {
        let line = lines.next().ok_or(BAD)?;
        let metric = line.split_ascii_whitespace().nth(2).ok_or(BAD)?;
        groups
            .entry(metric)
            .or_default()
            .push((index, p.at_ms - s.span.start_ms, line));
    }
    if lines.next().is_some() {
        return Err(BAD);
    }
    for (metric, points) in groups {
        for (n, chunk) in points.chunks(256).enumerate() {
            let payload = serde_json::to_vec(chunk).storage()?;
            db.execute(
                "INSERT INTO sport_stream_chunk VALUES(?,1,?,?,?,?,?,1,?,?)",
                params![
                    r.source,
                    metric,
                    n,
                    chunk[0].1,
                    chunk[chunk.len() - 1].1,
                    chunk.len(),
                    payload,
                    hash(&payload)
                ],
            )
            .storage()?;
        }
    }
    if fault == Fault::AfterSource {
        return Err(ec::STORAGE_FAILED);
    }
    db.execute(
        "INSERT INTO sport_link VALUES(?,?,1,'sportImport',?,'attached')",
        params![r.activity, r.source, r.seq],
    )
    .storage()?;
    db.execute(
        "INSERT INTO sport_activity_head VALUES(?,?,1,?,1)",
        params![r.activity, r.source, r.seq],
    )
    .storage()?;
    db.execute(
        "INSERT INTO sport_operation VALUES(?,'sportImport',?,?,?,?,?,?)",
        params![
            r.operation,
            request(part, r)?,
            r.expected,
            r.batch,
            r.activity,
            blob,
            now
        ],
    )
    .storage()?;
    Ok(())
}

pub(super) fn receipt(db: &Connection, profile: &str, op: &str) -> Result<Option<Receipt>> {
    if !installed(db)? {
        return Ok(None);
    }
    let found = db
        .query_row(
            "SELECT receipt,canonical_request_digest FROM sport_operation WHERE operation_id=?",
            [op],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, [u8; 32]>(1)?)),
        )
        .optional()
        .storage()?;
    let Some((bytes, stored)) = found else {
        return Ok(None);
    };
    let r: Receipt = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
    let part = partition(profile)?;
    if r.operation != op || stored != request(part, &r)? {
        return Err(BAD);
    }
    let ok=db.query_row("SELECT EXISTS(
        SELECT 1 FROM sport_operation o
        JOIN sport_import_batch b ON b.commit_operation_id=o.operation_id AND b.batch_id=o.batch_id
        JOIN sport_source s ON s.batch_id=b.batch_id AND s.file_sha256=b.file_manifest
        JOIN sport_link l ON l.source_id=s.source_id AND l.revision=s.revision AND l.activity_id=o.target
        JOIN sport_activity_head h ON h.activity_id=l.activity_id AND h.primary_source_id=s.source_id AND h.revision=s.revision
        WHERE o.operation_id=? AND o.action='sportImport' AND o.expected_revision=? AND o.target=?
          AND b.batch_id=? AND b.status='confirmed' AND b.receipt_sha256=? AND b.format='FIT' AND b.parser_version=1
          AND s.source_id=? AND s.revision=1 AND s.partition_hash=? AND s.file_sha256=? AND s.content_sha256=?
          AND s.stable_record_locator='session/0' AND s.parser_version=1 AND s.source_kind='FIT' AND s.precision='s' AND s.quality=0
          AND l.action='sportImport' AND l.status='attached' AND l.event_seq=? AND h.active_event_seq=l.event_seq AND h.head_revision=1)",
        params![op,r.expected,r.activity,r.batch,hash(&bytes),r.source,part,r.file,r.facts,r.seq],|row|row.get::<_,bool>(0)).storage()?;
    if !ok {
        return Err(BAD);
    }
    Ok(Some(r))
}

pub(super) fn read(db: &Connection, profile: &str, op: &str) -> Result<Detail> {
    let r = receipt(db, profile, op)?.ok_or(BAD)?;
    let events = list(db, None)?;
    let e = events.get(r.expected).ok_or(BAD)?;
    let payload: String = db
        .query_row(
            "SELECT payload FROM activity_events WHERE seq=?",
            [r.seq],
            |row| row.get(0),
        )
        .storage()?;
    if e.edit.id != r.activity
        || e.edit.operation != op
        || e.edit.action != "create"
        || digest(e)? != r.event_hash
        || serde_json::to_string(e).storage()? != payload
    {
        return Err(BAD);
    }
    let row = e.edit.row.clone().ok_or(BAD)?;
    let (mut facts,elapsed,start,finish,timer):(Vec<u8>,u64,u64,u64,u64)=db.query_row(
        "SELECT facts,elapsed_ms,start_utc_ms,end_utc_ms,timer_ms FROM sport_session
         WHERE source_id=? AND revision=1 AND start_offset=? AND end_offset=? AND active_ms IS NULL
           AND day_boundaries=? AND time_basis='confirmed-fixed-offset' AND sport_type='CYCLING' AND original_sport='2'",
        params![r.source,r.offset,r.offset,serde_json::to_vec(&row.midnights).storage()?],
        |v|Ok((v.get(0)?,v.get(1)?,v.get(2)?,v.get(3)?,v.get(4)?))).storage()?;
    let header = format!("v1 CYCLING {start} {finish} Z Z {timer}\n");
    if !facts.starts_with(header.as_bytes()) || finish.checked_sub(start) != Some(elapsed) {
        return Err(BAD);
    }
    let mut laps=db.prepare("SELECT ordinal,start_elapsed_ms,end_elapsed_ms,facts FROM sport_interval
        WHERE source_id=? AND revision=1 AND kind='lap' AND origin='SOURCE' AND coverage='unknown' ORDER BY ordinal").storage()?;
    let mut rows = laps.query([&r.source]).storage()?;
    let mut n = 0;
    let mut end = 0;
    while let Some(v) = rows.next().storage()? {
        let start = v.get::<_, u64>(1).storage()?;
        if v.get::<_, usize>(0).storage()? != n || start != end {
            return Err(BAD);
        }
        end = v.get::<_, u64>(2).storage()?;
        let lap = v.get::<_, Vec<u8>>(3).storage()?;
        if !lap.starts_with(format!("lap {start} {end} ").as_bytes()) {
            return Err(BAD);
        }
        facts.extend(lap);
        n += 1;
    }
    if end != elapsed {
        return Err(BAD);
    }
    let mut stmt=db.prepare("SELECT metric,chunk_no,first_elapsed_ms,last_elapsed_ms,point_count,payload,sha256 FROM sport_stream_chunk WHERE source_id=? AND revision=1 ORDER BY metric,chunk_no").storage()?;
    let mut rows = stmt.query([&r.source]).storage()?;
    let mut points = BTreeMap::new();
    let mut next = BTreeMap::new();
    while let Some(v) = rows.next().storage()? {
        let metric = v.get::<_, String>(0).storage()?;
        let number = next.entry(metric.clone()).or_insert(0usize);
        let blob = v.get::<_, Vec<u8>>(5).storage()?;
        if hash(&blob) != v.get::<_, [u8; 32]>(6).storage()?
            || *number != v.get::<_, usize>(1).storage()?
        {
            return Err(BAD);
        }
        *number += 1;
        let chunk: Vec<(usize, u64, String)> = serde_json::from_slice(&blob).map_err(|_| BAD)?;
        if chunk.len() != v.get::<_, usize>(4).storage()?
            || chunk.first().ok_or(BAD)?.1 != v.get::<_, u64>(2).storage()?
            || chunk.last().ok_or(BAD)?.1 != v.get::<_, u64>(3).storage()?
        {
            return Err(BAD);
        }
        for (index, ms, line) in chunk {
            if index >= 4096
                || ms > elapsed
                || !line.starts_with(&format!("point {ms} {metric} "))
                || points.insert(index, line).is_some()
            {
                return Err(BAD);
            }
        }
    }
    for (i, (index, line)) in points.into_iter().enumerate() {
        if i != index {
            return Err(BAD);
        }
        facts.extend(line.as_bytes());
    }
    if hash(&facts) != r.facts {
        return Err(BAD);
    }
    Ok(Detail {
        receipt: r,
        row,
        facts: String::from_utf8(facts).map_err(|_| BAD)?,
    })
}
