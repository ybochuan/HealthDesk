//! Test-only native acceptance gate. Include only in an isolated copy of lib.rs
//! via #[cfg(test)] #[path = "f1_native_archive_tests.rs"] mod f1_native_archive_gate;
//! No production format, schema, IPC, authorization or archive is changed.
//! All members, passwords, facts, private-envelope bytes and receipts are synthetic.
use super::*;
use crate::p4_weather_history::{scope_v2, transfer::RequestedScope};
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};
use std::io::Write;
use zeroize::Zeroize;

const SOURCE_PASS: &str = "F1 synthetic source password!";
const ARCHIVE_PASS: &str = "F1 synthetic archive password!";
const RESTORE_PASS: &str = "F1 synthetic new owner password!";
const PRIVATE_PASS: &str = "F1 synthetic independent envelope key!";
const BAD: &str = error_codes::RESTORE_SCHEMA_UNSUPPORTED;

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Self> {
        let p=std::env::temp_dir().join(format!("hd-f1-native-{}",crate::id()?));
        fs::create_dir(&p).storage()?;
        Ok(Self(p))
    }
    fn path(&self,n:&str)->PathBuf {self.0.join(n)}
}
impl Drop for Scratch {
    fn drop(&mut self) {let _=fs::remove_dir_all(&self.0);}
}
fn fake_entry() -> Result<Entry> {
    Ok(Entry {
        id:crate::id()?,kind:"weight".into(),date:"2026-12-24".into(),
        time:"08:00".into(),zone:"Asia/Shanghai".into(),offset:480,
        values:vec!["61.200".into()],context:String::new(),note:"F1 ordinary fixture".into(),
        source:None,batch:None,
    })
}
fn opaque_fixture(v:&mut Vault,t:&str)->Result<()> {
    // Same existing native fixture API as family_backup_tests; no private read grant.
    let mut recovery=v.create_private(t,PrivateModule::SafetyCard,PRIVATE_PASS,"F1 isolated opaque-envelope fixture")?;
    recovery.zeroize();
    Ok(())
}
fn sha(data:&[u8])->String {
    Sha256::digest(data).iter().map(|b|format!("{b:02x}")).collect()
}
fn gate()->Result<()> {Ok(())}
fn cipher_file(p:&Path)->Result<Vec<u8>> {
    let bytes=fs::read(p).storage()?;
    assert!(!bytes.is_empty() && !bytes.starts_with(b"SQLite format 3\0"));
    Ok(bytes)
}
fn assert_preserved(p:&Path,before:&[u8])->Result<()> {
    // Do not format encrypted content, private envelope or keys in failures.
    assert!(fs::read(p).storage()?==before,"fixture bytes changed");
    Ok(())
}

#[test]
fn actual_v1_and_scoped_v2_member_copiers_keep_legacy_meaning()->Result<()> {
    let scratch=Scratch::new()?;
    let mut v=Vault::new(scratch.path("member"))?;
    let s=v.unlock(None,SOURCE_PASS)?;
    let entry=fake_entry()?;
    v.add(&s.token,entry.clone())?;
    opaque_fixture(&mut v,&s.token)?;
    let source_path=v.path(&s.profile,false)?;
    let v1_id=v.backup(&s.token,ARCHIVE_PASS)?;
    let v1_path=v.path(&v1_id,true)?;
    v.lock();
    let old_bytes=cipher_file(&source_path)?;
    let v1_bytes=cipher_file(&v1_path)?;
    let source=crate::open(&source_path,SOURCE_PASS,false,true)?;
    let private=private_space::snapshot_any(&source)?;
    assert!(private.is_some());
    let v1=crate::open(&v1_path,ARCHIVE_PASS,false,true)?;
    assert!(crate::read(&v1)?==vec![entry.clone()]);
    assert!(private_space::snapshot_any(&v1)?==private);
    drop(v1);
    assert!(read_probe(&v1_path,ARCHIVE_PASS).is_err());
    assert_preserved(&v1_path,&v1_bytes)?;
    let account=crate::id()?;
    for (scope,name) in [(RequestedScope::Full,"full.hdb"),(RequestedScope::HealthOnly,"health-only.hdb")] {
        let path=scratch.path(name);
        let backup=crate::id()?;
        // Real scope_v2 pack used by scoped family backup, no alternate copier.
        let binding=scope_v2::pack(&source,&path,ARCHIVE_PASS,&account,&s.profile,&backup,scope,&gate)?;
        let bytes=cipher_file(&path)?;
        let copied=crate::encrypted_db(&path,ARCHIVE_PASS,false,true)?;
        assert!(binding.matches(&account,Some(&s.profile),&backup));
        assert!(binding.scope()==scope);
        scope_v2::verify_scope(&copied,&binding,&gate)?;
        crate::verify(&copied)?;
        assert!(crate::read(&copied)?==vec![entry.clone()]);
        // HealthOnly is the old weather scope, NOT ordinary-only. Compare only
        // native opaque envelope equality, not its content or its independent grant.
        assert!(private_space::snapshot_any(&copied)?==private);
        drop(copied);
        assert!(crate::open(&path,ARCHIVE_PASS,false,true).err()==Some(BAD));
        assert!(crate::open(&path,ARCHIVE_PASS,false,false).err()==Some(BAD));
        assert!(read_probe(&path,ARCHIVE_PASS).is_err());
        assert_preserved(&path,&bytes)?;
    }
    drop(source);
    assert_preserved(&source_path,&old_bytes)?;
    Ok(())
}

fn fixture_group()->Result<crate::ingest_contract::Group> {
    // Exact original R3 tests use the first golden batch with device_bridge.
    let golden:serde_json::Value=serde_json::from_str(include_str!("../../../p0/fixtures/mobile-ingest-r0/golden.json")).storage()?;
    let mut payload=golden[0]["batch"].clone();
    payload["source"]["channel"]=serde_json::json!("device_bridge");
    let raw=serde_json::to_vec(&payload).storage()?;
    let (batch,projections,digest)=crate::ingest_contract::validate_device(&raw)?;
    Ok(crate::ingest_contract::Group{
        package_id:crate::id()?,slot_id:crate::id()?,slot_label:String::new(),claimed_mode:"self".into(),
        batch,projections,digest,wire_digest:sha(&raw),
    })
}

#[test]
fn actual_scoped_family_restore_keeps_old_receipt_and_remaps_owner()->Result<()> {
    let scratch=Scratch::new()?;
    let mut a=Accounts::new(scratch.path("family-root"))?;
    let mut menu=a.authenticate("F1 source family",SOURCE_PASS,true)?;
    let account=menu.account_id.clone();
    let member=menu.self_member_id.clone();
    let session=a.enter(&menu.token,&member)?;
    let entry=fake_entry()?;
    let binding=crate::id()?;
    let origin=crate::r3_delivery::historical_scope(&account,&member,&binding,1)?;
    let group=fixture_group()?;
    let (ns,instance,bid)=(group.batch["source"]["namespace"].as_str().ok_or(BAD)?,
                          group.batch["source"]["instance"].as_str().ok_or(BAD)?,
                          group.batch["batch_id"].as_str().ok_or(BAD)?);
    let expected_private;
    let expected_ledger;
    let source_path;
    {
        let v=a.current()?;
        v.add(&session.token,entry.clone())?;
        opaque_fixture(v,&session.token)?;
        let op=v.operation_guard(&session.token)?;
        let db=v.db(&session.token)?;
        // Test-only native ledger commit, no DeviceGrant, no network and no ACK.
        let tx=db.transaction().storage()?;
        let receipt=crate::ingest_ledger::commit_tx(&tx,&op,&group,&"e".repeat(32),&member,Some(origin.clone()))?;
        assert_eq!(receipt.inserted,1);
        tx.commit().storage()?;
        op.check()?;
        expected_private=private_space::snapshot_any(db)?;
        assert!(expected_private.is_some());
        expected_ledger=crate::ingest_ledger::copy_guarded(db,None,&||op.check())?;
        assert!(crate::ingest_ledger::device_counts(db,&origin,ns,instance,bid,&group.digest)?.is_some());
        source_path=v.path(&member,false)?;
    }
    menu=a.leave(&session.token)?;
    let source_bytes=cipher_file(&source_path)?;
    for (scope,mode,username) in [
        (RequestedScope::Full,scope_v2::RestoreMode::Full,"F1 restored full"),
        (RequestedScope::HealthOnly,scope_v2::RestoreMode::HealthOnlyRestore,"F1 restored health"),
    ] {
        menu=a.authenticate("F1 source family",SOURCE_PASS,false)?;
        let id=a.backup_scoped_family(&menu.token,vec![(member.clone(),scope)],ARCHIVE_PASS)?;
        let archive=a.family_backup_folder(&menu.token)?.join(format!("{id}.hdfamily"));
        let bytes=cipher_file(&archive)?;
        let p=a.preview_family_backup(&menu.token,&id,ARCHIVE_PASS)?;
        assert_eq!(p.members.len(),1);
        assert_eq!(p.self_source_member_id,member);
        assert!(a.preview_family_backup(&menu.token,&id,SOURCE_PASS).is_err());
        // Legacy unscoped restore must not reinterpret a scoped family.
        assert!(a.restore_family(&menu.token,&id,ARCHIVE_PASS,"F1 forbidden legacy restore",RESTORE_PASS,&p.digest).is_err());
        if scope==RequestedScope::HealthOnly {
            assert!(a.restore_scoped_family(&menu.token,&id,ARCHIVE_PASS,"F1 forbidden full restore",RESTORE_PASS,
                &p.digest,vec![(member.clone(),scope_v2::RestoreMode::Full)]).is_err());
        }
        assert_preserved(&archive,&bytes)?;
        let r=a.restore_scoped_family(&menu.token,&id,ARCHIVE_PASS,username,RESTORE_PASS,&p.digest,vec![(member.clone(),mode)])?;
        assert_ne!(r.account_id,account);
        let target=a.authenticate(username,RESTORE_PASS,false)?;
        assert_eq!(target.account_id,r.account_id);
        assert_ne!(target.self_member_id,member);
        let target_session=a.enter(&target.token,&target.self_member_id)?;
        assert!(target_session.entries==vec![entry.clone()]);
        let v=a.current()?;
        let op=v.operation_guard(&target_session.token)?;
        let db=v.db(&target_session.token)?;
        assert!(private_space::snapshot_any(db)?==expected_private);
        assert!(crate::ingest_ledger::copy_guarded(db,None,&||op.check())?==expected_ledger);
        // Actual preserved receipt is locatable by ORIGINAL partition and generation,
        // but not by the new account/member or a renewed generation. This is not live authority.
        assert!(crate::ingest_ledger::device_counts(db,&origin,ns,instance,bid,&group.digest)?.is_some());
        let new_origin=crate::r3_delivery::historical_scope(&target.account_id,&target.self_member_id,&binding,1)?;
        assert_ne!(origin.partition,new_origin.partition);
        assert!(crate::ingest_ledger::device_counts(db,&new_origin,ns,instance,bid,&group.digest)?.is_none());
        let next=crate::r3_delivery::historical_scope(&account,&member,&binding,2)?;
        assert_eq!(origin.partition,next.partition);
        assert!(crate::ingest_ledger::device_counts(db,&next,ns,instance,bid,&group.digest)?.is_none());
        assert!(crate::ingest_ledger::device_counts(db,&origin,ns,instance,bid,&"f".repeat(64)).is_err());
        op.check()?;
        a.logout();
        assert_preserved(&archive,&bytes)?;
        assert_preserved(&source_path,&source_bytes)?;
    }
    Ok(())
}

// The following narrowly scoped measurement fixture is intentionally NOT a
// product archive or coverage claim. It may contain only one test domain.
const PROBE_FMT:&str="HealthDesk-ordinary-fixture-only/1";
const PROBE_DDL:&str=r#"
CREATE TABLE member_archive_scope_ordinary_f1_fixture(
 slot INTEGER PRIMARY KEY CHECK(slot=1), format TEXT NOT NULL,
 rows INTEGER NOT NULL CHECK(rows>=0), digest TEXT NOT NULL) STRICT;
CREATE TABLE ordinary_probe_rows(seq INTEGER PRIMARY KEY, payload TEXT NOT NULL) STRICT;
"#;
#[derive(Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
struct ProbeRow {entry:Entry,created:String}
#[derive(Default)]
struct Trace {reads:Vec<(String,String)>,denied:u64}
fn authorize_ordinary(db:&Connection)->Arc<Mutex<Trace>> {
    let seen=Arc::new(Mutex::new(Trace::default()));
    let log=seen.clone();
    db.authorizer(Some(move |ctx:AuthContext<'_>| {
        let mut trace=match log.lock(){Ok(t)=>t,Err(_)=>return Authorization::Deny};
        if ctx.accessor.is_some(){trace.denied+=1;return Authorization::Deny}
        match ctx.action {
            AuthAction::Select=>Authorization::Allow,
            AuthAction::Read{table_name,column_name} if ctx.database_name==Some("main") &&
                ((table_name=="measurements"&&matches!(column_name,"id"|"payload"|"seq"))||
                 (table_name=="audit"&&matches!(column_name,"entry_id"|"created"|"action")))=>{
                trace.reads.push((table_name.into(),column_name.into()));
                Authorization::Allow
            }
            _=>{trace.denied+=1;Authorization::Deny}
        }
    }));
    seen
}
fn clear_authorizer(db:&Connection) {
    db.authorizer(None::<fn(AuthContext<'_>)->Authorization>);
}
fn projection(source:&Connection)->Result<Vec<ProbeRow>> {
    crate::read(source)?.into_iter().map(|entry|{
        let created=source.query_row("SELECT created FROM audit WHERE entry_id=? AND action='create'",
            [&entry.id],|r|r.get::<_,String>(0)).storage()?;
        if created.is_empty(){return Err(BAD)}
        Ok(ProbeRow{entry,created})
    }).collect()
}
fn seal_probe(path:&Path,password:&str,rows:&[ProbeRow])->Result<()> {
    let mut db=crate::encrypted_db(path,password,true,false)?;
    let tx=db.transaction().storage()?;
    tx.execute_batch(PROBE_DDL).storage()?;
    tx.pragma_update(None,"user_version",1u32).storage()?;
    for (i,row) in rows.iter().enumerate(){
        let encoded=serde_json::to_string(row).storage()?;
        tx.execute("INSERT INTO ordinary_probe_rows VALUES(?,?)",params![i+1,encoded]).storage()?;
    }
    let digest=sha(&serde_json::to_vec(rows).storage()?);
    tx.execute("INSERT INTO member_archive_scope_ordinary_f1_fixture VALUES(1,?,?,?)",params![PROBE_FMT,rows.len(),digest]).storage()?;
    tx.commit().storage()?;
    Ok(())
}
fn read_probe(path:&Path,password:&str)->Result<Vec<ProbeRow>> {
    let db=crate::encrypted_db(path,password,false,true)?;
    // Recognize only this fixture header first; never infer ordinary coverage
    // by examining or subtracting the legacy/private schema.
    let (format,count,digest):(String,i64,String)=db.query_row(
        "SELECT format,rows,digest FROM member_archive_scope_ordinary_f1_fixture WHERE slot=1",
        [],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|BAD)?;
    if format!=PROBE_FMT||!(0..=100).contains(&count){return Err(BAD)}
    let reference=Connection::open_in_memory().storage()?;
    reference.execute_batch(PROBE_DDL).storage()?;
    if crate::schema_objects(&db)?!=crate::schema_objects(&reference)? ||
        db.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).storage()?!=1 ||
        db.query_row("SELECT count(*) FROM member_archive_scope_ordinary_f1_fixture",[],|r|r.get::<_,i64>(0)).storage()?!=1 ||
        db.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).storage()?!="ok" ||
        db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()? {
        return Err(BAD)
    }
    let mut q=db.prepare("SELECT seq,payload FROM ordinary_probe_rows ORDER BY seq").storage()?;
    let mut iter=q.query([]).storage()?;
    let mut rows=Vec::new();
    let mut seen=std::collections::BTreeSet::new();
    while let Some(row)=iter.next().storage()?{
        if rows.len()>=count as usize||row.get::<_,i64>(0).storage()?!=rows.len() as i64+1{return Err(BAD)}
        let payload:String=row.get(1).storage()?;
        let rec:ProbeRow=serde_json::from_str(&payload).map_err(|_|BAD)?;
        if serde_json::to_string(&rec).storage()?!=payload||!crate::valid(&rec.entry)||
            rec.created.is_empty()||!seen.insert(rec.entry.id.clone()){return Err(BAD)}
        rows.push(rec);
    }
    if rows.len()!=count as usize||sha(&serde_json::to_vec(&rows).storage()?)!=digest{return Err(BAD)}
    Ok(rows)
}

#[test]
fn draft_ordinary_sqlcipher_probe_noninterference_and_legacy_refusal()->Result<()> {
    let scratch=Scratch::new()?;
    let mut v=Vault::new(scratch.path("plain-ordinary-member"))?;
    let s=v.unlock(None,SOURCE_PASS)?;
    let entry=fake_entry()?;
    v.add(&s.token,entry.clone())?;
    let a=v.path(&s.profile,false)?;
    v.lock();
    let ordinary_bytes=cipher_file(&a)?;
    // Isolated exact closed encrypted fixture copy retains ordinary audit time.
    // This is not a portable backup format or a live DB file copy.
    let mut v2=Vault::new(scratch.path("opaque-ordinary-member"))?;
    let b=v2.path(&s.profile,false)?;
    fs::OpenOptions::new().create_new(true).write(true).open(&b).storage()?.write_all(&ordinary_bytes).storage()?;
    let s2=v2.unlock(Some(s.profile.clone()),SOURCE_PASS)?;
    opaque_fixture(&mut v2,&s2.token)?;
    v2.lock();
    let opaque_bytes=cipher_file(&b)?;
    let mut projected=vec![];
    let mut traces=vec![];
    let mut outputs=vec![];
    for (index,path) in [&a,&b].into_iter().enumerate(){
        let source=crate::open(path,SOURCE_PASS,false,true)?;
        let trace=authorize_ordinary(&source);
        let rows=projection(&source)?;
        let t=trace.lock().map_err(|_|BAD)?;
        assert_eq!(t.denied,0);
        assert!(!t.reads.is_empty());
        traces.push(t.reads.clone());
        drop(t);
        if index==1 {
            // Proof of refusal of even an existence probe on the real SQLite authorizer.
            assert!(source.prepare("SELECT name FROM sqlite_schema WHERE name='private_spaces'").is_err());
            assert!(trace.lock().map_err(|_|BAD)?.denied>0);
        }
        clear_authorizer(&source);
        drop(source);
        let out=scratch.path(&format!("probe-{index}.hdb"));
        seal_probe(&out,ARCHIVE_PASS,&rows)?;
        let bytes=cipher_file(&out)?;
        let reopened=read_probe(&out,ARCHIVE_PASS)?;
        assert!(reopened==rows);
        assert!(read_probe(&out,SOURCE_PASS).is_err());
        assert!(crate::open(&out,ARCHIVE_PASS,false,true).err()==Some(BAD));
        assert!(crate::open(&out,ARCHIVE_PASS,false,false).err()==Some(BAD));
        assert_preserved(&out,&bytes)?;
        let db=crate::encrypted_db(&out,ARCHIVE_PASS,false,true)?;
        outputs.push(crate::schema_objects(&db)?);
        projected.push(rows);
    }
    assert!(projected[0]==projected[1]);
    assert!(traces[0]==traces[1]);
    assert!(outputs[0]==outputs[1]);
    assert!(projected[0][0].entry==entry);
    assert_preserved(&a,&ordinary_bytes)?;
    assert_preserved(&b,&opaque_bytes)?;
    // Test actual old scoped reader rejection against this new marked probe.
    let source=crate::open(&a,SOURCE_PASS,false,true)?;
    let legacy=scratch.path("scoped-old.hdb");
    let account=crate::id()?;
    let backup=crate::id()?;
    let binding=scope_v2::pack(&source,&legacy,ARCHIVE_PASS,&account,&s.profile,&backup,RequestedScope::Full,&gate)?;
    let original=cipher_file(&legacy)?;
    let out=scratch.path("probe-0.hdb");
    let new_bytes=cipher_file(&out)?;
    let proposed=crate::encrypted_db(&out,ARCHIVE_PASS,false,true)?;
    assert!(scope_v2::verify_scope(&proposed,&binding,&gate).is_err());
    drop(proposed);
    assert!(read_probe(&legacy,ARCHIVE_PASS).is_err());
    assert_preserved(&legacy,&original)?;
    // Extra table on a separate encrypted test copy must not pass the probe reader.
    let changed=scratch.path("probe-extra-copy.hdb");
    fs::copy(&out,&changed).storage()?;
    let db=crate::encrypted_db(&changed,ARCHIVE_PASS,false,false)?;
    db.execute_batch("CREATE TABLE unexpected_fixture(x INTEGER)").storage()?;
    drop(db);
    assert!(read_probe(&changed,ARCHIVE_PASS).is_err());
    assert_preserved(&out,&new_bytes)?;
    Ok(())
}
