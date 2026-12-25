use super::*;
use crate::{AiProfileDraft, Decision, LabRow, P4DeviceSettingsChange};
use serde_json::{json, Value};
use std::path::PathBuf;
fn reference_stamp(version: u32, generation: u64) -> AnalysisReferenceStamp {
    AnalysisReferenceStamp {
        version,
        generation,
    }
}
const PASS: &str = "P4 analysis synthetic account!";
struct Fx {
    root: PathBuf,
    a: Mutex<Accounts>,
    token: String,
    service: String,
    report: String,
    member: String,
    origin: String,
    listener: std::net::TcpListener,
}
impl Drop for Fx {
    fn drop(&mut self) {
        self.a.get_mut().unwrap_or_else(|e| e.into_inner()).logout();
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
impl Fx {
    fn make() -> Result<Self> {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let root = std::env::temp_dir().join(format!("hd-e3b2-send-{}", crate::id()?));
        let mut a = Accounts::new(root.clone())?;
        let f = a.authenticate("Synthetic analysis family", PASS, true)?;
        let profile = a.p4_save_ai_profile(&f.token, None, 0, draft(&origin, "fixture-v1"))?;
        let service = serde_json::to_value(profile).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let member = f.self_member_id;
        let token = a.enter(&f.token, &member)?.token;
        let row:LabRow=serde_json::from_value(json!({"page":1,"rect":[1,2,3,4],"metric":"LDL-C","date":"2025-01-01","value":"3.40","unit":"mmol/L","context":"","range":"","flag":""})).unwrap();
        let report = a
            .current()?
            .import_pdf(
                &token,
                "sensitive-synthetic-title.pdf".into(),
                1,
                b"%PDF-1.4\nsynthetic A\n%%EOF".to_vec(),
                vec![row.clone()],
                Default::default(),
            )?
            .id;
        a.current()?.review(
            &token,
            &report,
            Decision {
                index: 0,
                row,
                skip: false,
            },
        )?;
        Ok(Self {
            root,
            a: Mutex::new(a),
            token,
            service,
            report,
            member,
            origin,
            listener,
        })
    }
    fn sel(&self) -> EvidenceSelection {
        serde_json::from_value(json!({"scope":"singleReport","rows":[{"reportId":self.report,"index":0,"expectedRevision":1}]})).unwrap()
    }
}
fn draft(origin: &str, model: &str) -> AiProfileDraft {
    serde_json::from_value(json!({"catalogVersion":1,"presetId":"custom","protocol":"chatCompletions","authKind":"noKey","modelId":model,"destination":{"kind":"custom","origin":origin,"prefix":"/v1","networkClass":"loopbackHttp"}})).unwrap()
}

#[test]
fn local_evidence_preview_does_not_authorize_send_without_exact_synthetic_inference() -> Result<()>
{
    let fx = Fx::make()?;
    let preview = crate::P4AnalysisPreviews::default();
    let p = serde_json::to_value(preview.prepare(
        &fx.a,
        &fx.token,
        &fx.service,
        1,
        fx.sel(),
        &|| Ok(reference_stamp(1, 1)),
    )?)
    .unwrap();
    preview.confirm(
        &fx.a,
        &fx.token,
        p["previewId"].as_str().unwrap(),
        p["digest"].as_str().unwrap(),
        &fx.service,
        1,
        &fx.sel(),
        &|| Ok(reference_stamp(1, 1)),
    )?;
    let r = P4AnalysisRuntime::default();
    let probes = P4ProbeRuntime::default();
    assert!(matches!(
        r.prepare(&fx.a, &probes, &fx.token, &fx.service, 1, fx.sel(), &|| Ok(
            reference_stamp(1, 1)
        )),
        Err(ec::AI_PERMISSION_DENIED)
    ));
    assert_eq!(
        fx.listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    Ok(())
}

use crate::{P4ProbeAction, P4ProbeStage};
use std::{
    io::{BufRead, BufReader, Read, Write},
    thread,
};
fn r1() -> Result<AnalysisReferenceStamp> {
    Ok(reference_stamp(1, 1))
}
fn response(inner: &str) -> String {
    json!({"object":"chat.completion","model":"fixture-v1","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":inner}}]}).to_string()
}
fn serve(
    listener: &std::net::TcpListener,
    reply: String,
    after: impl FnOnce() + Send + 'static,
) -> thread::JoinHandle<(String, Vec<u8>)> {
    serve_status(listener, 200, reply, after)
}
fn serve_status(
    listener: &std::net::TcpListener,
    status: u16,
    reply: String,
    after: impl FnOnce() + Send + 'static,
) -> thread::JoinHandle<(String, Vec<u8>)> {
    let listener = listener.try_clone().unwrap();
    thread::spawn(move || {
        let start = Instant::now();
        let mut peer = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        && start.elapsed() < Duration::from_secs(8) =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("fixture connection: {:?}", e.kind()),
            }
        };
        peer.set_nonblocking(false).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut input = BufReader::new(peer.try_clone().unwrap());
        let mut head = String::new();
        let mut len = 0;
        loop {
            let mut line = String::new();
            assert!(input.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
            if let Some((k, v)) = line.split_once(':') {
                if k.eq_ignore_ascii_case("content-length") {
                    len = v.trim().parse().unwrap()
                }
            }
            head.push_str(&line);
            assert!(head.len() < 8192)
        }
        assert!(len < 65536);
        let mut body = vec![0; len];
        input.read_exact(&mut body).unwrap();
        after();
        let _=write!(peer,"HTTP/1.1 {status} Response\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",reply.len(),reply);
        (head, body)
    })
}
fn verified(f: &Fx, probe: &P4ProbeRuntime) -> Result<()> {
    let server = serve(&f.listener, response("TEST_OK"), || {});
    let p = serde_json::to_value(probe.prepare(
        &f.a,
        &f.token,
        &f.service,
        1,
        P4ProbeStage::SyntheticInference,
    )?)
    .unwrap();
    let t = p["taskId"].as_str().unwrap();
    let st = probe.start(
        &f.a,
        &f.token,
        t,
        P4ProbeAction::ConfirmPotentiallyBillableInference,
        &|| Ok(()),
    )?;
    probe.validate_delivery(&f.a, &f.token, t, &st)?;
    let (_, body) = server.join().unwrap();
    assert!(!String::from_utf8(body).unwrap().contains("mmol/L"));
    Ok(())
}
fn yes() -> P4AnalysisSendConsent {
    P4AnalysisSendConsent {
        send_sensitive_data: true,
        accept_possible_charge: true,
        acknowledge_forwarding: true,
    }
}
fn facts_reply(p: &P4AnalysisSendPreview) -> String {
    response(&json!({"schema":"analysisObservationsV1","observations":[{"template":"reportedValue","evidenceId":p.origins[0].evidence_id}],"comparisons":[],"clinicianQuestions":["measurementConditions"],"limitations":[]}).to_string())
}
impl Fx {
    fn prep(&self, r: &P4AnalysisRuntime, probe: &P4ProbeRuntime) -> Result<P4AnalysisSendPreview> {
        r.prepare(
            &self.a,
            probe,
            &self.token,
            &self.service,
            1,
            self.sel(),
            &r1,
        )
    }
    fn start_job(
        &self,
        r: &P4AnalysisRuntime,
        probe: &P4ProbeRuntime,
        p: &P4AnalysisSendPreview,
        c: P4AnalysisSendConsent,
    ) -> Result<P4AnalysisResult> {
        r.start(
            &self.a,
            probe,
            &self.token,
            &p.task_id,
            &p.digest,
            &self.service,
            1,
            &self.sel(),
            c,
            &r1,
            &|| Ok(()),
        )
    }
    fn no_http(&self) {
        assert_eq!(
            self.listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        )
    }
}
#[test]
fn consent_binds_exact_http_bytes_locators_stay_local_and_publication_once() -> Result<()> {
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    let sentinel = {
        let mut a = f.a.lock().unwrap();
        let sentinel = crate::h41_egress_tests::W12Sentinel::seed(&mut a, &f.token)?;
        let frozen = a.collect_p4_evidence(&f.token, &f.sel())?.freeze()?;
        assert_eq!(frozen.bundle.facts.len(), 1);
        assert_eq!(frozen.bundle.facts[0].metric_code, "ldl-c");
        assert_eq!(frozen.bundle.facts[0].value, "3.40");
        sentinel.absent_from(&serde_json::to_vec(&frozen.bundle).unwrap());
        sentinel
    };
    verified(&f, &probe)?;
    let p = f.prep(&r, &probe)?;
    r.validate_preview_delivery(&f.a, &probe, &f.token, &p, &r1, &|| Ok(()))?;
    assert_eq!(p.recipient, format!("{}/v1/chat/completions", f.origin));
    assert_eq!(p.route_disclosure, "loopbackMayForward");
    assert!(!p.payload_json.contains(&f.report));
    assert!(!p.payload_json.contains(&f.member));
    assert!(!p.payload_json.contains("sensitive-synthetic"));
    f.no_http();
    let server = serve(&f.listener, facts_reply(&p), || {});
    let result = f.start_job(&r, &probe, &p, yes())?;
    let (head, body) = server.join().unwrap();
    sentinel.absent_from(head.as_bytes());
    sentinel.absent_from(&body);
    assert!(String::from_utf8_lossy(&body).contains("ldl-c"));
    assert_eq!(body, p.payload_json.as_bytes());
    assert!(head.starts_with("POST /v1/chat/completions HTTP/1.1"));
    assert!(!head.to_ascii_lowercase().contains("authorization:"));
    assert_eq!(result.observations.len(), 1);
    assert_eq!(result.observations[0].value, "3.40");
    assert_eq!(result.limitations, ["selectedRecordsOnly", "notDiagnostic"]);
    assert_eq!(result.clinician_questions, ["measurementConditions"]);
    r.validate_delivery(&f.a, &probe, &f.token, &p.task_id, &result, &r1, &|| Ok(()))?;
    assert!(r
        .validate_delivery(&f.a, &probe, &f.token, &p.task_id, &result, &r1, &|| Ok(()))
        .is_err());
    assert!(f.start_job(&r, &probe, &p, yes()).is_err());
    r.cancel(&f.a,&f.token,&p.task_id)?;
    assert!(r.save_analysis(&mut f.a.lock().unwrap(),&probe,&f.token,&p.task_id,&r1,&||Ok(())).is_err());
    f.no_http();
    Ok(())
}
#[test]
fn no_disclosure_or_digest_match_reject_and_consume_only_the_matching_task() -> Result<()> {
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probe)?;
    for i in 0..3 {
        let p = f.prep(&r, &probe)?;
        let mut c = yes();
        match i {
            0 => c.send_sensitive_data = false,
            1 => c.accept_possible_charge = false,
            _ => c.acknowledge_forwarding = false,
        }
        assert!(matches!(
            f.start_job(&r, &probe, &p, c),
            Err(ec::AI_PERMISSION_DENIED)
        ));
        assert!(f.start_job(&r, &probe, &p, yes()).is_err());
        f.no_http()
    }
    let stale = f.prep(&r, &probe)?;
    let mut new = f.prep(&r, &probe)?;
    assert!(r.cancel(&f.a, &f.token, &stale.task_id).is_err());
    assert!(r.cancel(&f.a, "not-a-session", &new.task_id).is_err());
    r.validate_preview_delivery(&f.a, &probe, &f.token, &new, &r1, &|| Ok(()))?;
    new.digest = stale.digest;
    assert!(f.start_job(&r, &probe, &new, yes()).is_err());
    f.no_http();
    Ok(())
}
#[test]
fn stale_reference_sources_probe_and_lifecycle_do_not_send() -> Result<()> {
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probe)?;
    let p = f.prep(&r, &probe)?;
    assert!(matches!(
        r.start(
            &f.a,
            &probe,
            &f.token,
            &p.task_id,
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            yes(),
            &|| Ok(reference_stamp(1, 2)),
            &|| Ok(())
        ),
        Err(ec::REFERENCE_UPDATE_STALE)
    ));
    f.no_http();
    let p = f.prep(&r, &probe)?;
    verified(&f, &probe)?;
    assert!(f.start_job(&r, &probe, &p, yes()).is_err());
    f.no_http();
    let p = f.prep(&r, &probe)?;
    r.invalidate()?;
    assert!(f.start_job(&r, &probe, &p, yes()).is_err());
    f.no_http();
    let p = f.prep(&r, &probe)?;
    let mut different = f.sel();
    different.rows[0].expected_revision = 2;
    assert!(r
        .start(
            &f.a,
            &probe,
            &f.token,
            &p.task_id,
            &p.digest,
            &f.service,
            1,
            &different,
            yes(),
            &r1,
            &|| Ok(())
        )
        .is_err());
    f.no_http();
    Ok(())
}
#[test]
fn provider_prose_rejected_and_inflight_cancel_never_delivers_or_retries() -> Result<()> {
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = Arc::new(P4AnalysisRuntime::default());
    verified(&f, &probe)?;
    let p = f.prep(&r, &probe)?;
    let server = serve(
        &f.listener,
        response("synthetic arbitrary provider prose"),
        || {},
    );
    assert!(matches!(
        f.start_job(&r, &probe, &p, yes()),
        Err(ec::AI_EVIDENCE_REJECTED) | Err(ec::AI_INCOMPATIBLE_RESPONSE)
    ));
    server.join().unwrap();
    assert!(f.start_job(&r, &probe, &p, yes()).is_err());
    f.no_http();
    let p = f.prep(&r, &probe)?;
    let other = r.clone();
    let server = serve(&f.listener, facts_reply(&p), move || {
        other.invalidate().unwrap()
    });
    assert!(f.start_job(&r, &probe, &p, yes()).is_err());
    server.join().unwrap();
    f.no_http();
    Ok(())
}

#[test]
fn member_archive_is_versioned_and_export_requires_unchanged_sources() -> Result<()> {
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f,&probe)?;
    let ok=||Ok(());
    for seq in 1..=2 {
        let p=f.prep(&r,&probe)?;
        let server=serve(&f.listener,facts_reply(&p),||{});
        let result=f.start_job(&r,&probe,&p,yes())?;
        server.join().unwrap();
        r.validate_delivery(&f.a,&probe,&f.token,&p.task_id,&result,&r1,&ok)?;
        let mut a=f.a.lock().unwrap();
        assert!(r.save_analysis(&mut a,&probe,&f.token,&p.task_id,&r1,&||Err(CHANGED)).is_err());
        assert_eq!(r.save_analysis(&mut a,&probe,&f.token,&p.task_id,&r1,&ok)?,seq);
        assert!(r.save_analysis(&mut a,&probe,&f.token,&p.task_id,&r1,&ok).is_err());
    }
    let mut a=f.a.lock().unwrap();
    assert_eq!(r.analysis_history(&mut a,&f.token,2)?[0]["seq"],1);
    let v=r.analysis_detail(&mut a,&f.token,1,None,&r1,&ok)?;
    let key=v["nonce"].as_str().unwrap().to_string();
    assert_eq!(v["report"]["result"]["observations"][0]["value"],"3.40");
    let export=||Some(key.clone());
    // Late actions on an older view must never retire the current view's permit.
    let stale=r.analysis_detail(&mut a,&f.token,1,None,&r1,&ok)?;
    let stale_delete=stale["deleteTicket"].as_str().unwrap();
    let latest=r.analysis_detail(&mut a,&f.token,1,None,&r1,&ok)?;
    assert!(r.analysis_detail(&mut a,&f.token,1,export(),&r1,&ok).is_err());
    assert!(r.delete_analysis(&mut a,&f.token,1,stale_delete,&ok).is_err());
    let key=latest["nonce"].as_str().unwrap().to_string();
    let export=||Some(key.clone());
    assert!(r.analysis_detail(&mut a,&f.token,1,export(),&r1,&ok)?.is_string());
    assert!(r.analysis_detail(&mut a,&f.token,1,export(),&r1,&ok).is_err());
    let key=r.analysis_detail(&mut a,&f.token,2,None,&r1,&ok)?["nonce"].as_str().unwrap().to_string();
    drop(a);
    change_report(&f)?;
    let mut a=f.a.lock().unwrap();
    assert!(r.analysis_detail(&mut a,&f.token,2,Some(key),&r1,&ok).is_err());
    let v=r.analysis_detail(&mut a,&f.token,2,None,&r1,&ok)?;
    assert!(v["nonce"].is_null());
    assert_eq!(v["report"]["sourcesCurrent"],false);
    let original_metadata=crate::reports::selected_metadata(a.current()?.db(&f.token)?,&f.report)?;
    let original_pdf=a.current()?.pdf(&f.token,&f.report)?;
    let ticket=v["deleteTicket"].as_str().unwrap();
    r.delete_analysis(&mut a,&f.token,2,ticket,&ok)?;
    assert_eq!(crate::reports::selected_metadata(a.current()?.db(&f.token)?,&f.report)?,original_metadata);
    assert_eq!(a.current()?.pdf(&f.token,&f.report)?,original_pdf);
    assert!(r.delete_analysis(&mut a,&f.token,2,ticket,&ok).is_err());
    assert_eq!(r.analysis_history(&mut a,&f.token,0)?.as_array().unwrap().len(),1);
    let name=a.backup_member_with_receipt(&f.token,PASS)?;
    let family=a.leave(&f.token)?;
    let family=a.add_member(&family.token,"Synthetic sibling","child","","")?;
    let child=family.members.iter().find(|m|m.id!=f.member).unwrap();
    let token=a.enter(&family.token,&child.id)?.token;
    assert_eq!(r.analysis_history(&mut a,&token,0)?,json!([]));
    assert!(r.analysis_detail(&mut a,&f.token,1,None,&r1,&ok).is_err());
    let vault=a.current()?;
    vault.lock();
    let restored=vault.restore(&name,PASS,PASS)?;
    let session=vault.unlock(Some(restored),PASS)?;
    let counts:(i64,i64)=vault.db(&session.token)?.query_row("SELECT count(payload),count(deleted) FROM analysis_archive",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!(counts,(1,1));
    Ok(())
}
#[test]
fn archive_reference_change_with_unchanged_sources_retires_export_but_preserves_history() -> Result<()> {
    let f = Fx::make()?;
    let probe = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probe)?;
    let p = f.prep(&r, &probe)?;
    let server = serve(&f.listener, facts_reply(&p), || {});
    let result = f.start_job(&r, &probe, &p, yes())?;
    server.join().unwrap();
    let ok = || Ok(());
    r.validate_delivery(&f.a, &probe, &f.token, &p.task_id, &result, &r1, &ok)?;
    let mut a = f.a.lock().unwrap();
    let seq = r.save_analysis(&mut a, &probe, &f.token, &p.task_id, &r1, &ok)?;
    let folder = a.current()?.export_folder(&f.token)?;
    let live = || Ok(reference_stamp(1, 2));
    let changed = || Ok(reference_stamp(2, 4));
    let missing = || Err(ec::REFERENCE_UPDATE_STALE);
    let nonce = |v: Value| v["nonce"].as_str().unwrap().to_string();
    let initial = r.analysis_detail(&mut a, &f.token, seq, None, &live, &ok)?;
    let key = nonce(initial);
    assert!(r.analysis_detail(&mut a,&f.token,seq,Some(key),&changed,&ok).is_err(), "changed reference must refuse export");
    for invalid in [&changed as &dyn Fn() -> Result<AnalysisReferenceStamp>, &missing] {
        let view = r.analysis_detail(&mut a, &f.token, seq, None, invalid, &ok)?;
        assert!(view["nonce"].is_null());
        assert_eq!(view["report"]["sourcesCurrent"], true);
        assert_eq!(view["report"]["referenceCurrent"], false);
        assert_eq!(view["report"]["result"]["observations"][0]["value"], "3.40");
    }
    // Even a rollback to the same version cannot resurrect a permit.
    let later = || Ok(reference_stamp(1, 6));
    let key = nonce(r.analysis_detail(&mut a,&f.token,seq,None,&live,&ok)?);
    assert!(r.analysis_detail(&mut a,&f.token,seq,Some(key),&later,&ok).is_err());
    // Invalidate inside the actual staged-write boundary (not merely on entry).
    let key = nonce(r.analysis_detail(&mut a,&f.token,seq,None,&live,&ok)?);
    let staged = std::cell::Cell::new(false);
    let while_publishing = || {
        if std::fs::read_dir(&folder).unwrap().flatten().any(|e| e.path().join("output.partial").exists()) {staged.set(true);}
        if staged.get() {changed()} else {live()}
    };
    assert!(r.analysis_detail(&mut a,&f.token,seq,Some(key),&while_publishing,&ok).is_err());
    assert!(staged.get());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(),0);
    Ok(())
}
fn change_report(f: &Fx) -> Result<()> {
    let new_row:LabRow=serde_json::from_value(json!({"page":1,"rect":[1,2,3,4],"metric":"LDL-C","date":"2025-01-01","value":"3.41","unit":"mmol/L","context":"","range":"","flag":""})).unwrap();
    f.a.lock().unwrap().current()?.revise(
        &f.token,
        &f.report,
        crate::Change {
            operation: crate::id()?,
            index: 0,
            expected: 1,
            action: "correct".into(),
            row: Some(new_row),
            reason: "Revised synthetic fixture".into(),
        },
    )?;
    Ok(())
}
#[test]
fn actual_changed_report_and_expired_task_prevent_any_dispatch() -> Result<()> {
    let f = Fx::make()?;
    let probes = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probes)?;
    let p = f.prep(&r, &probes)?;
    {
        let mut inner = r.0.lock().unwrap();
        let c = Arc::get_mut(&mut inner.active.as_mut().unwrap().ctx).unwrap();
        c.stamp.expires_at = Instant::now();
    }
    r.prune_expired()?;
    assert!(f.start_job(&r, &probes, &p, yes()).is_err());
    f.no_http();
    let p = f.prep(&r, &probes)?;
    change_report(&f)?;
    assert!(f.start_job(&r, &probes, &p, yes()).is_err());
    f.no_http();
    Ok(())
}
#[test]
fn final_ipc_gate_rejects_source_change_and_different_member_after_validated_reply() -> Result<()> {
    let f = Fx::make()?;
    let probes = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probes)?;
    let p = f.prep(&r, &probes)?;
    let server = serve(&f.listener, facts_reply(&p), || {});
    let result = f.start_job(&r, &probes, &p, yes())?;
    server.join().unwrap();
    change_report(&f)?;
    assert!(r
        .validate_delivery(
            &f.a,
            &probes,
            &f.token,
            &p.task_id,
            &result,
            &r1,
            &|| Ok(())
        )
        .is_err());
    let mut a = f.a.lock().unwrap();
    let family = a.leave(&f.token)?;
    let family = a.add_member(&family.token, "Synthetic sibling", "child", "", "")?;
    let child = family.members.iter().find(|m| m.id != f.member).unwrap();
    let token = a.enter(&family.token, &child.id)?.token;
    drop(a);
    assert!(r.cancel(&f.a, &token, &p.task_id).is_err());
    assert!(r
        .validate_delivery(&f.a, &probes, &token, &p.task_id, &result, &r1, &|| Ok(()))
        .is_err());
    f.no_http();
    Ok(())
}

#[test]
fn sanitized_http_rejections_do_not_guess_rate_limit() {
    let f = Fx::make().unwrap();
    let probes = P4ProbeRuntime::default();
    let r = P4AnalysisRuntime::default();
    verified(&f, &probes).unwrap();
    for (code, expected) in [
        ("insufficient_quota", ec::AI_QUOTA_EXCEEDED),
        ("rate_limit_exceeded", ec::AI_RATE_LIMITED),
        ("unknown_synthetic_code", ec::AI_REQUEST_REJECTED),
    ] {
        let p = f.prep(&r, &probes).unwrap();
        let server = serve_status(
            &f.listener,
            429,
            json!({"error":{"code":code,"message":"Synthetic message must not escape"}})
                .to_string(),
            || {},
        );
        let got = f.start_job(&r, &probes, &p, yes()).err();
        server.join().unwrap();
        assert_eq!(got, Some(expected));
        f.no_http();
    }
}


// A21: exercise both public restore routes with the actual one-shot archive
// permit still in memory. A successful copy of rows alone is not evidence that
// the new account/member cannot publish the old member's plaintext.
#[test]
fn a21_member_restore_does_not_inherit_analysis_export() -> Result<()> {
    assert_a21_restore(false)
}

#[test]
fn a21_family_restore_does_not_inherit_analysis_export() -> Result<()> {
    assert_a21_restore(true)
}

fn assert_a21_restore(family_restore: bool) -> Result<()> {
    const BACKUP: &str = "Synthetic A21 backup!";
    const TARGET: &str = "Synthetic A21 new owner!";
    const TARGET_LOGIN: &str = "A21 restored family";
    let f = Fx::make()?;
    let probes = P4ProbeRuntime::default();
    let runtime = P4AnalysisRuntime::default();
    verified(&f, &probes)?;
    let p = f.prep(&runtime, &probes)?;
    let peer = serve(&f.listener, facts_reply(&p), || {});
    let reply = f.start_job(&runtime, &probes, &p, yes())?;
    peer.join().unwrap();
    let ok = || Ok(());
    runtime.validate_delivery(&f.a, &probes, &f.token, &p.task_id, &reply, &r1, &ok)?;
    let mut a = f.a.lock().unwrap();
    let seq = runtime.save_analysis(&mut a, &probes, &f.token, &p.task_id, &r1, &ok)?;
    let source_history = runtime.analysis_history(&mut a, &f.token, 0)?;
    let source_pdf = a.current()?.pdf(&f.token, &f.report)?;
    let original = runtime.analysis_detail(&mut a, &f.token, seq, None, &r1, &ok)?;
    assert_eq!(original["report"]["sourcesCurrent"], true);
    assert_eq!(original["report"]["referenceCurrent"], true);
    assert_eq!(original["report"]["result"]["observations"][0]["value"], "3.40");
    let old_key = original["nonce"].as_str().unwrap().to_owned();
    let source_out = a.current()?.export_folder(&f.token)?;

    let (token, backup_path, backup_before) = if family_restore {
        let menu = a.leave(&f.token)?;
        let id = a.backup_family(&menu.token, vec![f.member.clone()], BACKUP)?;
        let path = a.family_backup_folder(&menu.token)?.join(format!("{id}.hdfamily"));
        let raw = std::fs::read(&path).unwrap();
        let preview = a.preview_family_backup(&menu.token, &id, BACKUP)?;
        let receipt = a.restore_family(&menu.token, &id, BACKUP, TARGET_LOGIN, TARGET, &preview.digest)?;
        let dest = a.authenticate(TARGET_LOGIN, TARGET, false)?;
        assert_eq!(receipt.account_id, dest.account_id);
        assert_ne!(menu.account_id, dest.account_id);
        assert_eq!(receipt.members.len(), 1);
        assert_eq!(receipt.members[0].source_member_id, f.member);
        assert_eq!(receipt.members[0].target_member_id, dest.self_member_id);
        assert_ne!(dest.self_member_id, f.member);
        (a.enter(&dest.token, &dest.self_member_id)?.token, path, raw)
    } else {
        let id = a.backup_member_with_receipt(&f.token, BACKUP)?;
        let path = a.current()?.path(&id, true)?;
        let raw = std::fs::read(&path).unwrap();
        let menu = a.leave(&f.token)?;
        let dest = a.add_member(&menu.token, "A21 restored member", "restore", &id, BACKUP)?;
        assert_eq!(dest.account_id, menu.account_id);
        assert_eq!(dest.members.len(), 2);
        let restored = dest.members.iter().find(|m| m.id != f.member).unwrap();
        assert_ne!(restored.id, f.member);
        (a.enter(&dest.token, &restored.id)?.token, path, raw)
    };

    // Read history first: unlike opening details, history must not replace the
    // old permit. The old sender is still alive and the permissive guard and
    // reference are unchanged; there is no incidental new ticket or expiry.
    assert_eq!(runtime.analysis_history(&mut a, &token, 0)?, source_history);
    let target_out = a.current()?.export_folder(&token)?;
    assert_ne!(source_out, target_out);
    assert!(runtime.0.lock().unwrap().permit.as_ref().unwrap().expires > Instant::now());
    assert!(matches!(
        runtime.analysis_detail(&mut a, &token, seq, Some(old_key), &r1, &ok),
        Err(CHANGED) | Err(ec::SESSION_LOCKED)
    ));
    assert_eq!(std::fs::read_dir(&target_out).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(&source_out).unwrap().count(), 0);

    // The restored member's new subject ID cannot reconstitute the evidence
    // fingerprint. It may read the frozen result offline, not newly authorize
    // export of the source member's original analysis.
    let view = runtime.analysis_detail(&mut a, &token, seq, None, &r1, &ok)?;
    assert_eq!(view["report"]["result"], original["report"]["result"]);
    assert_eq!(view["report"]["origins"], original["report"]["origins"]);
    assert_eq!(view["report"]["sourcesCurrent"], false);
    assert_eq!(view["report"]["referenceCurrent"], true);
    assert!(view["nonce"].is_null());
    assert_eq!(a.current()?.pdf(&token, &f.report)?, source_pdf);
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_before);

    // Neither restore branch nor the refusal may mutate the original
    // report/derived snapshot. No outbound request during offline recovery.
    let menu = a.authenticate("Synthetic analysis family", PASS, false)?;
    let orig_token = a.enter(&menu.token, &f.member)?.token;
    assert_eq!(runtime.analysis_history(&mut a, &orig_token, 0)?, source_history);
    let view = runtime.analysis_detail(&mut a, &orig_token, seq, None, &r1, &ok)?;
    assert_eq!(view["report"], original["report"]);
    assert!(view["nonce"].is_string());
    assert_eq!(a.current()?.pdf(&orig_token, &f.report)?, source_pdf);
    f.no_http();
    Ok(())
}

include!("closeout_perf_tests.rs");
