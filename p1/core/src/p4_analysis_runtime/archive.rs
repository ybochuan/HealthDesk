use super::*;
use crate::Storage;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const SQL: &str =
    "CREATE TABLE IF NOT EXISTS analysis_archive(seq INTEGER PRIMARY KEY, payload TEXT, deleted INTEGER, CHECK((payload IS NOT NULL AND deleted IS NULL) OR (payload IS NULL AND deleted IS NOT NULL AND deleted>0)))";
const BAD: &str = ec::AI_EVIDENCE_REJECTED;
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Record {
    schema: u8,
    saved: i64,
    service_id: String,
    model: String,
    reference: u32,
    selection: EvidenceSelection,
    fingerprint: [u8; 32],
    origins: Vec<EvidenceOrigin>,
    result: P4AnalysisResult,
}
pub(super) struct Permit {
    member: MemberAuthority,
    seq: i64,
    nonce: String,
    deletion: String,
    digest: [u8; 32],
    reference: Option<AnalysisReferenceStamp>,
    pub(super) expires: Instant,
}
fn exists(db: &Connection) -> Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='analysis_archive')",
        [],
        |r| r.get(0),
    )
    .storage()
}
fn decode(raw: &str) -> Result<Record> {
    let v: Record = serde_json::from_str(raw).map_err(|_| BAD)?;
    let r = &v.result;
    if v.schema != 1
        || v.saved <= 0
        || v.reference == 0
        || v.model.is_empty()
        || !crate::is_id(&r.task_id)
        || r.observations.is_empty()
        || v.origins.len() > 32
        || r.observations.iter().any(|f| {
            !crate::p4_evidence::analysis_metric_unit(&f.metric_code, &f.unit)
                || !v.origins.iter().any(|o| {
                    o.evidence_id == f.evidence_id
                        && v.selection.rows.iter().any(|k| {
                            k.report_id == o.report_id
                                && k.index == o.index
                                && k.expected_revision == o.revision
                        })
                })
        })
        || r.comparisons
            .iter()
            .any(|p| !r.observations.contains(&p.from) || !r.observations.contains(&p.to))
        || r.clinician_questions.iter().any(|q| {
            !matches!(
                q.as_str(),
                "measurementConditions" | "referenceApplicability"
            )
        })
        || r.limitations
            .iter()
            .any(|q| !matches!(q.as_str(), "selectedRecordsOnly" | "notDiagnostic"))
    {
        return Err(BAD);
    }
    Ok(v)
}
pub(crate) fn copy(db: &Connection, to: &Connection, gate: &impl Fn() -> Result<()>) -> Result<()> {
    if !exists(db)? {
        return Ok(());
    }
    to.execute_batch(SQL).storage()?;
    let mut q=db.prepare("SELECT seq,CASE WHEN length(CAST(payload AS BLOB))<=65536 THEN payload END,deleted,payload IS NULL FROM analysis_archive ORDER BY seq").storage()?;
    let mut rows = q.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        gate()?;
        let seq: i64 = row.get(0).storage()?;
        let raw: Option<String> = row.get(1).storage()?;
        let deleted: Option<i64> = row.get(2).storage()?;
        if raw.is_none() != row.get::<_, bool>(3).storage()? {
            return Err(BAD);
        }
        if seq <= 0 {
            return Err(BAD);
        }
        if let Some(s) = &raw {
            decode(s)?;
        }
        to.execute(
            "INSERT INTO analysis_archive VALUES(?,?,?)",
            params![seq, raw, deleted],
        )
        .storage()?;
    }
    Ok(())
}
impl P4AnalysisRuntime {
    pub fn save_analysis(
        &self,
        a: &mut Accounts,
        probes: &P4ProbeRuntime,
        token: &str,
        task: &str,
        reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<i64> {
        let (c, result) = lock(&self.0)?
            .pending
            .clone()
            .filter(|(_, r)| r.task_id == task)
            .ok_or(CHANGED)?;
        Self::fresh(a, probes, token, &c, reference)?;
        let record = Record {
            schema: 1,
            saved: chrono::Utc::now().timestamp_millis(),
            service_id: c.service_id.clone(),
            model: c.model.clone(),
            reference: c.reference.version,
            selection: c.selection.clone(),
            fingerprint: c.evidence,
            origins: c.origins.clone(),
            result,
        };
        let raw = serde_json::to_string(&record).storage()?;
        if raw.len() > 65536 {
            return Err(BAD);
        }
        decode(&raw)?;
        let tx = a.current()?.db(token)?.transaction().storage()?;
        tx.execute_batch(SQL).storage()?;
        tx.execute("INSERT INTO analysis_archive(payload) VALUES(?)", [raw])
            .storage()?;
        let seq = tx.last_insert_rowid();
        if check_reference(reference)? != c.reference {
            return Err(ec::REFERENCE_UPDATE_STALE);
        }
        let mut s = lock(&self.0)?;
        if !s.pending.as_ref().is_some_and(|(p, _)| Arc::ptr_eq(p, &c))
            || Instant::now() >= c.stamp.expires_at
        {
            return Err(CHANGED);
        }
        c.member.check()?;
        guard()?;
        tx.commit().storage()?;
        s.pending = None;
        Ok(seq)
    }
    pub fn analysis_history(&self, a: &mut Accounts, token: &str, before: i64) -> Result<Value> {
        let member = a.capture_member(token)?;
        let db = a.current()?.db(token)?;
        let mut list = vec![];
        if exists(db)? {
            let mut q=db.prepare("SELECT seq,CASE WHEN length(CAST(payload AS BLOB))<=65536 THEN payload END FROM analysis_archive WHERE deleted IS NULL AND seq<? ORDER BY seq DESC LIMIT 20").storage()?;
            let mut rows = q
                .query([if before == 0 { i64::MAX } else { before }])
                .storage()?;
            while let Some(row) = rows.next().storage()? {
                let seq: i64 = row.get(0).storage()?;
                let v = decode(&row.get::<_, String>(1).storage()?)?;
                list.push(json!({"seq":seq,"saved":v.saved,"model":v.model}));
            }
        }
        member.check()?;
        Ok(Value::Array(list))
    }
    pub fn delete_analysis(
        &self,
        a: &mut Accounts,
        token: &str,
        seq: i64,
        key: &str,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        let member = a.capture_member(token)?;
        // An older view cannot consume a newer view's one-shot authorization.
        let p = lock(&self.0)?
            .permit
            .take_if(|p| p.seq == seq && key == p.deletion)
            .ok_or(CHANGED)?;
        a.revalidate_member(&p.member)?;
        let tx = a.current()?.db(token)?.transaction().storage()?;
        if tx.execute("UPDATE analysis_archive SET payload=NULL,deleted=? WHERE seq=? AND deleted IS NULL",params![chrono::Utc::now().timestamp_millis(),seq]).storage()?!=1{return Err(CHANGED)}
        if Instant::now() >= p.expires {
            return Err(CHANGED);
        }
        guard()?;
        member.check()?;
        tx.commit().storage()
    }
    pub fn analysis_detail(
        &self,
        a: &mut Accounts,
        token: &str,
        seq: i64,
        nonce: Option<String>,
        reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        let member = a.capture_member(token)?;
        let raw:String=a.current()?.db(token)?.query_row("SELECT payload FROM analysis_archive WHERE seq=? AND deleted IS NULL AND length(CAST(payload AS BLOB))<=65536",[seq],|r|r.get(0)).storage()?;
        let v = decode(&raw)?;
        let current = match a.collect_p4_evidence(token, &v.selection) {
            Ok(data) => data.native_fingerprint()? == v.fingerprint,
            Err(ec::RECORD_STATE_CONFLICT | ec::RECORD_REVISION_CONFLICT) => false,
            Err(e) => return Err(e),
        };
        // A missing/withdrawn catalog cannot prevent reading a previously saved
        // local snapshot, but must never confer authority to publish plaintext.
        let initial = check_reference(reference).ok().filter(|s| s.version == v.reference);
        let ref_current = || initial.is_some() && check_reference(reference).ok() == initial;
        let reference_current = ref_current();
        let mut report = json!({"version":seq,"sourcesCurrent":current,"referenceCurrent":reference_current,"saved":v.saved,"model":v.model,"reference":v.reference,"result":v.result,"origins":v.origins});
        let bytes = zeroize::Zeroizing::new(serde_json::to_vec_pretty(&report).storage()?);
        let digest: [u8; 32] = Sha256::digest(&*bytes).into();
        member.check()?;
        guard()?;
        if let Some(key) = nonce {
            let p = lock(&self.0)?
                .permit
                .take_if(|p| p.seq == seq && key == p.nonce)
                .ok_or(CHANGED)?;
            if p.reference.is_none() || p.reference != initial || !ref_current() {
                return Err(ec::REFERENCE_UPDATE_STALE);
            }
            if p.digest != digest || !current || Instant::now() >= p.expires {
                return Err(CHANGED);
            }
            a.revalidate_member(&p.member)?;
            let vault = a.current()?;
            let op = vault.operation_guard(token)?;
            let reference_lost = std::cell::Cell::new(false);
            let name = vault.write_guarded_export(token, &op, "json", &bytes, || {
                if !ref_current() { reference_lost.set(true); }
                reference_lost.get() || guard().is_err() || member.check().is_err() || Instant::now() >= p.expires
            }).map_err(|e| if e == ec::SESSION_LOCKED && reference_lost.get() { ec::REFERENCE_UPDATE_STALE } else { e })?;
            member.check()?;
            guard()?;
            return Ok(Value::String(name));
        }
        let key = crate::id()?;
        let deletion = crate::id()?;
        lock(&self.0)?.permit = Some(Permit {
            deletion: deletion.clone(),
            member,
            seq,
            nonce: key.clone(),
            digest,
            reference: initial,
            expires: Instant::now() + Duration::from_secs(60),
        });
        a.validate_member(token)?;
        guard()?;
        let verified = reference_current && ref_current();
        report["referenceCurrent"] = json!(verified);
        Ok(json!({"deleteTicket":deletion,"report":report,"nonce":if current && verified{Some(key)}else{None}}))
    }
}
