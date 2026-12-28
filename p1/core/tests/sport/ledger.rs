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
        r.format.locator(),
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
    s: &SportSession,
    facts: &str,
    fault: Fault,
) -> Result<()> {
    let blob = serde_json::to_vec(r).storage()?;
    db.execute(
        "INSERT INTO sport_import_batch VALUES(?, ?,1,?,?,'confirmed',?,?)",
        params![
            r.batch,
            now,
            r.format.name(),
            r.file,
            r.operation,
            hash(&blob)
        ],
    )
    .storage()?;
    db.execute(
        "INSERT INTO sport_source VALUES(?,1,?,?,'local','file',?,?,?,1,1,?,'s',0,'file')",
        params![
            r.source,
            r.batch,
            r.format.name(),
            part,
            r.file,
            r.format.locator(),
            r.facts
        ],
    )
    .storage()?;
    let mut lines = facts.split_inclusive('\n');
    let summary = format!("{}{}", lines.next().ok_or(BAD)?, lines.next().ok_or(BAD)?);
    let row = project(s, r.offset)?;
    db.execute(
        "INSERT INTO sport_session VALUES(?,1,?,?,?,?,'confirmed-fixed-offset',?,?,?,?,?,NULL,?)",
        params![
            r.source,
            s.sport,
            s.original,
            s.start,
            s.end,
            r.offset,
            r.offset,
            serde_json::to_vec(&row.midnights).storage()?,
            s.end - s.start,
            s.timer,
            summary.as_bytes()
        ],
    )
    .storage()?;
    let mut ordinals = BTreeMap::new();
    let mut groups = BTreeMap::<&str, Vec<(usize, u64, &str)>>::new();
    let mut index = 0;
    for line in lines {
        let mut fields = line.split_ascii_whitespace();
        let kind = fields.next().ok_or(BAD)?;
        let ms = fields.next().ok_or(BAD)?.parse::<u64>().map_err(|_| BAD)?;
        let third = fields.next().ok_or(BAD)?;
        match kind {
            "lap" | "segment" => {
                let ordinal = ordinals.entry(kind).or_insert(0usize);
                let end = third.parse::<u64>().map_err(|_| BAD)?;
                db.execute(
                    "INSERT INTO sport_interval VALUES(?,1,?,?,?,?,?,'SOURCE','unknown')",
                    params![r.source, kind, *ordinal, ms, end, line.as_bytes()],
                )
                .storage()?;
                *ordinal += 1;
            }
            "point" => {
                groups.entry(third).or_default().push((index, ms, line));
                index += 1;
            }
            _ => return Err(BAD),
        }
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
    let sql="SELECT facts,elapsed_ms,start_utc_ms,end_utc_ms,timer_ms,sport_type,original_sport FROM sport_session
         WHERE source_id=? AND revision=1 AND start_offset=? AND end_offset=? AND active_ms IS NULL
           AND day_boundaries=? AND time_basis='confirmed-fixed-offset'";
    let (mut facts, elapsed, start, finish, timer, sport, original) = db
        .query_row(
            sql,
            params![
                r.source,
                r.offset,
                r.offset,
                serde_json::to_vec(&row.midnights).storage()?
            ],
            |v| {
                Ok((
                    v.get::<_, Vec<u8>>(0)?,
                    v.get::<_, u64>(1)?,
                    v.get::<_, u64>(2)?,
                    v.get::<_, u64>(3)?,
                    v.get::<_, Option<u64>>(4)?,
                    v.get::<_, String>(5)?,
                    v.get::<_, String>(6)?,
                ))
            },
        )
        .storage()?;
    let header = std::str::from_utf8(&facts).map_err(|_| BAD)?;
    let s = SportSession::header(header, r.format, r.offset)?;
    if header.lines().count() != 2
        || !header.ends_with('\n')
        || s.start != start
        || s.end != finish
        || s.timer != timer
        || s.sport != sport
        || s.original != original
        || finish.checked_sub(start) != Some(elapsed)
        || project(&s, r.offset)? != *row
    {
        return Err(BAD);
    }
    let mut intervals = db
        .prepare(
            "SELECT ordinal,start_elapsed_ms,end_elapsed_ms,facts FROM sport_interval
        WHERE source_id=? AND revision=1 AND kind=? ORDER BY ordinal",
        )
        .storage()?;
    for kind in ["lap", "segment"] {
        let required = match r.format {
            Format::Fit => kind == "lap",
            Format::Tcx => true,
            Format::Gpx => kind == "segment",
        };
        let mut rows = intervals.query(params![r.source, kind]).storage()?;
        let mut n = 0;
        let mut end = 0;
        while let Some(v) = rows.next().storage()? {
            let a = v.get::<_, u64>(1).storage()?;
            if !required
                || v.get::<_, usize>(0).storage()? != n
                || a < end
                || ((n == 0 || r.format.is_fit()) && a != end)
            {
                return Err(BAD);
            }
            end = v.get::<_, u64>(2).storage()?;
            let line = v.get::<_, Vec<u8>>(3).storage()?;
            let separator = if kind == "lap" { " " } else { "\n" };
            if !line.starts_with(format!("{kind} {a} {end}{separator}").as_bytes())
                || end <= a
                || end > elapsed
            {
                return Err(BAD);
            }
            facts.extend(line);
            n += 1;
        }
        if required && end != elapsed {
            return Err(BAD);
        }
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
    String::from_utf8(facts).map_err(|_| BAD)
}
