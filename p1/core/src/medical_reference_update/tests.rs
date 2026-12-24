use super::*;
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TestDir(PathBuf);
impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("hd-medref-update-{}", random_id().unwrap()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Release {
    key: Ed25519KeyPair,
    calls: AtomicUsize,
    manifest: Vec<u8>,
    pack: Vec<u8>,
}
impl Release {
    fn new() -> Self {
        let key = Ed25519KeyPair::from_pkcs8(
            &Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new())
                .unwrap()
                .as_ref(),
        )
        .unwrap();
        Self {
            key,
            calls: AtomicUsize::new(0),
            manifest: vec![],
            pack: vec![],
        }
    }
    fn publish(&mut self, sequence: u32, version: u32, revoked: &[u32]) {
        self.pack = format!("synthetic catalog {version}").into_bytes();
        self.sign(sequence, version, revoked);
    }
    fn sign(&mut self, sequence: u32, version: u32, revoked: &[u32]) {
        let description = serde_json::json!({"format":1,"channel":"healthdesk-medref","sequence":sequence,"version":version,"issued":900,"expires":2000,"sha256":hash(&self.pack),"size":self.pack.len(),"summary_zh":"测试说明","summary_en":"A synthetic publication.","revoked":revoked});
        let doc = serde_json::to_vec(&description).unwrap();
        self.manifest = serde_json::to_vec(&serde_json::json!({"payload":B64.encode(&doc),"signature":B64.encode(self.key.sign(&doc).as_ref())})).unwrap();
    }
    fn run(&self, dir: &TestDir) -> Updater {
        Updater {
            dir: dir.0.clone(),
            builtin: 1,
            channel: Some(Channel {
                origin: "https://test.invalid".into(),
                key: self.key.public_key().as_ref().try_into().unwrap(),
            }),
        }
    }
    fn check(&self, u: &Updater) -> R<Check> {
        u.perform_check(true, &|s, _| self.fetch(s), 1000)
    }
    fn install(&self, u: &Updater, v: u32) -> R<Status> {
        u.perform_install(true, v, &|s, _| self.fetch(s), 1000, &|path| {
            fs::read_to_string(path)
                .map_err(|_| PACK)?
                .strip_prefix("synthetic catalog ")
                .ok_or(PACK)?
                .parse()
                .map_err(|_| PACK)
        })
    }
    fn fetch(&self, s: &str) -> R<Vec<u8>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(if s.ends_with("/manifest.json") {
            self.manifest.clone()
        } else {
            self.pack.clone()
        })
    }
}
#[test]
fn offline_status_sends_nothing_without_explicit_consent() {
    let dir = TestDir::new();
    let r = Release::new();
    let u = r.run(&dir);
    assert!(u.status().unwrap().configured);
    assert!(u.active_path().unwrap().is_none());
    assert!(!dir.0.join("state.sqlite").exists());
    assert!(u.perform_check(false, &|s, _| r.fetch(s), 1000).is_err());
    assert_eq!(0, r.calls.load(Ordering::SeqCst));
    let unset = Updater { channel: None, ..u };
    assert!(!unset.status().unwrap().configured);
    assert!(unset.check(true).is_err());
}
#[test]
fn version_binding_revocation_and_local_rollback_survive_restart() {
    let dir = TestDir::new();
    let mut r = Release::new();
    let u = r.run(&dir);
    r.publish(1, 2, &[]);
    assert!(r.check(&u).unwrap().available);
    r.install(&u, 2).unwrap();
    r.publish(2, 3, &[]);
    r.check(&u).unwrap();
    r.install(&u, 3).unwrap();
    assert!(u.rollback_expected(1,2).is_err());
    assert_eq!(u.rollback_expected(3,2).unwrap().active_version, 2);
    let replay = r.run(&dir);
    r.publish(1, 2, &[]);
    assert!(r.check(&replay).is_err());
    r.publish(3, 3, &[2]);
    assert!(r.check(&replay).unwrap().available);
    assert!(replay.active_path().is_err());
    r.install(&replay, 3).unwrap();
    assert_eq!(Some(1), replay.status().unwrap().rollback_version);
    assert!(replay.rollback(2).is_err());
    assert_eq!(replay.rollback(1).unwrap().active_version, 1);
}
#[test]
fn invalid_signature_expiry_changed_payload_and_interruption_preserve_active_pack() {
    let dir = TestDir::new();
    let mut r = Release::new();
    let u = r.run(&dir);
    r.publish(1, 2, &[]);
    r.check(&u).unwrap();
    r.install(&u, 2).unwrap();
    let before = u.active_path().unwrap().unwrap();
    let mut foreign = Release::new();
    foreign.publish(2, 3, &[]);
    assert!(foreign.check(&u).is_err());
    r.publish(2, 3, &[]);
    assert!(u.perform_check(true, &|s, _| r.fetch(s), 2000).is_err());
    r.check(&u).unwrap();
    assert!(r.install(&u, 4).is_err());
    r.pack.push(0);
    assert!(r.install(&u, 3).is_err());
    assert_eq!(before, u.active_path().unwrap().unwrap());
    assert!(u
        .perform_install(
            true,
            3,
            &|s, _| if s.ends_with(".sqlite") {
                Err(NET)
            } else {
                r.fetch(s)
            },
            1000,
            &|_| Ok(3)
        )
        .is_err());
    assert_eq!(u.status().unwrap().active_version, 2);
    r.publish(2, 3, &[]);
    assert!(u
        .perform_install(true, 3, &|s, _| r.fetch(s), 1000, &|_| Err(PACK))
        .is_err());
    assert!(u
        .perform_install(true, 3, &|s, _| r.fetch(s), 1000, &|_| Ok(77))
        .is_err());
    assert_eq!(u.status().unwrap().active_version, 2);
    fs::write(&before, b"damaged").unwrap();
    assert!(u.active_path().is_err());
    assert_eq!(u.rollback(1).unwrap().active_version, 1);
}
#[test]
fn accepts_only_compiled_origin_not_urls_or_credentials() {
    for s in [
        "http://bad.test",
        "https://bad.test/path",
        "https://ok.test@bad.test",
        "https://ok.test?x=1",
        "https://ok.test:1234",
        "https://.bad",
        "https://a..b",
    ] {
        assert!(!origin_ok(s), "{s}");
    }
    assert!(origin_ok("https://updates.example.org"));
}

#[test]
fn signed_sqlite_reopens_and_mismatched_schema_never_activates() {
    use super::super::medical_reference::Catalog;
    let dir = TestDir::new();
    let mut r = Release::new();
    let u = r.run(&dir);
    let file = dir.0.join("synthetic-source.sqlite");
    fs::write(
        &file,
        include_bytes!("../../medical-reference/medical-reference.sqlite"),
    )
    .unwrap();
    {
        let db = Connection::open(&file).unwrap();
        db.execute("UPDATE meta SET version=2", []).unwrap();
    }
    r.pack = fs::read(&file).unwrap();
    r.sign(1, 2, &[]);
    r.check(&u).unwrap();
    u.perform_install(true, 2, &|s, _| r.fetch(s), 1000, &Catalog::validate)
        .unwrap();
    let active = u.active_path().unwrap().unwrap();
    assert_eq!(Catalog::open(&active).unwrap().version(), 2);
    {
        let db = Connection::open(&file).unwrap();
        db.execute_batch("UPDATE meta SET version=3; CREATE TABLE extra(x);")
            .unwrap();
    }
    r.pack = fs::read(&file).unwrap();
    r.sign(2, 3, &[]);
    assert!(u
        .perform_install(true, 3, &|s, _| r.fetch(s), 1000, &Catalog::validate)
        .is_err());
    assert_eq!(u.active_path().unwrap().unwrap(), active);
}
#[test]
fn published_versions_cannot_be_redefined_and_only_one_prior_pack_is_retained() {
    let dir = TestDir::new();
    let mut r = Release::new();
    let u = r.run(&dir);
    for version in 2..=5 {
        r.publish(version, version, &[]);
        r.install(&u, version).unwrap();
    }
    let count = || {
        fs::read_dir(&dir.0)
            .unwrap()
            .flatten()
            .filter(|x| x.file_name().to_string_lossy().starts_with("pack-"))
            .count()
    };
    assert_eq!(count(), 2);
    r.pack.push(0);
    r.sign(6, 5, &[]);
    assert!(r.check(&u).is_err());
    r.publish(5, 5, &[4]);
    assert!(r.check(&u).is_err());
    assert_eq!(u.rollback(4).unwrap().active_version, 4);
    assert_eq!(count(), 1);
    assert_eq!(u.status().unwrap().rollback_version, Some(1));
}
