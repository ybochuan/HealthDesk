//! Append-only, member-scoped R2 ingestion. Only the native account service picks the DB.
//! A source is a claim, not a credential. Slot/alias/mode and the human confirmer are
//! provenance and never a key for matching observations or deciding access.
use crate::{
    error_codes as ec,
    ingest_contract::{self, Group},
    is_id, OperationGuard, Result, Storage,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const BAD: &str = ec::INPUT_INVALID;
const MAX_ROWS: i64 = 50_000;
const MAX_BATCHES: i64 = 4_096;
const MAX_BYTES: i64 = 64 * 1024 * 1024;
const MAX_PACKAGE_ROW: usize = 3 * 1024 * 1024;
const DDL:[(&str,&str);3]=[
 ("r2_receipt","CREATE TABLE r2_receipt(seq INTEGER PRIMARY KEY,ns TEXT NOT NULL,instance TEXT NOT NULL,bid TEXT NOT NULL,payload TEXT NOT NULL CHECK(length(CAST(payload AS BLOB)) BETWEEN 1 AND 3145728),digest BLOB NOT NULL CHECK(length(digest)=32),previous BLOB NOT NULL CHECK(length(previous)=32),UNIQUE(ns,instance,bid)) STRICT"),
 ("r2_fact","CREATE TABLE r2_fact(seq INTEGER PRIMARY KEY,ns TEXT NOT NULL,instance TEXT NOT NULL,ident TEXT NOT NULL,ver INTEGER NOT NULL CHECK(ver>0),receipt INTEGER NOT NULL REFERENCES r2_receipt(seq),pos INTEGER NOT NULL CHECK(pos BETWEEN 0 AND 99),UNIQUE(ns,instance,ident,ver),UNIQUE(receipt,pos)) STRICT"),
 ("r2_head","CREATE TABLE r2_head(id INTEGER PRIMARY KEY CHECK(id=1),receipts INTEGER NOT NULL CHECK(receipts BETWEEN 0 AND 4096),facts INTEGER NOT NULL CHECK(facts BETWEEN 0 AND 50000),bytes INTEGER NOT NULL CHECK(bytes BETWEEN 0 AND 67108864),tail BLOB NOT NULL CHECK(length(tail)=32)) STRICT")
];
/// Not a credential and not a member identifier. Preserved for historical provenance.
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeviceOrigin {
    pub(crate) partition: String,
    pub(crate) generation: u32,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Provenance {
    actor: String,
    member: String,
    package_id: String,
    slot_id: String,
    slot_label: String,
    claimed_mode: String,
    wire_digest: String,
    batch_digest: String,
    received_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    device: Option<DeviceOrigin>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    batch: Value,
    projections: Vec<Value>,
    labels: Vec<Label>,
    provenance: Provenance,
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum Label {
    Inserted,
    Revised,
    Unchanged,
}
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IngestReceipt {
    pub batch_id: String,
    pub replayed: bool,
    pub inserted: u32,
    pub revised: u32,
    pub unchanged: u32,
}
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IngestHistoryRow {
    pub seq: i64,
    pub source_namespace: String,
    pub source_instance: String,
    pub slot_id: String,
    pub slot_label: String,
    pub claimed_mode: String,
    pub submitter_verified: bool,
    pub device_bound: bool,
    pub batch_id: String,
    pub version: i64,
    pub received_at: String,
    pub event: Value,
    pub projection: Value,
}
#[derive(PartialEq, Default, Debug)]
struct Head {
    receipts: i64,
    facts: i64,
    bytes: i64,
    tail: [u8; 32],
}
impl Head {
    fn append(&mut self, wire: &str, added: i64) -> Result<()> {
        self.receipts = self.receipts.checked_add(1).ok_or(BAD)?;
        self.facts = self.facts.checked_add(added).ok_or(BAD)?;
        self.bytes = self.bytes.checked_add(wire.len() as i64).ok_or(BAD)?;
        if self.receipts > MAX_BATCHES
            || self.facts > MAX_ROWS
            || self.bytes > MAX_BYTES
            || wire.len() > MAX_PACKAGE_ROW
        {
            return Err(ec::INPUT_INVALID);
        }
        self.tail = link(
            self.tail,
            self.receipts,
            self.facts,
            self.bytes,
            wire.len() as i64,
            &Sha256::digest(wire.as_bytes()).into(),
        );
        Ok(())
    }
}
fn link(
    prev: [u8; 32],
    receipts: i64,
    facts: i64,
    total_bytes: i64,
    len: i64,
    digest: &[u8; 32],
) -> [u8; 32] {
    Sha256::new()
        .chain_update(prev)
        .chain_update(receipts.to_be_bytes())
        .chain_update(facts.to_be_bytes())
        .chain_update(total_bytes.to_be_bytes())
        .chain_update(len.to_be_bytes())
        .chain_update(digest)
        .finalize()
        .into()
}
fn verified_payload(text: &str, expected: &[u8; 32]) -> Result<Payload> {
    if Sha256::digest(text.as_bytes()).as_slice() != expected {
        return Err(BAD);
    }
    unpack(text)
}
pub(crate) fn marked(raw: i64) -> bool {
    matches!(raw,411..=415|511..=515|611..=615|711..=715) || device_marked(raw)
}
// +1600 only after the first Android receipt, including in restored profiles.
pub(crate) fn manual_marked(raw: i64) -> bool {
    matches!(raw,2811..=2815|2911..=2915|3011..=3015|3111..=3115)
}
pub(crate) fn device_marked(raw: i64) -> bool {
    manual_marked(raw) ||
    matches!(raw,1211..=1215|1311..=1315|1411..=1415|1511..=1515)
}
// Marker follows the first R3 receipt atomically; old versions reject such
// archives even after a clean family-restore has removed every live grant.
fn mark_device(tx: &Connection, manual: bool) -> Result<()> {
    let v = raw(tx)?;
    if !marked(v) || tx.is_autocommit() {
        return Err(BAD);
    }
    if !device_marked(v) {
        tx.pragma_update(None, "user_version", v + 800).storage()?;
    }
    if manual && !manual_marked(v) {
        tx.pragma_update(None, "user_version", raw(tx)? + 1600).storage()?;
    }
    Ok(())
}
fn raw(db: &Connection) -> Result<i64> {
    db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()
}
pub(crate) fn check_schema(db: &Connection, v: i64) -> Result<()> {
    for (name, ddl) in DDL {
        let actual: Option<(String, Option<String>)> = db
            .query_row(
                "SELECT type, sql FROM sqlite_schema WHERE name=? COLLATE NOCASE",
                [name],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .storage()?;
        if marked(v) {
            if actual
                .as_ref()
                .is_none_or(|(t, s)| t != "table" || s.as_deref() != Some(ddl))
            {
                return Err(BAD);
            }
        } else if actual.is_some() {
            return Err(BAD);
        }
    }
    if db.prepare("SELECT 1 FROM sqlite_schema WHERE (lower(name) GLOB 'r2_*' AND lower(name) NOT IN ('r2_receipt','r2_fact','r2_head')) OR (lower(tbl_name) IN('r2_receipt','r2_fact','r2_head') AND (type='trigger' OR(type='index' AND sql IS NOT NULL)))").storage()?.exists([]).storage()?{return Err(BAD)}
    if marked(v) {
        let has_device = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM r2_receipt WHERE ns GLOB ':R3:*')",
                [],
                |r| r.get::<_, bool>(0),
            )
            .storage()?;
        let manual: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM r2_receipt WHERE ns GLOB ':R3:*:*:android.manual.weight')",
            [], |r| r.get(0)
        ).storage()?;
        if has_device != device_marked(v) || manual != manual_marked(v) {
            return Err(BAD);
        }
    }
    Ok(())
}
fn ensure(db: &Connection) -> Result<()> {
    if db.is_autocommit() {
        return Err(BAD);
    }
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        if !matches!(v,11..=15|111..=115|211..=215|311..=315) {
            return Err(BAD);
        }
        for (_, ddl) in DDL {
            db.execute_batch(ddl).storage()?;
        }
        db.execute("INSERT INTO r2_head VALUES(1,0,0,0,zeroblob(32))", [])
            .storage()?;
        db.pragma_update(None, "user_version", v + 400).storage()?;
    }
    Ok(())
}
fn head(db: &Connection) -> Result<Head> {
    let h = db
        .query_row(
            "SELECT receipts,facts,bytes,tail FROM r2_head WHERE id=1",
            [],
            |r| {
                Ok(Head {
                    receipts: r.get(0)?,
                    facts: r.get(1)?,
                    bytes: r.get(2)?,
                    tail: r.get(3)?,
                })
            },
        )
        .map_err(|_| BAD)?;
    let ends:(i64,i64,i64,i64)=db.query_row("SELECT IFNULL((SELECT max(seq) FROM r2_receipt),0),IFNULL((SELECT max(seq) FROM r2_fact),0),(SELECT count(*) FROM r2_receipt),(SELECT count(*) FROM r2_fact)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).storage()?;
    if (h.receipts, h.facts, h.receipts, h.facts) != ends {
        return Err(BAD);
    }
    if h.receipts == 0 {
        if h != Head::default() {
            return Err(BAD);
        }
    } else {
        let (n, sha, prev): (i64, [u8; 32], [u8; 32]) = db
            .query_row(
                "SELECT length(CAST(payload AS BLOB)),digest,previous FROM r2_receipt WHERE seq=?",
                [h.receipts],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .storage()?;
        if link(prev, h.receipts, h.facts, h.bytes, n, &sha) != h.tail {
            return Err(BAD);
        }
    }
    Ok(h)
}
fn hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn strv<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().ok_or(BAD)
}
fn key(batch: &Value) -> Result<(&str, &str, &str)> {
    let s = &batch["source"];
    Ok((
        strv(s, "namespace")?,
        strv(s, "instance")?,
        strv(batch, "batch_id")?,
    ))
}
// ':' cannot start an external R0 namespace. The private storage key does not
// change the original R0 data. Renewing credentials for a binding does not
// duplicate facts. A different binding cannot impersonate the source merely
// by copying its declared namespace/instance. Receipts also bind generation.
fn fact_ns(ns: &str, o: Option<&DeviceOrigin>) -> String {
    o.map_or_else(|| ns.into(), |d| format!(":R3:{}:{}", d.partition, ns))
}
fn receipt_ns(ns: &str, o: Option<&DeviceOrigin>) -> String {
    o.map_or_else(
        || ns.into(),
        |d| format!(":R3:{}:{}:{}", d.partition, d.generation, ns),
    )
}
fn ident(event: &Value) -> Result<String> {
    String::from_utf8(ingest_contract::canonical_bytes(&event["identity"])).map_err(|_| BAD)
}
fn receipt(p: &Payload, replayed: bool) -> Result<IngestReceipt> {
    let mut r = IngestReceipt {
        batch_id: key(&p.batch)?.2.into(),
        replayed,
        inserted: 0,
        revised: 0,
        unchanged: 0,
    };
    for i in &p.labels {
        match i {
            Label::Inserted => r.inserted += 1,
            Label::Revised => r.revised += 1,
            Label::Unchanged => r.unchanged += 1,
        }
    }
    Ok(r)
}
fn unpack(raw: &str) -> Result<Payload> {
    if raw.len() > MAX_PACKAGE_ROW {
        return Err(BAD);
    }
    serde_json::from_str(raw).map_err(|_| BAD)
}
fn existing(db: &Connection, b: &Value, origin: Option<&DeviceOrigin>) -> Result<Option<Payload>> {
    let (ns, inst, id) = key(b)?;
    let raw: Option<(String, [u8; 32], i64)> = db
        .query_row(
            "SELECT payload,digest,seq FROM r2_receipt WHERE ns=? AND instance=? AND bid=?",
            params![receipt_ns(ns, origin), inst, id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .storage()?;
    raw.map(|(s, d, seq)| {
        let prior = verified_payload(&s, &d)?;
        if prior.batch != *b
            || receipt_ns(ns, prior.provenance.device.as_ref()) != receipt_ns(ns, origin)
        {
            return Err(ec::OPERATION_CONFLICT);
        }
        validate_payload(&prior)?;
        verify_positions(db, seq, &prior, true)?;
        Ok(prior)
    })
    .transpose()
}
pub(crate) fn frozen(db: &Connection, b: &Value) -> Result<Option<Vec<Value>>> {
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        return Ok(None);
    }
    head(db)?;
    Ok(existing(db, b, None)?.map(|p| p.projections))
}
struct Decision {
    label: Label,
    version: i64,
    projection: Value,
}
fn classify(
    db: &Connection,
    ns: &str,
    ins: &str,
    before: i64,
    event: &Value,
    new_view: &Value,
) -> Result<Decision> {
    let identity = ident(event)?;
    let old:Option<(i64,String,String)>=db.query_row("SELECT f.ver,json_extract(r.payload,'$.batch.events['||f.pos||']'),json_extract(r.payload,'$.projections['||f.pos||']') FROM r2_fact f JOIN r2_receipt r ON r.seq=f.receipt WHERE f.ns=? AND f.instance=? AND f.ident=? AND f.receipt<? ORDER BY f.ver DESC LIMIT 1",
        params![ns,ins,identity,before],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().storage()?;
    if let Some((n, original, p)) = old {
        let old: Value = serde_json::from_str(&original).map_err(|_| BAD)?;
        if old["identity"] != event["identity"]
            || old["payload"]["kind"] != event["payload"]["kind"]
        {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        if old == *event {
            return Ok(Decision {
                label: Label::Unchanged,
                version: n,
                projection: serde_json::from_str(&p).map_err(|_| BAD)?,
            });
        }
        match (event["revision"].as_u64(), old["revision"].as_u64()) {
            (Some(a), Some(b)) if a > b => Ok(Decision {
                label: Label::Revised,
                version: n.checked_add(1).ok_or(BAD)?,
                projection: new_view.clone(),
            }),
            _ => Err(ec::RECORD_REVISION_CONFLICT),
        }
    } else {
        Ok(Decision {
            label: Label::Inserted,
            version: 1,
            projection: new_view.clone(),
        })
    }
}
// Receipts must still point at their recorded facts. Structurally confirm the index for
// display; exact replay additionally rechecks historical predecessors, including unchanged items.
fn verify_positions(db: &Connection, seq: i64, p: &Payload, deep: bool) -> Result<()> {
    let (source, ins, _) = key(&p.batch)?;
    let native_ns = fact_ns(source, p.provenance.device.as_ref());
    let ns = native_ns.as_str();
    let mut st = db
        .prepare("SELECT ns,instance,ident,ver,pos FROM r2_fact WHERE receipt=? ORDER BY pos")
        .storage()?;
    let mut rows = st.query([seq]).storage()?;
    for (pos, e) in p.batch["events"].as_array().ok_or(BAD)?.iter().enumerate() {
        let expected = if deep {
            Some(classify(db, ns, ins, seq, e, &p.projections[pos])?)
        } else {
            None
        };
        if expected
            .as_ref()
            .is_some_and(|e| e.label != p.labels[pos] || e.projection != p.projections[pos])
        {
            return Err(BAD);
        }
        if p.labels[pos] == Label::Unchanged {
            continue;
        }
        let f = rows.next().storage()?.ok_or(BAD)?;
        let ver = f.get::<_, i64>(3).storage()?;
        if f.get::<_, String>(0).storage()? != ns
            || f.get::<_, String>(1).storage()? != ins
            || f.get::<_, String>(2).storage()? != ident(e)?
            || f.get::<_, usize>(4).storage()? != pos
            || (p.labels[pos] == Label::Inserted) != (ver == 1)
            || expected.is_some_and(|d| d.version != ver)
        {
            return Err(BAD);
        }
    }
    if rows.next().storage()?.is_some() {
        return Err(BAD);
    }
    Ok(())
}
fn valid_prov(o: &Provenance) -> bool {
    let hash = |s: &str| {
        s.len() == 64
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    let opaque = |s: &str| is_id(s) && s.bytes().all(|b| !b.is_ascii_uppercase());
    o.device.as_ref().is_none_or(|d| hash(&d.partition) && d.generation>0)
        && opaque(&o.actor)
        && opaque(&o.member)
        && opaque(&o.package_id)
        && opaque(&o.slot_id)
        && o.slot_label.chars().count() <= 32
        && !o.slot_label.chars().any(|c|c.is_control()||matches!(c,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        && matches!(o.claimed_mode.as_str(), "self" | "delegate")
        && hash(&o.wire_digest)
        && hash(&o.batch_digest)
        && chrono::DateTime::parse_from_rfc3339(&o.received_at).is_ok()
}
fn validate_payload(p: &Payload) -> Result<()> {
    let bytes = ingest_contract::canonical_bytes(&p.batch);
    if (p.provenance.device.is_some() && p.batch["source"]["channel"] != "device_bridge")
        || !valid_prov(&p.provenance)
        || hex(&bytes) != p.provenance.batch_digest
        || ingest_contract::read_history(&bytes, p.provenance.device.is_some())? != p.batch
    {
        return Err(BAD);
    }
    let ev = p.batch["events"].as_array().ok_or(BAD)?;
    if p.projections.len() != ev.len() || p.labels.len() != ev.len() {
        return Err(BAD);
    }
    for (event, v) in ev.iter().zip(&p.projections) {
        check_projection(event, v)?;
    }
    Ok(())
}
include!("ingest_ledger/projection.rs");
fn write_batch(
    db: &Connection,
    h: &mut Head,
    p: &Payload,
    wire: &str,
    dec: &[Decision],
) -> Result<()> {
    let (ns, ins, id) = key(&p.batch)?;
    let first = h.facts;
    let prev = h.tail;
    let digest: [u8; 32] = Sha256::digest(wire.as_bytes()).into();
    h.append(
        wire,
        dec.iter().filter(|d| d.label != Label::Unchanged).count() as i64,
    )?;
    db.execute(
        "INSERT INTO r2_receipt VALUES(?,?,?,?,?,?,?)",
        params![
            h.receipts,
            receipt_ns(ns, p.provenance.device.as_ref()),
            ins,
            id,
            wire,
            digest.as_slice(),
            prev.as_slice()
        ],
    )
    .storage()?;
    let mut seq = first;
    for (i, d) in dec.iter().enumerate() {
        if d.label != Label::Unchanged {
            seq += 1;
            db.execute(
                "INSERT INTO r2_fact VALUES(?,?,?,?,?,?,?)",
                params![
                    seq,
                    fact_ns(ns, p.provenance.device.as_ref()),
                    ins,
                    ident(&p.batch["events"][i])?,
                    d.version,
                    h.receipts,
                    i as i64
                ],
            )
            .storage()?;
        }
    }
    let n = db
        .execute(
            "UPDATE r2_head SET receipts=?,facts=?,bytes=?,tail=? WHERE id=1",
            params![h.receipts, h.facts, h.bytes, h.tail.as_slice()],
        )
        .storage()?;
    if n != 1 {
        return Err(BAD);
    }
    Ok(())
}
pub(crate) fn commit(
    db: &mut Connection,
    guard: &OperationGuard,
    group: &Group,
    actor: &str,
    member: &str,
) -> Result<IngestReceipt> {
    guard.check()?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .storage()?;
    let outcome = commit_tx(&tx, guard, group, actor, member, None)?;
    guard.check()?;
    tx.commit().storage()?;
    guard.check()?;
    Ok(outcome)
}
// Both mobile delivery and file confirmation use the same member transaction.
// A native delivery receipt doubles as the durable one-use consumption marker.
pub(crate) fn commit_tx(
    tx: &rusqlite::Transaction<'_>,
    guard: &OperationGuard,
    group: &Group,
    actor: &str,
    member: &str,
    device: Option<DeviceOrigin>,
) -> Result<IngestReceipt> {
    ensure(tx)?;
    let mut h = head(tx)?;
    let (ns, ins, _) = key(&group.batch)?;
    let was_device = device.is_some();
    let outcome = if let Some(p) = existing(tx, &group.batch, device.as_ref())? {
        receipt(&p, true)?
    } else {
        let ev = group.batch["events"].as_array().ok_or(BAD)?;
        if ev.len() != group.projections.len() {
            return Err(BAD);
        }
        let mut decisions = Vec::with_capacity(ev.len());
        for (event, proj) in ev.iter().zip(&group.projections) {
            guard.check()?;
            decisions.push(classify(
                tx,
                &fact_ns(ns, device.as_ref()),
                ins,
                h.receipts + 1,
                event,
                proj,
            )?);
        }
        let p = Payload {
            batch: group.batch.clone(),
            projections: decisions.iter().map(|d| d.projection.clone()).collect(),
            labels: decisions.iter().map(|d| d.label).collect(),
            provenance: Provenance {
                device,
                actor: actor.into(),
                member: member.into(),
                package_id: group.package_id.clone(),
                slot_id: group.slot_id.clone(),
                slot_label: group.slot_label.clone(),
                claimed_mode: group.claimed_mode.clone(),
                wire_digest: group.wire_digest.clone(),
                batch_digest: group.digest.clone(),
                received_at: chrono::Utc::now()
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            },
        };
        validate_payload(&p)?;
        let wire = serde_json::to_string(&p).storage()?;
        write_batch(tx, &mut h, &p, &wire, &decisions)?;
        receipt(&p, false)?
    };
    if was_device {
        mark_device(tx, ns == ingest_contract::MANUAL_WEIGHT)?;
    }
    Ok(outcome)
}

/// Only callable after native binding verification. Never list bindings or
/// consult global R2 receipt IDs on behalf of a phone. Validate the row and
/// fact positions before exposing even its anonymous acknowledgement.
pub(crate) fn device_receipt(
    db: &Connection,
    o: &DeviceOrigin,
    ns: &str,
    instance: &str,
    bid: &str,
    digest: &str,
) -> Result<bool> {
    Ok(device_counts(db,o,ns,instance,bid,digest)?.is_some())
}

pub(crate) fn device_counts(
    db: &Connection,
    o: &DeviceOrigin,
    ns: &str,
    instance: &str,
    bid: &str,
    digest: &str,
) -> Result<Option<IngestReceipt>> {
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        return Ok(None);
    }
    head(db)?;
    let record: Option<(String, [u8; 32], i64)> = db
        .query_row(
            "SELECT payload,digest,seq FROM r2_receipt WHERE ns=? AND instance=? AND bid=?",
            params![receipt_ns(ns, Some(o)), instance, bid],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .storage()?;
    let Some((wire, sha, seq)) = record else {
        return Ok(None);
    };
    let p = verified_payload(&wire, &sha)?;
    validate_payload(&p)?;
    if key(&p.batch)? != (ns, instance, bid)
        || p.provenance
            .device
            .as_ref()
            .is_none_or(|d| d.partition != o.partition || d.generation != o.generation)
    {
        return Err(BAD);
    }
    if p.provenance.batch_digest != digest {
        return Err(ec::OPERATION_CONFLICT);
    }
    verify_positions(db, seq, &p, true)?;
    Ok(Some(receipt(&p, true)?))
}
pub(crate) fn device_consumed(db: &Connection, o: &DeviceOrigin) -> Result<bool> {
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        return Ok(false);
    }
    head(db)?;
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM r2_receipt WHERE ns GLOB ?)",
        [format!(":R3:{}:*", o.partition)],
        |r| r.get(0),
    )
    .storage()
}
#[cfg(test)]
#[path = "ingest_ledger/tests.rs"]
mod tests;

pub(crate) fn history(
    db: &Connection,
    guard: &OperationGuard,
    before: Option<i64>,
    limit: u32,
) -> Result<Vec<IngestHistoryRow>> {
    guard.check()?;
    if !(1..=100).contains(&limit) || before.is_some_and(|k| k <= 0) {
        return Err(BAD);
    }
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        guard.check()?;
        return Ok(vec![]);
    }
    head(db)?;
    let mut q=db.prepare("SELECT f.seq,f.ns,f.instance,f.ident,f.ver,r.bid,r.payload,f.pos,r.digest FROM r2_fact f JOIN r2_receipt r ON f.receipt=r.seq WHERE f.seq<? ORDER BY f.seq DESC LIMIT ?").storage()?;
    let mut rows = q
        .query(params![before.unwrap_or(i64::MAX), limit])
        .storage()?;
    let mut out = Vec::new();
    let mut output_bytes = 0usize;
    while let Some(r) = rows.next().storage()? {
        guard.check()?;
        let text = r.get_ref(6).storage()?.as_str().map_err(|_| BAD)?;
        let p = verified_payload(text, &r.get(8).storage()?)?;
        let pos = r.get::<_, usize>(7).storage()?;
        let event = p.batch["events"].get(pos).ok_or(BAD)?;
        let projection = p.projections.get(pos).ok_or(BAD)?;
        let (ns, ins, bid) = key(&p.batch)?;
        if r.get::<_, String>(1).storage()? != fact_ns(ns, p.provenance.device.as_ref())
            || r.get::<_, String>(2).storage()? != ins
            || r.get::<_, String>(5).storage()? != bid
            || r.get::<_, String>(3).storage()? != ident(event)?
            || !valid_prov(&p.provenance)
        {
            return Err(BAD);
        }
        check_projection(event, projection)?;
        // Cap IPC bytes per page as well as item count. Advance the keyset by the last
        // returned seq; a single valid event always fits the budget.
        output_bytes = output_bytes
            .checked_add(
                ingest_contract::canonical_bytes(event).len()
                    + ingest_contract::canonical_bytes(projection).len()
                    + 1024,
            )
            .ok_or(BAD)?;
        if output_bytes > 3 * 1024 * 1024 && !out.is_empty() {
            break;
        }
        let o = p.provenance;
        out.push(IngestHistoryRow {
            seq: r.get(0).storage()?,
            version: r.get(4).storage()?,
            source_namespace: ns.into(),
            source_instance: ins.into(),
            batch_id: bid.into(),
            slot_id: o.slot_id,
            slot_label: o.slot_label,
            claimed_mode: o.claimed_mode,
            received_at: o.received_at,
            submitter_verified: false,
            device_bound: o.device.is_some(),
            event: event.clone(),
            projection: projection.clone(),
        });
    }
    guard.check()?;
    Ok(out)
}

/// Rebuild only known tables from well-formed committed facts and receipts. Verify the derived
/// index, all receipt outcomes and the count/size/end digest, including truncated final batches.
/// No source binding, device credential, or live approval is ever serialized.
#[cfg(test)]
pub(crate) fn copy(db: &Connection, dest: Option<&Connection>) -> Result<[u8; 32]> {
    copy_guarded(db, dest, || Ok(()))
}
pub(crate) fn copy_guarded(
    db: &Connection,
    dest: Option<&Connection>,
    gate: impl Fn() -> Result<()>,
) -> Result<[u8; 32]> {
    gate()?;
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        return Ok([0; 32]);
    }
    let terminal = head(db)?;
    let mut built = Head::default();
    if let Some(dst) = dest {
        ensure(dst)?;
        if head(dst)? != Head::default() {
            return Err(ec::RESTORE_CONFLICT);
        }
    }
    let mut rq = db
        .prepare("SELECT seq,ns,instance,bid,payload,digest,previous FROM r2_receipt ORDER BY seq")
        .storage()?;
    let mut fq = db
        .prepare("SELECT seq,ns,instance,ident,ver,receipt,pos FROM r2_fact ORDER BY seq")
        .storage()?;
    let mut receipts = rq.query([]).storage()?;
    let mut facts = fq.query([]).storage()?;
    while let Some(row) = receipts.next().storage()? {
        gate()?;
        let wire = row.get_ref(4).storage()?.as_str().map_err(|_| BAD)?;
        let p = verified_payload(wire, &row.get(5).storage()?)?;
        if row.get::<_, [u8; 32]>(6).storage()? != built.tail {
            return Err(BAD);
        }
        validate_payload(&p)?;
        // Require our unique serialized form; duplicate JSON keys cannot be silently normalized.
        if serde_json::to_string(&p).storage()? != wire {
            return Err(BAD);
        }
        let seq = built.receipts + 1;
        let (ns, ins, id) = key(&p.batch)?;
        if row.get::<_, i64>(0).storage()? != seq
            || row.get::<_, String>(1).storage()? != receipt_ns(ns, p.provenance.device.as_ref())
            || row.get::<_, String>(2).storage()? != ins
            || row.get::<_, String>(3).storage()? != id
        {
            return Err(BAD);
        }
        let mut decisions = Vec::new();
        let mut newfacts = 0;
        for (i, event) in p.batch["events"].as_array().ok_or(BAD)?.iter().enumerate() {
            let d = classify(
                db,
                &fact_ns(ns, p.provenance.device.as_ref()),
                ins,
                seq,
                event,
                &p.projections[i],
            )?;
            if d.label != p.labels[i] || d.projection != p.projections[i] {
                return Err(BAD);
            }
            if d.label != Label::Unchanged {
                newfacts += 1;
                let f = facts.next().storage()?.ok_or(BAD)?;
                if f.get::<_, i64>(0).storage()? != built.facts + newfacts
                    || f.get::<_, String>(1).storage()? != fact_ns(ns, p.provenance.device.as_ref())
                    || f.get::<_, String>(2).storage()? != ins
                    || f.get::<_, String>(3).storage()? != ident(event)?
                    || f.get::<_, i64>(4).storage()? != d.version
                    || f.get::<_, i64>(5).storage()? != seq
                    || f.get::<_, usize>(6).storage()? != i
                {
                    return Err(BAD);
                }
            }
            decisions.push(d);
        }
        if let Some(dst) = dest {
            write_batch(dst, &mut built, &p, wire, &decisions)?
        } else {
            built.append(wire, newfacts)?;
        }
    }
    if let Some(dst) = dest {
        if device_marked(v) {
            mark_device(dst, manual_marked(v))?;
        }
    }
    if facts.next().storage()?.is_some() || built != terminal {
        return Err(BAD);
    }
    gate()?;
    Ok(built.tail)
}

/// A receipt also exists when an accepted new batch only reconfirms old facts.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IngestReceiptRow {
    pub seq: i64,
    pub source_namespace: String,
    pub source_instance: String,
    pub slot_id: String,
    pub slot_label: String,
    pub claimed_mode: String,
    pub submitter_verified: bool,
    pub device_bound: bool,
    pub batch_id: String,
    pub confirmed_at: String,
    pub inserted: u32,
    pub revised: u32,
    pub unchanged: u32,
}
pub(crate) fn receipts(
    db: &Connection,
    guard: &OperationGuard,
    before: Option<i64>,
    limit: u32,
) -> Result<Vec<IngestReceiptRow>> {
    guard.check()?;
    if !(1..=100).contains(&limit) || before.is_some_and(|id| id <= 0) {
        return Err(BAD);
    }
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        guard.check()?;
        return Ok(vec![]);
    }
    head(db)?;
    let mut st=db.prepare("SELECT seq,ns,instance,bid,payload,digest FROM r2_receipt WHERE seq<? ORDER BY seq DESC LIMIT ?").storage()?;
    let mut rows = st
        .query(params![before.unwrap_or(i64::MAX), limit])
        .storage()?;
    let mut out = vec![];
    while let Some(r) = rows.next().storage()? {
        guard.check()?;
        let text = r.get_ref(4).storage()?.as_str().map_err(|_| BAD)?;
        let p = verified_payload(text, &r.get(5).storage()?)?;
        validate_payload(&p)?;
        verify_positions(db, r.get(0).storage()?, &p, false)?;
        let (ns, ins, id) = key(&p.batch)?;
        if r.get::<_, String>(1).storage()? != receipt_ns(ns, p.provenance.device.as_ref())
            || r.get::<_, String>(2).storage()? != ins
            || r.get::<_, String>(3).storage()? != id
        {
            return Err(BAD);
        }
        let count = receipt(&p, false)?;
        out.push(IngestReceiptRow {
            seq: r.get(0).storage()?,
            source_namespace: ns.into(),
            source_instance: ins.into(),
            batch_id: id.into(),
            slot_id: p.provenance.slot_id,
            slot_label: p.provenance.slot_label,
            claimed_mode: p.provenance.claimed_mode,
            submitter_verified: false,
            device_bound: p.provenance.device.is_some(),
            confirmed_at: p.provenance.received_at,
            inserted: count.inserted,
            revised: count.revised,
            unchanged: count.unchanged,
        });
    }
    guard.check()?;
    Ok(out)
}
