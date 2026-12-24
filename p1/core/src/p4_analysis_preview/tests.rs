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
        let root = std::env::temp_dir().join(format!("hd-e3b-preview-{}", crate::id()?));
        let mut a = Accounts::new(root.clone())?;
        let f = a.authenticate("Synthetic preview family", PASS, true)?;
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
    fn prepare(&self, r: &P4AnalysisPreviews) -> Result<P4AnalysisPreview> {
        r.prepare(&self.a, &self.token, &self.service, 1, self.sel(), &|| {
            Ok(reference_stamp(1, 1))
        })
    }
    fn consent(
        &self,
        r: &P4AnalysisPreviews,
        p: &P4AnalysisPreview,
    ) -> Result<P4AnalysisConsentReceipt> {
        r.confirm(
            &self.a,
            &self.token,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &self.service,
            1,
            &self.sel(),
            &|| Ok(reference_stamp(1, 1)),
        )
    }
    fn pause(&self, rev: u64, on: bool) -> Result<()> {
        let d:P4DeviceSettingsChange=serde_json::from_value(json!({"expectedRevision":rev,"networkPaused":on,"weatherEnabled":false,"autoLocate":false,"notifyAlerts":false,"city":null,"favorites":[],"refresh":"manual"})).unwrap();
        self.a
            .lock()
            .unwrap()
            .p4_device_settings(&self.token, Some(d))
            .map(|_| ())
    }
    fn no_network(&self) {
        assert!(
            matches!(self.listener.accept(), Err(e) if e.kind()==std::io::ErrorKind::WouldBlock)
        )
    }
}
fn draft(origin: &str, model: &str) -> AiProfileDraft {
    serde_json::from_value(json!({"catalogVersion":1,"presetId":"custom","protocol":"chatCompletions","authKind":"noKey","modelId":model,"destination":{"kind":"custom","origin":origin,"prefix":"/v1","networkClass":"loopbackHttp"}})).unwrap()
}
#[test]
fn one_shot_real_confirmed_row_exact_bytes_separate_from_local_metadata() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    assert_eq!(p.recipient, format!("{}/v1", f.origin));
    assert_eq!(p.model_id, "fixture-v1");
    assert_eq!(p.digest, hex_digest(p.payload_json.as_bytes()));
    assert!((1..=120).contains(&p.expires_in_seconds));
    let body = &p.payload_json;
    let wire: Value = serde_json::from_str(body).unwrap();
    assert!(wire["facts"].as_array().is_some_and(|x| x.len() == 1));
    assert!(body.contains("mmol/L"));
    assert!(
        !body.contains(&f.report)
            && !body.contains(&f.member)
            && !body.contains("sensitive-synthetic")
    );
    assert_eq!(
        serde_json::to_value(&p.origins).unwrap()[0]["reportId"],
        f.report
    );
    assert_eq!(
        serde_json::to_value(f.consent(&r, &p)?).unwrap(),
        json!({"state":"verifiedLocally","networkUsed":false})
    );
    assert!(f.consent(&r, &p).is_err());
    f.no_network();
    Ok(())
}
#[test]
fn cancel_replacement_and_bad_confirm_are_scoped_and_single_use() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let old = f.prepare(&r)?;
    let new = f.prepare(&r)?;
    assert_ne!(new.preview_id, old.preview_id);
    assert!(r
        .cancel(&f.a, &f.token, old.preview_id.as_deref().unwrap())
        .is_err());
    assert!(r
        .cancel(&f.a, "other", new.preview_id.as_deref().unwrap())
        .is_err());
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            new.preview_id.as_deref().unwrap(),
            &"0".repeat(64),
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    assert!(f.consent(&r, &new).is_err());
    let can = f.prepare(&r)?;
    r.cancel(&f.a, &f.token, can.preview_id.as_deref().unwrap())?;
    assert!(f.consent(&r, &can).is_err());
    let current = f.prepare(&r)?;
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            current.preview_id.as_deref().unwrap(),
            &current.digest,
            "other-service",
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    let current = f.prepare(&r)?;
    let mut changed = f.sel();
    changed.rows[0].index += 1;
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            current.preview_id.as_deref().unwrap(),
            &current.digest,
            &f.service,
            1,
            &changed,
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    f.no_network();
    Ok(())
}
#[test]
fn late_reference_pause_saved_model_or_source_change_rejects() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(2, 2))
        )
        .is_err());
    let p = f.prepare(&r)?;
    f.pause(0, true)?;
    assert!(f.prepare(&r).is_err());
    f.pause(1, false)?;
    assert!(f.consent(&r, &p).is_err());
    let p = f.prepare(&r)?;
    {
        let mut a = f.a.lock().unwrap();
        let change = crate::Change {
            operation: crate::id()?,
            index: 0,
            expected: 1,
            action: "voidResult".into(),
            row: None,
            reason: "Synthetic correction".into(),
        };
        a.current()?.revise(&f.token, &f.report, change)?;
    }
    assert!(f.consent(&r, &p).is_err());
    let f = Fx::make()?;
    let p = f.prepare(&r)?;
    f.a.lock().unwrap().p4_save_ai_profile(
        &f.token,
        Some(f.service.clone()),
        1,
        draft(&f.origin, "fixture-v2"),
    )?;
    assert!(f.consent(&r, &p).is_err());
    f.no_network();
    Ok(())
}
#[test]
fn real_session_lock_reentry_expiry_and_late_reference_failure_deny() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    let next = {
        let mut a = f.a.lock().unwrap();
        a.lock_current();
        a.resume_locked(PASS)?.token
    };
    assert!(r
        .confirm(
            &f.a,
            &next,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    let p = r.prepare(&f.a, &next, &f.service, 1, f.sel(), &|| {
        Ok(reference_stamp(1, 1))
    })?;
    {
        let mut g = r.0.lock().unwrap();
        g.pending.as_mut().unwrap().expires = Instant::now();
    }
    assert!(r
        .confirm(
            &f.a,
            &next,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    let calls = std::cell::Cell::new(0);
    let read = || {
        calls.set(calls.get() + 1);
        if calls.get() > 1 {
            Err(ec::REFERENCE_UPDATE_REVOKED)
        } else {
            Ok(reference_stamp(1, 1))
        }
    };
    assert!(r
        .prepare(&f.a, &next, &f.service, 1, f.sel(), &read)
        .is_err());
    f.no_network();
    Ok(())
}

#[test]
fn unsupported_rows_return_local_omissions_without_a_ticket() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let old = f.prepare(&r)?;
    let row:LabRow=serde_json::from_value(json!({"page":1,"rect":[1,2,3,4],"metric":"Uncatalogued fixture","date":"2025-01-01","value":"3.40","unit":"mmol/L","context":"","range":"","flag":""})).unwrap();
    let change = crate::Change {
        operation: crate::id()?,
        index: 0,
        expected: 1,
        action: "correct".into(),
        row: Some(row),
        reason: "Synthetic stale revision".into(),
    };
    f.a.lock()
        .unwrap()
        .current()?
        .revise(&f.token, &f.report, change)?;
    let mut sel = f.sel();
    sel.rows[0].expected_revision = 2;
    let p = r.prepare(&f.a, &f.token, &f.service, 1, sel, &|| {
        Ok(reference_stamp(1, 1))
    })?;
    assert!(!p.can_confirm && p.preview_id.is_none());
    assert_eq!(p.expires_in_seconds, 0);
    assert_eq!(
        serde_json::to_value(p.omitted).unwrap(),
        json!([{"reason":"unsupportedMetric","count":1}])
    );
    assert!(r.0.lock().unwrap().pending.is_none() && f.consent(&r, &old).is_err());
    assert!(!p.payload_json.contains("Uncatalogued"));
    f.no_network();
    Ok(())
}

#[test]
fn member_switch_and_return_do_not_revive_previous_member_ticket() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    let mut a = f.a.lock().unwrap();
    let menu = a.leave(&f.token)?;
    let family = a.add_member(&menu.token, "Synthetic alternate", "child", "", "")?;
    let child = family.members.iter().find(|m| m.id != f.member).unwrap();
    let t = a.enter(&family.token, &child.id)?.token;
    drop(a);
    assert!(r
        .cancel(&f.a, &t, p.preview_id.as_deref().unwrap())
        .is_err());
    assert!(r
        .confirm(
            &f.a,
            &t,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    let mut a = f.a.lock().unwrap();
    let menu = a.leave(&t)?;
    let again = a.enter(&menu.token, &f.member)?.token;
    drop(a);
    assert!(r
        .confirm(
            &f.a,
            &again,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 1))
        )
        .is_err());
    f.no_network();
    Ok(())
}
#[test]
fn concurrent_confirm_is_consumed_once_and_installation_change_cannot_publish() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    let wins = std::thread::scope(|s| {
        let a = s.spawn(|| f.consent(&r, &p).is_ok());
        let b = s.spawn(|| f.consent(&r, &p).is_ok());
        usize::from(a.join().unwrap()) + usize::from(b.join().unwrap())
    });
    assert_eq!(wins, 1);
    let p = f.prepare(&r)?;
    let count = std::cell::Cell::new(0);
    let read = || {
        count.set(count.get() + 1);
        if count.get() == 2 {
            std::fs::write(f.root.join("network-installation-v1"), crate::id()?).unwrap();
        }
        Ok(reference_stamp(1, 1))
    };
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &read
        )
        .is_err());
    assert!(f.consent(&r, &p).is_err());
    f.no_network();
    Ok(())
}

#[test]
fn native_invalidate_and_expiry_prune_are_scoped_and_no_account_lock_is_required() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    {
        let _a = f.a.lock().unwrap();
        r.invalidate()?;
    }
    assert!(r.0.lock().unwrap().pending.is_none());
    assert!(f.consent(&r, &p).is_err());
    let p = f.prepare(&r)?;
    {
        let _a = f.a.lock().unwrap();
        r.prune_expired()?;
    }
    // Timer pruning must not retire a newer live ticket.
    assert!(f.consent(&r, &p).is_ok());
    let p = f.prepare(&r)?;
    {
        let mut slot = r.0.lock().unwrap();
        slot.pending.as_mut().unwrap().expires = Instant::now();
    }
    {
        let _a = f.a.lock().unwrap();
        r.prune_expired()?;
    }
    assert!(r.0.lock().unwrap().pending.is_none());
    assert!(f.consent(&r, &p).is_err());
    f.no_network();
    Ok(())
}

#[test]
fn reference_version_aba_generation_and_inflight_invalidation_are_denied() -> Result<()> {
    let f = Fx::make()?;
    let r = P4AnalysisPreviews::default();
    let p = f.prepare(&r)?;
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &|| Ok(reference_stamp(1, 2))
        )
        .is_err());
    let p = f.prepare(&r)?;
    let calls = std::cell::Cell::new(0);
    let read = || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            r.invalidate()?;
        }
        Ok(reference_stamp(1, 1))
    };
    assert!(r
        .confirm(
            &f.a,
            &f.token,
            p.preview_id.as_deref().unwrap(),
            &p.digest,
            &f.service,
            1,
            &f.sel(),
            &read
        )
        .is_err());
    calls.set(0);
    assert!(r
        .prepare(&f.a, &f.token, &f.service, 1, f.sel(), &read)
        .is_err());
    assert!(r.0.lock().unwrap().pending.is_none());
    f.no_network();
    Ok(())
}
