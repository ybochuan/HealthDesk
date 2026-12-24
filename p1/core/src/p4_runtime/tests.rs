use super::*;
use crate::network_policy::installation;
use crate::{AiProfileDraft, P4DeviceSettingsChange};
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    sync::Arc,
    thread,
    time::Duration,
};
const PASS: &str = "Synthetic runtime tests!";
struct Fixture {
    root: PathBuf,
    a: Mutex<Accounts>,
    token: String,
    id: String,
    origin: String,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // Windows cannot remove a still-open SQLCipher archive.
        self.a.get_mut().unwrap_or_else(|e| e.into_inner()).logout();
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
impl Fixture {
    fn create(origin: String) -> Result<Self> {
        let root = std::env::temp_dir().join(format!("p4-runtime-fixture-{}", crate::id()?));
        let mut a = Accounts::new(root.clone())?;
        let token = a.authenticate("Synthetic P4 owner", PASS, true)?.token;
        let profile =
            a.p4_save_ai_profile(&token, None, 0, Self::draft(&origin, "synthetic.v1"))?;
        let id = serde_json::to_value(profile).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        Ok(Self {
            root,
            a: Mutex::new(a),
            token,
            id,
            origin,
        })
    }
    fn draft(origin: &str, model: &str) -> AiProfileDraft {
        serde_json::from_value(json!({"catalogVersion":1,"presetId":"custom","protocol":"chatCompletions","authKind":"noKey","modelId":model,"destination":{"kind":"custom","origin":origin,"prefix":"/v1","networkClass":"loopbackHttp"}})).unwrap()
    }
    fn pause(&self, rev: u64, on: bool) -> Result<()> {
        let d:P4DeviceSettingsChange=serde_json::from_value(json!({"expectedRevision":rev,"networkPaused":on,"weatherEnabled":false,"autoLocate":false,"notifyAlerts":false,"city":null,"favorites":[],"refresh":"manual"})).unwrap();
        self.a
            .lock()
            .unwrap()
            .p4_device_settings(&self.token, Some(d))
            .map(|_| ())
    }
}
fn view(x: impl serde::Serialize) -> Value {
    serde_json::to_value(x).unwrap()
}

#[test]
fn saved_nokey_profile_passive_status_is_offline_then_exact_confirmed_handshake() -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let f = Fixture::create(format!("http://{}", listener.local_addr().unwrap()))?;
    let r = P4ProbeRuntime::default();
    let baseline = installation::read(&f.root)?;
    assert!(baseline.is_none());
    assert_eq!(
        view(r.status(&f.a, &f.token, &f.id, 1)?)["stages"][0]["state"],
        "notRun"
    );
    assert_eq!(installation::read(&f.root)?, baseline);
    let ready = view(r.prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::Reachability)?);
    assert_eq!(ready["origin"], f.origin);
    assert_eq!(ready["usesKey"], false);
    assert_eq!(ready["mayCharge"], false);
    let t = ready["taskId"].as_str().unwrap();
    assert_eq!(t.len(), 32);
    assert!(listener.accept().is_err());
    let status = r.start(&f.a, &f.token, t, P4ProbeAction::CheckTransport, &|| Ok(()))?;
    let status = view(status);
    assert_eq!(status["stages"][0]["evidence"], "transportReached");
    assert_eq!(status["stages"][1]["state"], "notRun");
    let (mut s, _) = listener.accept().unwrap();
    s.set_nonblocking(false).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    assert_eq!(s.read(&mut [0]).unwrap(), 0);
    assert!(r
        .start(&f.a, &f.token, t, P4ProbeAction::CheckTransport, &|| Ok(()))
        .is_err());
    assert!(r
        .prepare(&f.a, "wrong-token", &f.id, 1, P4ProbeStage::Reachability)
        .is_err());
    Ok(())
}
#[test]
fn persisted_pause_resume_model_edit_and_stale_cancel_invalidate_old_tickets_without_dial(
) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let f = Fixture::create(format!("http://{}", listener.local_addr().unwrap()))?;
    let r = P4ProbeRuntime::default();
    let a = view(r.prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::SyntheticInference)?);
    assert_eq!(a["mayCharge"], true);
    f.pause(0, true)?;
    assert!(r.status(&f.a, &f.token, &f.id, 1).is_err());
    r.cancel(&f.a, &f.token, a["taskId"].as_str().unwrap())?;
    f.pause(1, false)?;
    let b = view(r.prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::Reachability)?);
    f.pause(2, true)?;
    f.pause(3, false)?;
    assert!(r
        .start(
            &f.a,
            &f.token,
            b["taskId"].as_str().unwrap(),
            P4ProbeAction::CheckTransport,
            &|| Ok(())
        )
        .is_err());
    let c = view(r.prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::SyntheticInference)?);
    f.a.lock().unwrap().p4_save_ai_profile(
        &f.token,
        Some(f.id.clone()),
        1,
        Fixture::draft(&f.origin, "synthetic.v2"),
    )?;
    assert!(r
        .start(
            &f.a,
            &f.token,
            c["taskId"].as_str().unwrap(),
            P4ProbeAction::ConfirmPotentiallyBillableInference,
            &|| Ok(())
        )
        .is_err());
    let d = view(r.prepare(&f.a, &f.token, &f.id, 2, P4ProbeStage::SyntheticInference)?);
    assert!(r
        .cancel(&f.a, &f.token, c["taskId"].as_str().unwrap())
        .is_err());
    assert!(r
        .start(
            &f.a,
            &f.token,
            d["taskId"].as_str().unwrap(),
            P4ProbeAction::CheckModels,
            &|| Ok(())
        )
        .is_err());
    assert!(listener.accept().is_err());
    Ok(())
}

// Respond only after a complete bounded request and an explicit test rendezvous. No vendor I/O.
fn held_model_list(
    listener: TcpListener,
    status: &'static str,
    body: &'static str,
) -> (
    std::sync::mpsc::Receiver<()>,
    std::sync::mpsc::Sender<()>,
    thread::JoinHandle<()>,
) {
    use std::sync::mpsc::sync_channel;
    let (seen, arrival) = sync_channel(1);
    let (resume, gate) = std::sync::mpsc::channel();
    let h = thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        let until = Instant::now() + Duration::from_secs(12);
        let mut s = loop {
            if let Ok((s, _)) = listener.accept() {
                break s;
            }
            assert!(Instant::now() < until, "no explicit connection");
            thread::sleep(Duration::from_millis(5));
        };
        s.set_nonblocking(false).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut headers = Vec::new();
        let mut c = [0u8; 1];
        while !headers.ends_with(b"\r\n\r\n") {
            assert!(headers.len() < 8192);
            s.read_exact(&mut c).unwrap();
            headers.push(c[0]);
        }
        let req = String::from_utf8(headers).unwrap();
        assert!(req.starts_with("GET /v1/models HTTP/1.1\r\n"));
        assert!(!req.to_ascii_lowercase().contains("authorization:"));
        seen.send(()).unwrap();
        gate.recv_timeout(Duration::from_secs(8)).unwrap();
        let _=write!(s,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
    });
    (arrival, resume, h)
}
#[test]
fn failed_model_stage_exposes_stable_redacted_receipt_only() -> Result<()> {
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let f = Fixture::create(format!("http://{}", l.local_addr().unwrap()))?;
    let (seen, go, server) = held_model_list(
        l,
        "401 Unauthorized",
        r#"{"error":{"message":"synthetic-not-for-ui","code":"do_not_echo"}}"#,
    );
    let r = P4ProbeRuntime::default();
    let t = r
        .prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::ListModels)?
        .task_id;
    let status = thread::scope(|scope| -> Result<P4ProbeStatus> {
        let worker =
            scope.spawn(|| r.start(&f.a, &f.token, &t, P4ProbeAction::CheckModels, &|| Ok(())));
        seen.recv_timeout(Duration::from_secs(10)).unwrap();
        go.send(()).unwrap();
        worker.join().unwrap()
    })?;
    server.join().unwrap();
    let v = view(status);
    let x = &v["stages"][1];
    assert_eq!(x["state"], "failed");
    assert_eq!(x["code"], ec::AI_AUTHENTICATION_FAILED);
    assert_eq!(x["safeActionKey"], ec::AI_AUTHENTICATION_FAILED);
    assert!(crate::is_id(x["traceId"].as_str().unwrap()));
    assert_eq!(x["taskId"], t);
    assert!(x["elapsedMs"].is_u64());
    assert!(x["actualModelIfVerified"].is_null());
    assert_eq!(view(r.status(&f.a, &f.token, &f.id, 1)?), v);
    assert!(!v.to_string().contains("synthetic-not-for-ui"));
    assert!(!v.to_string().contains("do_not_echo"));
    Ok(())
}
#[test]
fn modifying_saved_model_while_get_is_blocked_revokes_late_evidence() -> Result<()> {
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let f = Arc::new(Fixture::create(format!(
        "http://{}",
        l.local_addr().unwrap()
    ))?);
    let (seen, go, server) = held_model_list(
        l,
        "200 OK",
        r#"{"object":"list","data":[{"id":"synthetic.v1","object":"model"}]}"#,
    );
    let r = P4ProbeRuntime::default();
    let t = r
        .prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::ListModels)?
        .task_id;
    thread::scope(|scope| {
        let worker =
            scope.spawn(|| r.start(&f.a, &f.token, &t, P4ProbeAction::CheckModels, &|| Ok(())));
        seen.recv_timeout(Duration::from_secs(10)).unwrap();
        // This would hang if the coordinator held Accounts while awaiting the remote response.
        assert_eq!(
            view(r.status(&f.a, &f.token, &f.id, 1).unwrap())["stages"][1]["state"],
            "running"
        );
        f.a.lock()
            .unwrap()
            .p4_save_ai_profile(
                &f.token,
                Some(f.id.clone()),
                1,
                Fixture::draft(&f.origin, "synthetic.v2"),
            )
            .unwrap();
        go.send(()).unwrap();
        assert_eq!(
            worker.join().unwrap().err(),
            Some(ec::AI_AUTHORIZATION_CHANGED)
        );
    });
    server.join().unwrap();
    let v = view(r.status(&f.a, &f.token, &f.id, 2)?);
    assert_eq!(v["stages"][1]["state"], "notRun");
    assert_eq!(v["stages"][1]["requestedModel"], "synthetic.v2");
    assert!(v["stages"][1]["taskId"].is_null());
    Ok(())
}

#[test]
fn deadline_with_current_identity_records_timeout_not_user_cancel_or_remote_success() -> Result<()>
{
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let f = Fixture::create(format!("http://{}", l.local_addr().unwrap()))?;
    let (seen, go, server) = held_model_list(
        l,
        "200 OK",
        r#"{"object":"list","data":[{"id":"synthetic.v1","object":"model"}]}"#,
    );
    let r = P4ProbeRuntime::default();
    let t = r
        .prepare_with_budget(
            &f.a,
            &f.token,
            &f.id,
            1,
            P4ProbeStage::ListModels,
            Duration::from_secs(1),
        )?
        .task_id;
    thread::scope(|scope| {
        let worker =
            scope.spawn(|| r.start(&f.a, &f.token, &t, P4ProbeAction::CheckModels, &|| Ok(())));
        seen.recv_timeout(Duration::from_secs(5)).unwrap();
        thread::sleep(Duration::from_millis(1150));
        let result = view(r.status(&f.a, &f.token, &f.id, 1).unwrap());
        go.send(()).unwrap();
        let worker_result = worker.join().unwrap();
        assert_eq!(result["stages"][1]["state"], "failed");
        assert_eq!(result["stages"][1]["code"], ec::AI_TIMEOUT);
        assert!(crate::is_id(
            result["stages"][1]["traceId"].as_str().unwrap()
        ));
        assert!(result["stages"][1]["evidence"].is_null());
        assert_eq!(view(worker_result.unwrap()), result);
    });
    server.join().unwrap();
    Ok(())
}

#[test]
fn deferred_ipc_receipt_rechecks_saved_profile_and_relogin_not_only_os_barrier() -> Result<()> {
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let f = Fixture::create(format!("http://{}", l.local_addr().unwrap()))?;
    let r = P4ProbeRuntime::default();
    let t = r
        .prepare(&f.a, &f.token, &f.id, 1, P4ProbeStage::Reachability)?
        .task_id;
    let receipt = r.start(
        &f.a,
        &f.token,
        &t,
        P4ProbeAction::CheckTransport,
        &|| Ok(()),
    )?;
    r.validate_delivery(&f.a, &f.token, &t, &receipt)?;
    f.a.lock().unwrap().p4_save_ai_profile(
        &f.token,
        Some(f.id.clone()),
        1,
        Fixture::draft(&f.origin, "synthetic.v2"),
    )?;
    assert!(r.validate_delivery(&f.a, &f.token, &t, &receipt).is_err());
    let t = r
        .prepare(&f.a, &f.token, &f.id, 2, P4ProbeStage::Reachability)?
        .task_id;
    let receipt = r.start(
        &f.a,
        &f.token,
        &t,
        P4ProbeAction::CheckTransport,
        &|| Ok(()),
    )?;
    let token = {
        let mut a = f.a.lock().unwrap();
        a.logout();
        a.authenticate("Synthetic P4 owner", PASS, false)?.token
    };
    assert!(r.validate_delivery(&f.a, &token, &t, &receipt).is_err());
    assert!(r.validate_delivery(&f.a, &f.token, &t, &receipt).is_err());
    Ok(())
}

// Real native Windows Credential Manager, isolated cfg(test) namespace, random account/profile,
// synthetic bearer only. No endpoint other than this test's ephemeral 127.0.0.1 listener.
#[cfg(windows)]
#[test]
fn windows_wincred_runtime_key_sent_only_for_explicit_saved_model_list() -> Result<()> {
    const KEY: &str = "synthetic-P4-runtime-WinCred-loopback";
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let f = Fixture::create(format!("http://{}", listener.local_addr().unwrap()))?;
    let model = "synthetic.v1";
    let draft = serde_json::from_value(json!({"catalogVersion":1,"presetId":"custom",
        "protocol":"chatCompletions","authKind":"bearer","modelId":model,"destination":{
        "kind":"custom","origin":f.origin,"prefix":"/v1","networkClass":"loopbackHttp"}}))
    .unwrap();
    let rev = 2;
    f.a.lock()
        .unwrap()
        .p4_save_ai_profile(&f.token, Some(f.id.clone()), 1, draft)?;
    let stored = f.a.lock().unwrap().p4_save_ai_key(
        &f.token,
        &f.id,
        rev,
        0,
        zeroize::Zeroizing::new(KEY.as_bytes().to_vec()),
    )?;
    // All checks are gathered first and asserted only after revoking the test credential.
    let metadata = view(stored);
    let key_rev = metadata["keyRevision"]
        .as_u64()
        .ok_or(ec::INTERNAL_UNAVAILABLE)?;
    let outcome = (|| -> Result<(bool, bool, bool, bool, bool, bool)> {
        let rt = P4ProbeRuntime::default();
        let before = view(rt.status(&f.a, &f.token, &f.id, rev)?);
        let reach = rt.prepare(&f.a, &f.token, &f.id, rev, P4ProbeStage::Reachability)?;
        let reach_prepare = !reach.uses_key && !reach.may_charge;
        let reach_no_preflight = listener
            .accept()
            .err()
            .is_some_and(|e| e.kind() == std::io::ErrorKind::WouldBlock);
        let result = view(rt.start(
            &f.a,
            &f.token,
            &reach.task_id,
            P4ProbeAction::CheckTransport,
            &|| Ok(()),
        )?);
        let (mut sock, _) = listener.accept().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        sock.set_nonblocking(false)
            .and_then(|_| sock.set_read_timeout(Some(Duration::from_secs(5))))
            .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        let mut byte = [0u8; 1];
        let zero_http = sock.read(&mut byte).ok() == Some(0);
        drop(sock);
        let stage = rt.prepare(&f.a, &f.token, &f.id, rev, P4ProbeStage::ListModels)?;
        let list_prepare = stage.uses_key && !stage.may_charge;
        let no_list_preflight = listener
            .accept()
            .err()
            .is_some_and(|e| e.kind() == std::io::ErrorKind::WouldBlock);
        let server = thread::spawn(move || -> std::io::Result<bool> {
            let until = Instant::now() + Duration::from_secs(8);
            let mut peer = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until =>
                    {
                        thread::sleep(Duration::from_millis(10))
                    }
                    Err(e) => return Err(e),
                }
            };
            peer.set_nonblocking(false)?;
            peer.set_read_timeout(Some(Duration::from_secs(5)))?;
            let mut buf = zeroize::Zeroizing::new(Vec::new());
            let mut b = [0u8];
            while !buf.ends_with(b"\r\n\r\n") {
                if buf.len() >= 8192 {
                    return Ok(false);
                }
                peer.read_exact(&mut b)?;
                buf.push(b[0]);
            }
            let header = std::str::from_utf8(buf.as_slice()).unwrap_or("");
            let auth_count = header
                .lines()
                .filter(|l| {
                    l.split_once(':')
                        .is_some_and(|(k, _)| k.eq_ignore_ascii_case("authorization"))
                })
                .count();
            let exact = header.lines().any(|l| {
                l.split_once(':').is_some_and(|(k, v)| {
                    k.eq_ignore_ascii_case("authorization")
                        && v.trim().strip_prefix("Bearer ") == Some(KEY)
                })
            });
            let ok = header.starts_with("GET /v1/models HTTP/1.1\r\n") && auth_count == 1 && exact;
            let reply = r#"{"object":"list","data":[{"id":"synthetic.v1","object":"model"}]}"#;
            write!(peer,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",reply.len())?;
            Ok(ok)
        });
        let response = rt.start(
            &f.a,
            &f.token,
            &stage.task_id,
            P4ProbeAction::CheckModels,
            &|| Ok(()),
        );
        let header_ok = server.join().ok().and_then(|v| v.ok()).unwrap_or(false);
        let response = response?;
        rt.validate_delivery(&f.a, &f.token, &stage.task_id, &response)?;
        let list_status = view(response);
        let receipts_ok = result["stages"][0]["evidence"] == "transportReached"
            && list_status["stages"][1]["evidence"] == "selectedOnPage"
            && list_status["stages"][2]["state"] == "notRun";
        let safe = [
            &metadata,
            &before,
            &view(reach),
            &result,
            &view(stage),
            &list_status,
        ]
        .iter()
        .all(|v| !v.to_string().contains(KEY));
        Ok((
            reach_prepare && list_prepare,
            reach_no_preflight && no_list_preflight,
            zero_http,
            header_ok,
            receipts_ok,
            safe,
        ))
    })();
    let cleared = view(
        f.a.lock()
            .unwrap()
            .p4_revoke_ai_key(&f.token, &f.id, rev, key_rev)?,
    );
    assert!(cleared["hasKey"] == false && cleared["cleanupPending"] == false);
    f.a.lock()
        .unwrap()
        .p4_delete_ai_profile(&f.token, &f.id, rev)?;
    assert_eq!(outcome?, (true, true, true, true, true, true));
    Ok(())
}

#[test]
fn health_analysis_requires_exact_current_synthetic_stage_receipt() -> Result<()> {
    let listener=TcpListener::bind(("127.0.0.1",0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let f=Fixture::create(format!("http://{}",listener.local_addr().unwrap()))?;
    let rt=P4ProbeRuntime::default();
    let eligible=||{
        let mut a=f.a.lock().unwrap();
        let auth=a.capture_account(&f.token)?;
        rt.require_verified_analysis_model(&mut a,&auth,&f.id,1)
    };
    assert!(eligible().is_err());
    let ready=rt.prepare(&f.a,&f.token,&f.id,1,P4ProbeStage::Reachability)?;
    rt.start(&f.a,&f.token,&ready.task_id,P4ProbeAction::CheckTransport,&||Ok(()))?;
    let (mut s,_)=listener.accept().unwrap();
    s.set_nonblocking(false).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    assert_eq!(s.read(&mut [0]).unwrap(),0);
    drop(s);
    assert!(eligible().is_err(),"transport success alone cannot authorize analysis");
    let server=thread::spawn(move||{
        let until=Instant::now()+Duration::from_secs(8);
        let mut peer=loop{
            match listener.accept(){
                Ok((s,_))=>break s,
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock && Instant::now()<until=>thread::sleep(Duration::from_millis(5)),
                Err(e)=>panic!("synthetic test listener: {e}")
            }
        };
        peer.set_nonblocking(false).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut headers=Vec::new();let mut c=[0u8];
        while !headers.ends_with(b"\r\n\r\n"){assert!(headers.len()<8192);peer.read_exact(&mut c).unwrap();headers.push(c[0]);}
        let text=String::from_utf8(headers).unwrap();
        assert!(text.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"));
        let n=text.lines().find_map(|l|l.split_once(':').filter(|(k,_)|k.eq_ignore_ascii_case("content-length")).map(|(_,v)|v.trim().parse::<usize>().unwrap())).unwrap();
        assert!(n<4096);
        let mut body=vec![0;n];peer.read_exact(&mut body).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&body).unwrap()["messages"][0]["content"],"Reply only TEST_OK.");
        let reply=r#"{"object":"chat.completion","model":"synthetic.v1","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"TEST_OK"}}]}"#;
        write!(peer,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",reply.len()).unwrap();
    });
    let ready=rt.prepare(&f.a,&f.token,&f.id,1,P4ProbeStage::SyntheticInference)?;
    assert!(eligible().is_err());
    let status=rt.start(&f.a,&f.token,&ready.task_id,P4ProbeAction::ConfirmPotentiallyBillableInference,&||Ok(()))?;
    server.join().unwrap();
    assert_eq!(view(status)["stages"][2]["evidence"],"exactSyntheticReply");
    assert_eq!(eligible()?,parse_task(&ready.task_id)?);
    f.pause(0,true)?;f.pause(1,false)?;
    assert!(eligible().is_err(),"device pause ABA must retire prior verified receipt");
    Ok(())
}
