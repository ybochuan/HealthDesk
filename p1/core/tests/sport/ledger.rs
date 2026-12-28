use super::*;
use std::collections::BTreeMap;

pub(super) fn partition(profile: &str) -> Result<[u8; 32]> {
    digest(&("sport-v1", "local", "file", profile))
}
pub(super) fn request(partition: [u8; 32], r: &Receipt) -> Result<[u8; 32]> {
    digest(&(
        VERSION,
        partition,
        r.action,
        r.operation.as_str(),
        r.activity.as_str(),
        r.source.as_str(),
        r.batch.as_str(),
        r.file,
        "session/0",
        r.facts,
        r.offset,
        r.expected,
        r.head_before,
        r.ticket_hash,
    ))
}

pub(super) fn record(db: &Connection, r: &Receipt, part: [u8; 32], now: i64) -> Result<()> {
    db.execute(
        "INSERT INTO sport_operation VALUES(?,?,?,?,?,?,?,?)",
        params![
            r.operation,
            r.action.name(),
            request(part, r)?,
            r.expected,
            r.batch,
            r.activity,
            serde_json::to_vec(r).storage()?,
            now
        ],
    )
    .storage()?;
    Ok(())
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
        "INSERT INTO sport_link VALUES(?,?,1,?,?,'attached')",
        params![r.activity, r.source, r.action.name(), r.seq],
    )
    .storage()?;
    if r.action == Action::Import {
        db.execute(
            "INSERT INTO sport_activity_head VALUES(?,?,1,?,1)",
            params![r.activity, r.source, r.seq],
        )
        .storage()?;
    } else {
        sources::advance(db, r, None)?;
    }
    record(db, r, part, now)
}

pub(super) fn receipt(db: &Connection, profile: &str, op: &str) -> Result<Option<Receipt>> {
    if !installed(db)? {
        return Ok(None);
    }
    sources::audit(db, profile)?;
    sources::lookup(db, op)
}

pub(super) fn read(db: &Connection, profile: &str, op: &str) -> Result<Detail> {
    let receipt = receipt(db, profile, op)?.ok_or(BAD)?;
    let facts = read_facts(db, &receipt)?;
    Ok(Detail {
        row: receipt.projection.clone(),
        receipt,
        facts,
    })
}

pub(super) fn read_facts(db: &Connection, r: &Receipt) -> Result<String> {
    let row = &r.projection;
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
    let text = String::from_utf8(facts).map_err(|_| BAD)?;
    let distance_cm = match text.lines().nth(1).ok_or(BAD)? {
        "-" => None,
        line => Some(
            line.split_ascii_whitespace()
                .nth(1)
                .ok_or(BAD)?
                .parse()
                .map_err(|_| BAD)?,
        ),
    };
    let s = fit::Session {
        span: fit::Span {
            start_ms: start,
            end_ms: finish,
            timer_ms: timer,
        },
        distance_cm,
        laps: Vec::new(),
        samples: Vec::new(),
    };
    if project(&s, r.offset)? != *row {
        return Err(BAD);
    }
    Ok(text)
}
