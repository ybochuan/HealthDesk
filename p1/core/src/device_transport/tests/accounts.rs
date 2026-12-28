//! Actual TLS sockets → authenticated Accounts methods → isolated SQLCipher record.
//! No desktop test-hook, public address, persistent keys or profile outside this tempdir.
use super::*;
use crate::{Accounts, DeviceScopeInput};
#[test]
fn standard_mtls_pair_and_one_shot_receipt_requires_desktop_confirmation() {
    let temp = tempfile_or_owned();
    let mut a = Accounts::new(temp.0.clone()).unwrap();
    let fam = a
        .authenticate("R3 loopback fixture", "Synthetic family password!", true)
        .unwrap();
    let member = fam.self_member_id.clone();
    a.device_agent_open(&fam.token).unwrap();
    let s = DeviceScopeInput {
        member_id: member.clone(),
        expected_revision: 1,
        mode: "self".into(),
        capture: "system".into(),
        source_namespace: "fixture.scale".into(),
        source_instance: "demo-01".into(),
        metrics: vec!["weight".into()],
        from_utc: "2026-01-01T00:00:00.000Z".into(),
        to_utc: "2026-12-31T23:59:59.999Z".into(),
        one_time: true,
        valid_days: 1,
        consent_confirmed: true,
    };
    let offer = a.device_pair_begin(&fam.token, s).unwrap();
    let accounts = Arc::new(Mutex::new(a));
    let ca = Pki::new("R3 Candidate native fixture CA");
    let server = ca.leaf(true);
    let phone = ca.leaf(false);
    let config = config(&ca, Some(&phone));
    let id = identity(&ca, &server);
    let pin = id.spki_sha256.clone();
    let listener = LoopbackWindow::for_accounts(id, accounts.clone()).unwrap();
    let addr = listener.addr;
    let post = |path: &str, b: &Value, headers: &str| {
        send(
            addr,
            config.clone(),
            &pin,
            pack(addr, path, &serde_json::to_vec(b).unwrap(), headers),
        )
        .unwrap()
    };
    let slot = "0a".repeat(16);
    let start_request = || {
        post(
            "/api/v1/pair/start",
            &json!({"challenge":offer.challenge,"slot_id":slot}),
            "",
        )
    };
    let (start, waiting) = start_request();
    assert_eq!(start, 202);
    assert_start_replay(&waiting, start_request());
    assert!(waiting.get("memberId").is_none());
    let pairing = waiting["pairingId"].as_str().unwrap();
    // A locator is not a grant: even the enrolled mTLS peer cannot use it before commit.
    assert_eq!(waiting["generation"], json!(1));
    let hint = waiting["bindingId"].as_str().unwrap();
    assert_eq!(
        post(
            "/api/v1/device/renew",
            &json!({"binding_id":hint,"generation":1}),
            ""
        )
        .0,
        401
    );
    // Correct peer polling before approval is a non-failure, even across 5 polls.
    for _ in 0..6 {
        assert_eq!(
            post("/api/v1/pair/complete", &json!({"pairing_id":pairing}), ""),
            (202, json!({"status":"pending","pairingId":pairing}))
        );
    }
    accounts
        .lock()
        .unwrap()
        .device_pair_approve(&fam.token, pairing, &hash(phone.cert.der()))
        .unwrap();
    // Simulate the first successful commit with a TLS client that never reads its reply.
    let mut abandoned = request_stream(
        addr,
        config.clone(),
        &pin,
        pack(
            addr,
            "/api/v1/pair/complete",
            &serde_json::to_vec(&json!({"pairing_id":pairing})).unwrap(),
            "",
        ),
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(4);
    // Polling the registry here races account_dispatch's try_lock and can
    // cause a 503. Wait for TLS application data without consuming the reply.
    while abandoned
        .conn
        .process_new_packets()
        .unwrap()
        .plaintext_bytes_to_read()
        == 0
    {
        let left = deadline
            .checked_duration_since(Instant::now())
            .expect("pair reply timeout");
        abandoned.sock.set_read_timeout(Some(left)).unwrap();
        assert!(abandoned.conn.read_tls(&mut abandoned.sock).unwrap() > 0);
    }
    assert_eq!(
        accounts
            .lock()
            .unwrap()
            .device_registry(&fam.token)
            .unwrap()
            .bindings
            .len(),
        1
    );
    drop(abandoned);
    let (done, credential) = post("/api/v1/pair/complete", &json!({"pairing_id":pairing}), "");
    assert_eq!(done, 200);
    let binding = credential["bindingId"].as_str().unwrap();
    let generation = credential["generation"].as_u64().unwrap();
    assert_eq!(binding, hint);
    // Only a single short-window recovery is issued; no second enrollment or permanent replay.
    assert!(post("/api/v1/pair/complete", &json!({"pairing_id":pairing}), "").0 >= 400);
    {
        let mut a = accounts.lock().unwrap();
        a.device_binding_change(&fam.token, binding, generation as u32, "pause")
            .unwrap();
    }
    assert!(post(
        "/api/v1/device/renew",
        &json!({"binding_id":binding,"generation":generation}),
        ""
    )
    .1
    .get("generation")
    .is_none());
    {
        let mut a = accounts.lock().unwrap();
        a.device_binding_change(&fam.token, binding, generation as u32 + 1, "resume")
            .unwrap();
    }
    let wrong = super::config(&ca, Some(&ca.leaf(false)));
    let (status, body) = send(
        addr,
        wrong,
        &pin,
        pack(
            addr,
            "/api/v1/device/renew",
            &serde_json::to_vec(&json!({"binding_id":binding,"generation":generation})).unwrap(),
            "",
        ),
    )
    .unwrap();
    assert!(status >= 400 && body.get("generation").is_none() && body.get("credential").is_none());
    let (status, hint) = post(
        "/api/v1/device/renew",
        &json!({"binding_id":binding,"generation":generation}),
        "",
    );
    assert_eq!(status, 409);
    assert_eq!(hint.as_object().unwrap().len(), 4);
    assert_eq!(hint["version"], 1);
    assert_eq!(hint["error"], "r3.conflict");
    assert!(hint["traceId"].is_string());
    let generation = hint["generation"].as_u64().unwrap();
    assert_eq!(generation, credential["generation"].as_u64().unwrap() + 2);
    let (renewed, new) = post(
        "/api/v1/device/renew",
        &json!({"binding_id":binding,"generation":generation}),
        "",
    );
    assert_eq!(renewed, 200);
    let hdr = format!(
        "X-HD-Binding: {binding}\r\nX-HD-Generation: {generation}\r\nAuthorization: Bearer {}\r\n",
        new["credential"].as_str().unwrap()
    );
    let active = accounts.lock().unwrap().enter(&fam.token, &member).unwrap();
    let sentinel = crate::h41_egress_tests::W12Sentinel::seed(
        &mut accounts.lock().unwrap(), &active.token,
    ).unwrap();
    let mut b = serde_json::from_str::<Value>(include_str!(
        "../../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap()[0]["batch"]
        .clone();
    b["source"]["channel"] = json!("device_bridge");
    // Normal retry with invalid credential must not consume the one-time allowance.
    let wrong = format!(
        "X-HD-Binding: {binding}\r\nX-HD-Generation: {generation}\r\nAuthorization: Bearer {}\r\n",
        "f".repeat(64)
    );
    // An invalid credential does not charge the peer or the shared admitted-batch budget.
    for _ in 0..7 {
        assert_eq!(post("/api/v1/ingest/batches", &b, &wrong).0, 401);
    }
    // The existing candidate accepts measurements, not a W12 upload or history query.
    let (code, error) = post("/api/v1/ingest/batches", &sentinel.unsupported_batch(&b), &hdr);
    assert_eq!(code, 400);
    sentinel.absent_from(&serde_json::to_vec(&error).unwrap());
    let (queued, pending) = post("/api/v1/ingest/batches", &b, &hdr);
    assert_eq!(queued, 202);
    assert_eq!(pending["status"], "pending");
    assert_eq!(pending.as_object().unwrap().len(), 3);
    sentinel.check_mobile_receipt(&pending, &b);
    let lookup = json!({"batch_id":pending["batchId"],"digest":pending["digest"]});
    assert_eq!(post("/api/v1/ingest/receipt", &lookup, &hdr).1, pending);
    let mut a = accounts.lock().unwrap();
    assert!(a
        .ingest_history(&active.token, None, 10)
        .unwrap()
        .is_empty());
    let rows = a.r3_inbox_list(&active.token).unwrap();
    assert_eq!(rows.len(), 1);
    let r = a
        .r3_inbox_review(&active.token, &rows[0].pending_id)
        .unwrap();
    let _ = a
        .r3_inbox_confirm(&active.token, &rows[0].pending_id, &r.ticket)
        .unwrap();
    drop(a);
    let (code, committed) = post("/api/v1/ingest/receipt", &lookup, &hdr);
    assert_eq!(code, 200);
    assert_eq!(committed["status"], "committed");
    assert_eq!(committed.as_object().unwrap().len(), 3);
    sentinel.check_mobile_receipt(&committed, &b);
    // Ordinary retransmission of exact same committed batch returns identical receipt only.
    assert_eq!(post("/api/v1/ingest/batches", &b, &hdr), (200, committed));
    assert_eq!(
        accounts
            .lock()
            .unwrap()
            .ingest_history(&active.token, None, 10)
            .unwrap()
            .len(),
        1
    );
    b["batch_id"] = json!("second-distinct");
    assert!(post("/api/v1/ingest/batches", &b, &hdr).0 >= 400);
    // Check the actual native dispatch publication boundary. While the approved body
    // is handed to its writer, no racing UI thread can take Accounts and revoke/leave.
    let gate = accounts.lock().unwrap().r3_window_guard().unwrap();
    let run = adapter::account_dispatch(accounts.clone(), Arc::new(gate));
    run(
        &VerifiedPeer::synthetic(&hash(phone.cert.der())),
        Request::Lookup(
            Binding {
                id: binding.into(),
                generation: generation as u32,
                bearer: Zeroizing::new(new["credential"].as_str().unwrap().into()),
            },
            Lookup {
                batch_id: lookup["batch_id"].as_str().unwrap().into(),
                digest: lookup["digest"].as_str().unwrap().into(),
            },
        ),
        &mut Rate::default(),
        &mut |out| {
            assert!(matches!(out, Outcome::Ok(200, _)));
            assert!(matches!(
                accounts.try_lock(),
                Err(std::sync::TryLockError::WouldBlock)
            ));
            Ok(())
        },
    )
    .unwrap();
    let mut a = accounts.lock().unwrap();
    let menu = a.leave(&active.token).unwrap();
    a.device_binding_change(&menu.token, binding, generation as u32, "revoke")
        .unwrap();
    assert!(a.r3_window_guard().is_ok()); // this is binding revocation, not a window close.
    drop(a);
    let (denied, no_receipt) = post("/api/v1/ingest/receipt", &lookup, &hdr);
    assert!(matches!(denied, 401 | 403));
    sentinel.absent_from(&serde_json::to_vec(&no_receipt).unwrap());
    assert!(no_receipt.get("digest").is_none() && no_receipt.get("batchId").is_none());
    let (denied, no_secret) = post(
        "/api/v1/device/renew",
        &json!({"binding_id":binding,"generation":generation}),
        "",
    );
    assert!(matches!(denied, 401 | 403));
    assert!(no_secret.get("credential").is_none());
    accounts.lock().unwrap().device_agent_close();
    drop(listener);
    assert!(TcpStream::connect(addr).is_err());
}
struct TestDir(std::path::PathBuf);
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn tempfile_or_owned() -> TestDir {
    TestDir(std::env::temp_dir().join(format!("hd-r3-loop-{}", crate::id().unwrap())))
}
mod m4_tests;
