use super::*;

#[test]
fn m4_requires_exact_emulator_host_and_registered_peer_before_start() {
    let ca = Pki::new("M4 synthetic root");
    let server = ca.leaf(true);
    let phone = ca.leaf(false);
    let other = ca.leaf(false);
    let id = identity(&ca, &server);
    let pin = id.spki_sha256.clone();
    let slot = "a".repeat(32);
    let challenge = "b".repeat(32);
    let mut listener = LabListener::new(
        id,
        Arc::new(|| true),
        hash(phone.cert.der()),
        slot.clone(),
        Arc::new(|_, _, _, publish| publish(Outcome::json(202, &json!({})))),
    );
    let local = listener.local;
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let worker = thread::spawn(move || {
        while !flag.load(Ordering::Acquire) {
            listener.step()
        }
    });
    let host = SocketAddr::from(([10, 0, 2, 2], local.port()));
    let post = |client: &Leaf, addr, s: &str| {
        let body = json!({"challenge":challenge,"slot_id":s}).to_string();
        send(
            local,
            config(&ca, Some(client)),
            &pin,
            pack(addr, "/api/v1/pair/start", body.as_bytes(), ""),
        )
        .unwrap()
        .0
    };
    assert_eq!(post(&phone, host, &slot), 202);
    assert_eq!(post(&phone, local, &slot), 400);
    assert_eq!(post(&other, host, &slot), 403);
    assert_eq!(post(&phone, host, &"d".repeat(32)), 403);
    stop.store(true, Ordering::Release);
    worker.join().unwrap();
}

// Real TLS application response suppression at the test sink (not a mocked
// result, no production route change). Account commit already happened.
struct CompleteLoss {
    accounts: Arc<Mutex<Accounts>>,
    menu: String,
    listener: LoopbackWindow,
    second_identity: Option<ServerIdentity>,
    good: Arc<ClientConfig>,
    wrong: Arc<ClientConfig>,
    pin: String,
    pairing: String,
    binding: String,
    complete_at: Instant,
    _temp: TestDir,
}

impl CompleteLoss {
    fn new() -> Self {
        let temp = tempfile_or_owned();
        let mut a = Accounts::new(temp.0.clone()).unwrap();
        let menu = a.authenticate("M4 completion loss fixture", "Synthetic M4 password!", true).unwrap();
        a.device_agent_open(&menu.token).unwrap();
        let scope = DeviceScopeInput {
            member_id: menu.self_member_id.clone(), expected_revision: 1, mode: "self".into(),
            capture: "manual".into(), source_namespace: "android.manual.weight".into(),
            source_instance: "1".repeat(32), metrics: vec!["weight".into()],
            from_utc: "2026-01-18T00:00:00.000Z".into(), to_utc: "2026-01-18T23:59:59.999Z".into(),
            one_time: true, valid_days: 1, consent_confirmed: true,
        };
        let offer=a.device_pair_begin(&menu.token,scope).unwrap();
        let gate=Arc::new(a.r3_window_guard().unwrap());
        let check=gate.clone();
        let accounts=Arc::new(Mutex::new(a));
        let native=adapter::account_dispatch(accounts.clone(),gate);
        let lost=AtomicBool::new(false);
        let run: Dispatch=Arc::new(move |peer,req,rates,publish| {
            let complete=matches!(&req,Request::Complete(_));
            native(peer,req,rates,&mut |mut out| {
                if complete && matches!(&out,Outcome::Ok(200,_)) && !lost.swap(true,Ordering::AcqRel) {
                    if let Outcome::Ok(_,body)=&mut out {body.fill(0);}
                    return Err(io::Error::new(io::ErrorKind::ConnectionAborted,"synthetic complete 200 withheld"));
                }
                publish(out)
            })
        });
        let ca=Pki::new("M4 completion test");
        let phone=ca.leaf(false);
        let server=ca.leaf(true);
        let second_identity=Some(identity(&ca,&server));
        let id=identity(&ca,&server);
        let pin=id.spki_sha256.clone();
        let good=config(&ca,Some(&phone));
        let wrong=config(&ca,Some(&ca.leaf(false)));
        let listener=LoopbackWindow::start(id,Duration::from_secs(180),Arc::new(move || check.check().is_ok()),run).unwrap();
        let addr=listener.addr;
        let (status, reply)=send(addr,good.clone(),&pin,pack(addr,"/api/v1/pair/start",
            &serde_json::to_vec(&json!({"challenge":offer.challenge,"slot_id":"a".repeat(32)})).unwrap(),"")).unwrap();
        assert_eq!(status,202);
        assert_eq!(reply["pairingId"],offer.request_id);
        let pairing=reply["pairingId"].as_str().unwrap().to_owned();
        let binding=reply["bindingId"].as_str().unwrap().to_owned();
        accounts.lock().unwrap().device_pair_approve(&menu.token,&pairing,&hash(phone.cert.der())).unwrap();
        let complete_at=Instant::now();
        let dropped=send(addr,good.clone(),&pin,pack(addr,"/api/v1/pair/complete",
            &serde_json::to_vec(&json!({"pairing_id":pairing})).unwrap(),""));
        assert!(dropped.is_err(),"native 200 must never reach TLS application client");
        let fixture=Self{_temp:temp,accounts,menu:menu.token,listener,second_identity,good,wrong,pin,pairing,binding,complete_at};
        fixture.one_binding();
        fixture
    }
    fn one_binding(&self) {
        let rows=self.accounts.lock().unwrap().device_registry(&self.menu).unwrap().bindings;
        assert_eq!(rows.len(),1);
        assert_eq!(rows[0].binding_id,self.binding);
        assert_eq!(rows[0].generation,1);
    }
    fn complete(&self, cfg: Arc<ClientConfig>) -> io::Result<(u16,Value)> {
        send(self.listener.addr,cfg,&self.pin,pack(self.listener.addr,"/api/v1/pair/complete",
            &serde_json::to_vec(&json!({"pairing_id":self.pairing})).unwrap(),""))
    }
}

#[test]
fn m4_complete_200_loss_same_certificate_once_wrong_peer_and_close() {
    let f=CompleteLoss::new();
    let (status,body)=f.complete(f.wrong.clone()).unwrap();
    assert!(status>=400 && body.get("credential").is_none());
    f.one_binding();
    let (status,reply)=f.complete(f.good.clone()).unwrap();
    assert_eq!(status,200);
    assert_eq!(reply["bindingId"],f.binding);
    assert_eq!(reply["generation"],1);
    f.one_binding();
    let (status,reply)=f.complete(f.good.clone()).unwrap();
    assert!(status>=400 && reply.get("credential").is_none());
    f.one_binding();
    // Separate lost receipt not already consumed: close its original receive
    // window, so even the correct peer cannot restore completion.
    let closed=CompleteLoss::new();
    closed.accounts.lock().unwrap().device_agent_close();
    assert!(closed.complete(closed.good.clone()).is_err());
    closed.one_binding();
}

#[test]
#[ignore = "Actual >60s monotonic elapsed; explicit local acceptance"]
fn m4_complete_200_loss_expires_after_real_sixty_seconds() {
    let f=CompleteLoss::new();
    thread::sleep(Duration::from_secs(61));
    assert!(f.complete_at.elapsed()>Duration::from_secs(60));
    let (status,reply)=f.complete(f.good.clone()).unwrap();
    assert!(status>=400 && reply.get("credential").is_none());
    f.one_binding();
}

// Independently exercise authorization after a new native receive gate. The
// client must not treat a generation hint as authority to move the old batch.
#[test]
fn m4_new_window_exact_renew_denies_wrong_peer_target_pause_revoke_and_stale_generation() {
    let mut f=CompleteLoss::new();
    assert_eq!(f.complete(f.good.clone()).unwrap().0,200);
    {
        let mut a=f.accounts.lock().unwrap();
        a.device_agent_close();
        let menu=a.add_member_labeled(&f.menu,"Synthetic other","child","","","B").unwrap();
        f.menu=menu.token;
    }
    assert!(f.complete(f.good.clone()).is_err());
    let (owner,other)={
        let mut a=f.accounts.lock().unwrap();
        let menu=a.authenticate("M4 completion loss fixture","Synthetic M4 password!",false).unwrap();
        f.menu=menu.token.clone();
        let other=menu.members.iter().find(|m|m.id!=menu.self_member_id).unwrap().id.clone();
        a.device_agent_open(&menu.token).unwrap();
        (menu.self_member_id,other)
    };
    assert_ne!(owner,other);
    let new_listener=LoopbackWindow::for_accounts(f.second_identity.take().unwrap(),f.accounts.clone()).unwrap();
    let post=|peer:Arc<ClientConfig>,generation:u32| {
        let p=new_listener.addr;
        send(p,peer,&f.pin,pack(p,"/api/v1/device/renew",
            &serde_json::to_vec(&json!({"binding_id":f.binding,"generation":generation})).unwrap(),"")).unwrap()
    };
    let (status,reply)=post(f.good.clone(),1);
    assert_eq!(status,200);
    assert_eq!(reply["bindingId"],f.binding);
    assert_eq!(reply["generation"],1);
    let (status,reply)=post(f.wrong.clone(),1);
    assert!(status>=400 && reply.get("credential").is_none() && reply.get("generation").is_none());
    let wrong_member=f.accounts.lock().unwrap().enter(&f.menu,&other).unwrap().token;
    let (status,reply)=post(f.good.clone(),1);
    assert!(status>=400 && reply.get("credential").is_none());
    let menu=f.accounts.lock().unwrap().leave(&wrong_member).unwrap();
    // Re-entering a different member must not change the original registry.
    {
        let mut a=f.accounts.lock().unwrap();
        let rows=a.device_registry(&menu.token).unwrap().bindings;
        assert_eq!(rows.len(),1);
        assert_eq!(rows[0].member_id,owner);
        assert_eq!(rows[0].binding_id,f.binding);
        a.device_binding_change(&menu.token,&f.binding,1,"pause").unwrap();
    }
    let (status,reply)=post(f.good.clone(),1);
    assert!(status>=400 && reply.get("credential").is_none() && reply.get("generation").is_none());
    f.accounts.lock().unwrap().device_binding_change(&menu.token,&f.binding,2,"resume").unwrap();
    let (status,reply)=post(f.good.clone(),1);
    assert_eq!(status,409);
    assert_eq!(reply["generation"],3);
    assert!(reply.get("credential").is_none());
    f.accounts.lock().unwrap().device_binding_change(&menu.token,&f.binding,3,"revoke").unwrap();
    for generation in [1,3] {
        let (status,reply)=post(f.good.clone(),generation);
        assert!(status>=400 && reply.get("credential").is_none());
    }
}

// This adapter is under cfg(test) only. It uses the same TLS/HTTP engine and
// Accounts dispatcher as the desktop. The listening socket is always loopback;
// the HTTP authority is the emulator's exact host alias and ephemeral port.
struct LabListener {
    socket: TcpListener,
    local: SocketAddr,
    identity: ServerIdentity,
    gate: WindowGate,
    dispatch: Dispatch,
    rate: Rate,
    accepted: usize,
}
impl LabListener {
    fn new(
        identity: ServerIdentity,
        live: Live,
        expected_peer: String,
        slot: String,
        inner: Dispatch,
    ) -> Self {
        let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        socket.set_nonblocking(true).unwrap();
        let local = socket.local_addr().unwrap();
        let dispatch: Dispatch = Arc::new(move |peer, req, rates, publish| {
            if peer.fingerprint() != expected_peer
                || matches!(&req, Request::Start(s) if s.slot_id != slot)
            {
                return publish(Outcome::Error(403));
            }
            inner(peer, req, rates, publish)
        });
        Self {
            socket,
            local,
            identity,
            dispatch,
            rate: Rate::default(),
            accepted: 0,
            gate: WindowGate {
                closed: AtomicBool::new(false),
                end: Instant::now() + Duration::from_secs(280),
                live,
            },
        }
    }
    fn step(&mut self) {
        assert!(self.gate.ok(), "isolated M4 window expired");
        match self.socket.accept() {
            Ok((s, p)) if p.ip().is_loopback() => {
                self.accepted += 1;
                if !self.rate.handshake(Instant::now()) { return; }
                let authority = SocketAddr::from(([10, 0, 2, 2], self.local.port()));
                if let Err(err) = serve(
                    s,
                    authority,
                    self.identity.config.clone(),
                    &self.gate,
                    &self.dispatch,
                    &mut self.rate,
                ) {
                    eprintln!("M4 lab transport: {err}");
                }
            }
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(8))
            }
            Err(e) => panic!("isolated M4 listener: {e}"),
        }
    }
}

use std::{
    fs,
    path::Path,
    sync::mpsc,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    label: String,
    slot: String,
    instance: String,
    weight: String,
    #[serde(default)]
    wait_for_complete: bool,
    #[serde(default)]
    drop_complete_200: bool,
    #[serde(default)]
    resume_window: bool,
    #[serde(default)]
    key_run: String,
}

fn exercise_slot(
    dir: &Path,
    accounts: Arc<Mutex<Accounts>>,
    menu: &str,
    f: &Fixture,
    scope: DeviceScopeInput,
) -> (String, crate::ReceiptCheck) {
    let der = |name: &str| fs::read(dir.join(name)).unwrap();
    let id = ServerIdentity::from_der(
        vec![CertificateDer::from(der("server.der"))],
        PrivatePkcs8KeyDer::from(der("server-key.der")).into(),
        CertificateDer::from(der("ca.der")),
    )
    .unwrap();
    let peer = hash(&der(&format!("client-{}.der", f.label)));
    let pin = id.spki_sha256.clone();
    let (gate, offer) = {
        let mut a = accounts.lock().unwrap();
        a.device_agent_open(menu).unwrap();
        let offer = a.device_pair_begin(menu, scope.clone()).unwrap();
        (Arc::new(a.r3_window_guard().unwrap()), offer)
    };
    let original_gate=gate.clone();
    let run = adapter::account_dispatch(accounts.clone(), gate.clone());
    let (tx, rx) = mpsc::channel();
    assert!(!(f.wait_for_complete && f.drop_complete_200));
    let drop_first_complete = f.drop_complete_200;
    let dropped = AtomicBool::new(false);
    let dispatch: Dispatch = Arc::new(move |peer, req, rates, publish| {
        let route = match &req {
            Request::Start(_) => "start",
            Request::Complete(_) => "complete",
            Request::Upload(..) => "upload",
            Request::Lookup(..) => "lookup",
            Request::Renew(_) => "renew",
        };
        run(peer, req, rates, &mut |mut out| {
            // Native account_dispatch invoked this sink only after device_pair_complete
            // actually returned its committed 200. Never publish those application bytes.
            let abort = route == "complete" && matches!(&out, Outcome::Ok(200, _)) &&
                drop_first_complete && !dropped.swap(true, Ordering::AcqRel);
            if let Outcome::Ok(status, _) = &out {
                tx.send((route, *status, abort)).unwrap();
            }
            if abort {
                if let Outcome::Ok(_, bytes) = &mut out { bytes.fill(0); }
                return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "synthetic complete response lost"));
            }
            publish(out)
        })
    });
    let mut listener = LabListener::new(
        id,
        Arc::new(move || gate.check().is_ok()),
        peer.clone(),
        f.slot.clone(),
        dispatch,
    );
    let port = listener.local.port();
    let expires = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + u64::from(offer.expires_in_seconds);
    assert_eq!(scope.metrics, ["weight"]);
    assert!(scope.one_time && scope.consent_confirmed);
    let descriptor = [
        "m4-scope-1",
        "10.0.2.2",
        &port.to_string(),
        &pin,
        &offer.desktop_id,
        &offer.challenge,
        &expires.to_string(),
        &f.slot,
        &peer,
        &scope.mode,
        &scope.capture,
        &scope.source_namespace,
        &scope.source_instance,
        "weight",
        &scope.from_utc,
        &scope.to_utc,
        "once",
    ]
    .join("|");
    let ready = json!({"port":port,"spki":pin,"receiver":offer.desktop_id,"challenge":offer.challenge,
        "expires":expires,"scope":hash(descriptor.as_bytes())});
    let done = dir.join(format!("done-{}", f.label));
    let published = dir.join(format!("ready-{}.json", f.label));
    assert!(!published.exists() && !done.exists());
    let tmp = published.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(&ready).unwrap()).unwrap();
    fs::rename(tmp, published).unwrap();

    let mut receipt = None;
    let trace = dir.join(format!("trace-{}.txt", f.label));
    let accept_trace = dir.join(format!("accept-{}.txt", f.label));
    assert!(!trace.exists() && !accept_trace.exists());
    let mut observed = 0;
    let mut active = None;
    let mut saw_lookup = false;
    let mut starts = 0;
    let mut completes = 0;
    let mut uploads = 0;
    let mut suppressed_binding = None;
    while !done.exists() {
        listener.step();
        if listener.accepted != observed {
            observed = listener.accepted;
            fs::write(&accept_trace, observed.to_string()).unwrap();
        }
        for event in rx.try_iter() {
            use std::io::Write;
            let mut log = fs::OpenOptions::new().create(true).append(true).open(&trace).unwrap();
            writeln!(log, "{} {}{}", event.0, event.1, if event.2 {" dropped"} else {""}).unwrap();
            let mut a = accounts.lock().unwrap();
            match (event.0,event.1) {
                ("start", 202) => {
                    starts += 1;
                    assert_eq!(starts,1);
                    let pending = a.device_registry(menu).unwrap().pending.unwrap();
                    assert!(
                        pending.pairing_id == offer.request_id
                            && pending.peer_fingerprint == peer
                            && pending.slot_id == f.slot
                    );
                    assert!(json!(pending.scope) == json!(scope));
                    if !f.wait_for_complete {
                        a.device_pair_approve(menu, &offer.request_id, &peer).unwrap();
                    }
                }
                ("complete", 202) => {
                    completes += 1;
                    assert!(f.wait_for_complete);
                    let pending = a.device_registry(menu).unwrap().pending.unwrap();
                    assert_eq!(pending.pairing_id, offer.request_id);
                    a.device_pair_approve(menu, &offer.request_id, &peer).unwrap();
                }
                ("complete", 200) => {
                    completes += 1;
                    assert_eq!(uploads,0);
                    let r = a.device_registry(menu).unwrap();
                    assert_eq!(r.bindings.iter().filter(|row| row.slot_id == f.slot).count(),1);
                    let row = r.bindings.iter().find(|row| row.slot_id == f.slot).unwrap();
                    assert!(
                        row.one_time
                            && row.generation == 1
                            && row.peer_fingerprint == peer
                            && row.member_id == scope.member_id
                    );
                    if event.2 {
                        assert!(f.drop_complete_200 && suppressed_binding.is_none() && active.is_none());
                        suppressed_binding=Some(row.binding_id.clone());
                    } else {
                        if f.drop_complete_200 {
                            assert_eq!(suppressed_binding.as_deref(),Some(row.binding_id.as_str()));
                        }
                        active = Some((
                            a.enter(menu, &scope.member_id).unwrap().token,
                            row.binding_id.clone(),
                        ));
                    }
                }
                ("upload", 202) => {
                    uploads += 1;
                    assert!(receipt.is_none());
                    let (token, binding) = active.as_ref().unwrap();
                    receipt = Some(review_and_commit(&mut a, token, binding, &scope));
                }
                ("lookup", 200) => saw_lookup = true,
                _ => {}
            }
        }
        if f.resume_window && receipt.is_some() { break; }
    }
    assert!(saw_lookup || f.resume_window);
    assert_eq!((starts,completes,uploads),(1,if f.wait_for_complete || f.drop_complete_200 {2} else {1},1));
    let receipt = receipt.unwrap();
    let token=active.unwrap().0;
    let token=if f.resume_window {
        assert!(!saw_lookup && !done.exists());
        let old_addr=listener.local;
        drop(listener);
        let (fresh,token)= {
            let mut a=accounts.lock().unwrap();
            let menu=a.leave(&token).unwrap();
            a.device_agent_close();
            assert!(original_gate.check().is_err());
            assert!(TcpStream::connect_timeout(&old_addr,Duration::from_millis(100)).is_err());
            a.device_agent_open(&menu.token).unwrap();
            assert!(original_gate.check().is_err());
            let g=Arc::new(a.r3_window_guard().unwrap());
            assert!(g.check().is_ok());
            let registry=a.device_registry(&menu.token).unwrap();
            let bindings:Vec<_>=registry.bindings.iter().filter(|b| b.slot_id==f.slot).collect();
            assert_eq!(bindings.len(),1);
            assert_eq!(bindings[0].binding_id,receipt.binding_id);
            assert_eq!(bindings[0].generation,receipt.generation);
            assert_eq!(registry.desktop_id,offer.desktop_id);
            (g,a.enter(&menu.token,&scope.member_id).unwrap().token)
        };
        let root=hash(&der("ca.der"));
        let anchor=[
            "m4-grant-anchor-1",&offer.desktop_id,&root,&pin,&peer,&f.key_run,&f.slot,&scope.mode,
            "manual","android.manual.weight",&scope.source_instance,"weight",&scope.from_utc,
            &scope.to_utc,"once",&receipt.binding_id,&receipt.generation.to_string(),&hash(descriptor.as_bytes())
        ].join("|");
        assert!(f.key_run.len()==32 && f.key_run.bytes().all(|x| x.is_ascii_hexdigit() && !x.is_ascii_uppercase()));
        let id=ServerIdentity::from_der(vec![CertificateDer::from(der("server.der"))],
            PrivatePkcs8KeyDer::from(der("server-key.der")).into(),CertificateDer::from(der("ca.der"))).unwrap();
        assert_eq!(id.spki_sha256,pin);
        let original=receipt.clone();
        let (tx,rx)=mpsc::channel();
        let run=adapter::account_dispatch(accounts.clone(),fresh.clone());
        let dispatch:Dispatch=Arc::new(move |peer,req,rates,publish| {
            let route=match &req {
                Request::Renew(x) if x.binding_id==original.binding_id && x.generation==original.generation => "renew",
                Request::Lookup(b,x) if b.id==original.binding_id && b.generation==original.generation &&
                    x.batch_id==original.batch_id && x.digest==original.digest => "lookup",
                _ => return publish(Outcome::Error(403))
            };
            run(peer,req,rates,&mut |out| {
                if let Outcome::Ok(status,_)=&out {tx.send((route,*status)).unwrap();}
                publish(out)
            })
        });
        let mut fresh_listener=LabListener::new(id,Arc::new(move || fresh.check().is_ok()),
            peer.clone(),f.slot.clone(),dispatch);
        let fresh_port=fresh_listener.local.port();
        assert_ne!(fresh_port,port);
        let nonce=crate::id().unwrap();
        let expiry=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()+280;
        let locator=[
            "2",&offer.desktop_id,"10.0.2.2",&fresh_port.to_string(),&root,&pin,&peer,&f.key_run,
            &receipt.binding_id,&receipt.generation.to_string(),&receipt.batch_id,&receipt.digest,
            &hash(anchor.as_bytes()),&nonce,&expiry.to_string()
        ].join("|");
        let path=dir.join(format!("resume-{}.json",f.label));
        let tmp=path.with_extension("tmp");
        fs::write(&tmp,serde_json::to_vec(&json!({"locator":locator,"oldPort":port,"newPort":fresh_port})).unwrap()).unwrap();
        fs::rename(tmp,path).unwrap();
        let accept=dir.join(format!("resume-accept-{}.txt",f.label));
        let events=dir.join(format!("resume-trace-{}.txt",f.label));
        let mut order=Vec::new();
        while !done.exists() {
            fresh_listener.step();
            if fresh_listener.accepted>0 {fs::write(&accept,fresh_listener.accepted.to_string()).unwrap();}
            for (route,status) in rx.try_iter() {
                use std::io::Write;
                let mut log=fs::OpenOptions::new().create(true).append(true).open(&events).unwrap();
                writeln!(log,"{route} {status}").unwrap();
                order.push((route,status));
            }
        }
        assert_eq!(order,[("renew",200),("lookup",200)]);
        assert_eq!(fresh_listener.accepted,2);
        assert_eq!(accounts.lock().unwrap().ingest_history(&token,None,10).unwrap().len(),1);
        token
    } else { token };
    assert_eq!(
        fs::read_to_string(done).unwrap(),
        format!("{}|{}", receipt.batch_id, receipt.digest)
    );
    (token, receipt)
}

fn review_and_commit(
    a: &mut Accounts,
    token: &str,
    binding: &str,
    scope: &DeviceScopeInput,
) -> crate::ReceiptCheck {
    assert!(a.ingest_history(token, None, 10).unwrap().is_empty());
    let rows = a.r3_inbox_list(token).unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.binding_id, binding);
    let preview = a.r3_inbox_review(token, &row.pending_id).unwrap();
    assert_eq!(preview.source_namespace, scope.source_namespace);
    assert_eq!(preview.source_instance, scope.source_instance);
    assert_eq!(preview.mode, scope.mode);
    assert_eq!(preview.events.len(), 1);
    let event = &preview.events[0];
    assert_eq!(event["op"], "upsert");
    assert_eq!(event["revision"], 1);
    assert_eq!(
        event["payload"],
        json!({
            "kind":"weight","value":"62.40","unit":"kg",
            "at":{"utc":"2026-01-18T04:00:00.000Z","offset_min":480,"zone":"Asia/Shanghai"}
        })
    );
    let committed = a
        .r3_inbox_confirm(token, &row.pending_id, &preview.ticket)
        .unwrap();
    assert_eq!(committed.status, "committed");
    assert_eq!(committed.batch_id, row.batch_id);
    assert_eq!(committed.digest, row.digest);
    assert!(a
        .r3_inbox_confirm(token, &row.pending_id, &preview.ticket)
        .is_err());
    let history = a.ingest_history(token, None, 10).unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].event, *event);
    crate::ReceiptCheck {
        binding_id: binding.to_owned(),
        generation: 1,
        source_instance: scope.source_instance.clone(),
        batch_id: committed.batch_id,
        digest: committed.digest,
    }
}

fn verify_ledger(a: &mut Accounts, token: &str, slot: &str, mode: &str, q: &crate::ReceiptCheck) {
    let rows = a.ingest_history(token, None, 10).unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert!(row.device_bound && !row.submitter_verified);
    assert_eq!(row.source_namespace, "android.manual.weight");
    assert_eq!(row.source_instance, q.source_instance);
    assert_eq!(row.slot_id, slot);
    assert_eq!(row.claimed_mode, mode);
    assert_eq!(row.batch_id, q.batch_id);
    assert_eq!(row.event["payload"]["value"], "62.40");
    let hit = a.r3_local_receipt(token, q.clone()).unwrap().unwrap();
    assert_eq!((hit.inserted, hit.revised, hit.unchanged), (1, 0, 0));
}

#[test]
#[ignore = "Requires disposable CA, synthetic pre-enrollment and two explicit Android runs"]
fn m4_android_loopback() {
    let dir = std::path::PathBuf::from(std::env::var_os("HD_M4_DIR").unwrap());
    let fixtures: [Fixture; 2] =
        serde_json::from_slice(&fs::read(dir.join("config.json")).unwrap()).unwrap();
    let temp = tempfile_or_owned();
    let mut a = Accounts::new(temp.0.clone()).unwrap();
    let login = "M4 synthetic loopback";
    let password = "Synthetic M4 family password!";
    let f = a.authenticate(login, password, true).unwrap();
    let mut menu = a
        .add_member_labeled(&f.token, "Synthetic child", "child", "", "", "B")
        .unwrap();
    let owner = menu.self_member_id.clone();
    let child = menu
        .members
        .iter()
        .find(|m| m.id != owner)
        .unwrap()
        .id
        .clone();
    assert_ne!(
        hash(&fs::read(dir.join("client-A.der")).unwrap()),
        hash(&fs::read(dir.join("client-B.der")).unwrap())
    );
    let accounts = Arc::new(Mutex::new(a));
    let mut receipts = Vec::new();
    for (i, (member, mode)) in [(&owner, "self"), (&child, "delegate")]
        .into_iter()
        .enumerate()
    {
        let f = &fixtures[i];
        assert_eq!(f.label, ["A", "B"][i]);
        assert_eq!(f.slot, ["a", "b"][i].repeat(32));
        assert_eq!(f.instance.len(), 32);
        assert!(f.instance.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)));
        assert_ne!(f.instance, fixtures[1 - i].instance);
        assert_eq!(f.weight, "62.40");
        let scope = DeviceScopeInput {
            member_id: member.clone(),
            expected_revision: 1,
            mode: mode.into(),
            capture: "manual".into(),
            source_namespace: "android.manual.weight".into(),
            source_instance: f.instance.clone(),
            metrics: vec!["weight".into()],
            from_utc: "2026-01-18T00:00:00.000Z".into(),
            to_utc: "2026-01-18T23:59:59.999Z".into(),
            one_time: true,
            valid_days: 1,
            consent_confirmed: true,
        };
        let (token, q) = exercise_slot(&dir, accounts.clone(), &menu.token, f, scope);
        let mut a = accounts.lock().unwrap();
        verify_ledger(&mut a, &token, &f.slot, mode, &q);
        menu = a.leave(&token).unwrap();
        a.device_binding_change(&menu.token, &q.binding_id, 1, "revoke")
            .unwrap();
        a.device_agent_close();
        receipts.push(q);
    }
    let mut a = accounts.lock().unwrap();
    a.logout();
    menu = a.authenticate(login, password, false).unwrap();
    for (i, (member, mode)) in [(&owner, "self"), (&child, "delegate")]
        .into_iter()
        .enumerate()
    {
        let token = a.enter(&menu.token, member).unwrap().token;
        verify_ledger(&mut a, &token, &fixtures[i].slot, mode, &receipts[i]);
        assert!(a
            .r3_local_receipt(&token, receipts[1 - i].clone())
            .unwrap()
            .is_none());
        menu = a.leave(&token).unwrap();
    }
}
