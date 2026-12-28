use super::*;
use std::{path::PathBuf,process::Command};

const PASS:&str="synthetic-sd02a-password";
const OP1:&str="11111111111111111111111111111111";
const OP2:&str="22222222222222222222222222222222";
struct Scratch(PathBuf);
impl Scratch{
    fn new()->Self{
        let p=std::env::temp_dir().join(format!("sd02a-{}",id().unwrap()));fs::create_dir(&p).unwrap();Self(p)
    }
    fn file(&self)->PathBuf{self.0.join("candidate-only.sqlite")}
    fn fixture(&self,name:&str)->Vec<u8>{
        if let Some(dir)=std::env::var_os("SPORT_FIXTURES"){return fs::read(PathBuf::from(dir).join(name)).unwrap();}
        let out=Command::new(if cfg!(windows){"python"}else{"python3"})
            .args(["-I","-B","-c",include_str!("../../../../fixtures/sport-contract/v1/encode.py")])
            .arg(&self.0).output().unwrap();
        assert!(out.status.success());fs::read(self.0.join(name)).unwrap()
    }
}
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn counts(db:&CandidateDb)->Vec<i64>{
    ["sport_import_batch","sport_source","sport_session","sport_stream_chunk","sport_interval",
     "activity_events","sport_link","sport_activity_head","sport_operation"].iter()
       .map(|table|db.conn.query_row(&format!("SELECT count(*) FROM {table}"),[],|r|r.get(0)).unwrap()).collect()
}

#[test]
fn fit_bytes_to_cipher_reopen_detail_and_exact_receipt(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let key=gate.unlock().unwrap();
    let mut db=CandidateDb::create(&scratch.file(),PASS,&gate).unwrap();
    let mut stage=Stage::default();let now=Instant::now();let bytes=scratch.fixture("base.fit");
    let p=stage.preview(&gate,&key,&bytes,now).unwrap();
    assert_eq!(p.file_hash,hex(&digest(&bytes)));
    assert_eq!(p.fact_hash,hex(&digest(include_bytes!("../../../../fixtures/sport-contract/v1/base.facts"))));
    assert_eq!(p.elapsed_ms,59000);assert_eq!(counts(&db),vec![0;9]);
    assert_eq!(stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::Unknown,now),Err(Reject::ReviewRequired));
    assert_eq!(counts(&db),vec![0;9]);
    let receipt=stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap();
    assert_eq!(receipt.projection.end_minute-receipt.projection.start_minute,1);
    assert_eq!(receipt.projection.distance_km.as_deref(),Some("1.235"));
    assert_eq!(counts(&db),vec![1,1,1,2,2,1,1,1,1]);
    assert_eq!(stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap(),receipt);
    assert_eq!(db.reconcile(&gate,&key,OP1).unwrap(),Some(receipt.clone()));
    assert_eq!(db.reconcile(&gate,&key,OP2).unwrap(),None);
    let dup=stage.preview(&gate,&key,&bytes,now).unwrap();
    assert_eq!(stage.commit(&mut db,&gate,&key,&dup.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Conflict));
    assert_eq!(stage.commit(&mut db,&gate,&key,&dup.ticket,OP2,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Conflict));
    let overlap=stage.preview(&gate,&key,&scratch.fixture("modern.fit"),now).unwrap();
    assert_eq!(stage.commit(&mut db,&gate,&key,&overlap.ticket,OP2,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Overlap));
    assert_eq!(counts(&db),vec![1,1,1,2,2,1,1,1,1]);
    assert_eq!(db.conn.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    drop(db);let encrypted=fs::read(scratch.file()).unwrap();assert!(!encrypted.starts_with(b"SQLite format 3\0"));
    assert!(CandidateDb::reopen(&scratch.file(),"wrong-password",&gate).is_err());
    let wrong=Gate::new("member-b");
    assert!(matches!(CandidateDb::reopen(&scratch.file(),PASS,&wrong),Err(Reject::Denied)));
    stage.lock(&mut gate);let key2=gate.unlock().unwrap();
    let mut db=CandidateDb::reopen(&scratch.file(),PASS,&gate).unwrap();
    assert_eq!(db.detail_facts(&gate,&key2,&receipt.activity_id).unwrap(),include_str!("../../../../fixtures/sport-contract/v1/base.facts"));
    assert_eq!(db.reconcile(&gate,&key2,OP1).unwrap(),Some(receipt.clone()));
    assert_eq!(Stage::default().commit(&mut db,&gate,&key2,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap(),receipt);
    assert_eq!(db.detail_facts(&gate,&key,&receipt.activity_id),Err(Reject::Denied));
}

#[test]
fn authorization_ticket_expiry_and_limits_are_fail_closed(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let a=gate.unlock().unwrap();
    let mut wrong=Gate::new("member-b");let b=wrong.unlock().unwrap();
    let mut db=CandidateDb::create(&scratch.file(),PASS,&gate).unwrap();
    let mut stage=Stage::default();let now=Instant::now();let bytes=scratch.fixture("base.fit");
    let mut bad=bytes.clone();bad[0]^=1;
    assert!(matches!(stage.preview(&gate,&a,&bad,now),Err(Reject::Invalid)));
    assert!(matches!(stage.preview(&gate,&a,&vec![0;MAX_BYTES+1],now),Err(Reject::Invalid)));
    assert!(matches!(stage.preview(&gate,&b,&bytes,now),Err(Reject::Denied)));
    let p=stage.preview(&gate,&a,&bytes,now).unwrap();
    assert_eq!(stage.commit(&mut db,&wrong,&b,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Denied));
    assert_eq!(stage.commit(&mut db,&gate,&a,&p.ticket,OP1,1,DayEvidence::ConfirmedUtc,now),Err(Reject::Conflict));
    assert_eq!(stage.commit(&mut db,&gate,&a,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now+TTL),Err(Reject::Expired));
    let p=stage.preview(&gate,&a,&bytes,now).unwrap();
    stage.tickets.get_mut(&p.ticket).unwrap().bytes[0]^=1;
    assert_eq!(stage.commit(&mut db,&gate,&a,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Invalid));
    stage.cancel(&gate,&a,&p.ticket).unwrap();
    assert_eq!(stage.commit(&mut db,&gate,&a,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Expired));
    for _ in 0..TICKET_MAX{stage.preview(&gate,&a,&bytes,now).unwrap();}
    assert!(matches!(stage.preview(&gate,&a,&bytes,now),Err(Reject::Invalid)));
    let pending=stage.tickets.keys().next().unwrap().clone();
    stage.lock(&mut gate);assert!(stage.tickets.is_empty());
    assert_eq!(stage.commit(&mut db,&gate,&a,&pending,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Denied));
    let a2=gate.unlock().unwrap();assert_ne!(a,a2);
    assert_eq!(stage.commit(&mut db,&gate,&a2,&pending,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Expired));
    assert_eq!(counts(&db),vec![0;9]);
}

#[test]
fn failure_rolls_back_every_domain_and_reconcile_is_read_only(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let a=gate.unlock().unwrap();
    let mut db=CandidateDb::create(&scratch.file(),PASS,&gate).unwrap();let mut stage=Stage::default();let now=Instant::now();
    let p=stage.preview(&gate,&a,&scratch.fixture("base.fit"),now).unwrap();
    db.conn.execute_batch("CREATE TRIGGER synthetic_fail BEFORE INSERT ON sport_operation BEGIN SELECT RAISE(ABORT,'synthetic'); END;").unwrap();
    assert_eq!(stage.commit(&mut db,&gate,&a,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Storage));
    assert_eq!(counts(&db),vec![0;9]);assert_eq!(db.reconcile(&gate,&a,OP1).unwrap(),None);
    db.conn.execute_batch("DROP TRIGGER synthetic_fail").unwrap();
    let r=stage.commit(&mut db,&gate,&a,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap();
    assert_eq!(db.reconcile(&gate,&a,OP1).unwrap(),Some(r.clone()));
    db.conn.execute("UPDATE sport_stream_chunk SET payload=?1 WHERE metric='POWER'",[b"corrupt".as_slice()]).unwrap();
    assert_eq!(db.detail_facts(&gate,&a,&r.activity_id),Err(Reject::Storage));
    db.conn.execute("UPDATE sport_operation SET receipt=?1",[b"corrupt".as_slice()]).unwrap();
    assert_eq!(db.reconcile(&gate,&a,OP1),Err(Reject::Storage));
}
#[test]
fn large_fixture_is_chunked_and_reconstructed_without_truncation(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let key=gate.unlock().unwrap();
    let mut db=CandidateDb::create(&scratch.file(),PASS,&gate).unwrap();let mut stage=Stage::default();let now=Instant::now();
    let p=stage.preview(&gate,&key,&scratch.fixture("limit.fit"),now).unwrap();
    let r=stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap();
    let points:i64=db.conn.query_row("SELECT sum(point_count) FROM sport_stream_chunk",[],|r|r.get(0)).unwrap();
    let blocks:i64=db.conn.query_row("SELECT count(*) FROM sport_stream_chunk",[],|r|r.get(0)).unwrap();
    assert_eq!((points,blocks),(4096,17));assert_eq!(db.detail_facts(&gate,&key,&r.activity_id).unwrap(),include_str!("../../../../fixtures/sport-contract/v1/limit.facts"));
}


#[test]
fn actual_guard_revokes_after_preview_parse_and_before_ticket_delivery(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let key=gate.unlock().unwrap();
    let mut stage=Stage::default();let bytes=scratch.fixture("base.fit");let now=Instant::now();
    gate.revoke_on_check.set(Some(2));
    assert!(matches!(stage.preview(&gate,&key,&bytes,now),Err(Reject::Denied)));
    assert!(stage.tickets.is_empty());
}
#[test]
fn actual_guard_revokes_before_atomic_commit_and_after_commit_reconciles(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let key=gate.unlock().unwrap();
    let mut db=CandidateDb::create(&scratch.file(),PASS,&gate).unwrap();
    let mut stage=Stage::default();let bytes=scratch.fixture("base.fit");let now=Instant::now();
    let p=stage.preview(&gate,&key,&bytes,now).unwrap();
    gate.revoke_on_check.set(Some(2)); // after all nine INSERTs, before SQL COMMIT
    assert_eq!(stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Denied));
    assert_eq!(counts(&db),vec![0;9]);
    assert_eq!(db.reconcile(&gate,&key,OP1),Err(Reject::Denied));
    let key=gate.unlock().unwrap();
    let p=stage.preview(&gate,&key,&bytes,now).unwrap();
    gate.revoke_on_check.set(Some(3)); // transaction committed, delivery forbidden
    assert_eq!(stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Denied));
    assert_eq!(counts(&db),vec![1,1,1,2,2,1,1,1,1]);
    assert_eq!(db.reconcile(&gate,&key,OP1),Err(Reject::Denied));
    let key=gate.unlock().unwrap();
    let r=db.reconcile(&gate,&key,OP1).unwrap().unwrap();
    let replay=stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap();
    assert_eq!(r,replay);
    assert_eq!(counts(&db),vec![1,1,1,2,2,1,1,1,1]);
}
#[test]
fn actual_guard_revokes_during_exact_replay_before_receipt_delivery(){
    let scratch=Scratch::new();let mut gate=Gate::new("member-a");let key=gate.unlock().unwrap();
    let mut db=CandidateDb::create(&scratch.file(),PASS,&gate).unwrap();
    let mut stage=Stage::default();let now=Instant::now();let bytes=scratch.fixture("base.fit");
    let p=stage.preview(&gate,&key,&bytes,now).unwrap();
    let original=stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now).unwrap();
    gate.revoke_on_check.set(Some(2));
    assert_eq!(stage.commit(&mut db,&gate,&key,&p.ticket,OP1,0,DayEvidence::ConfirmedUtc,now),Err(Reject::Denied));
    let key=gate.unlock().unwrap();
    assert_eq!(db.reconcile(&gate,&key,OP1).unwrap(),Some(original));
    assert_eq!(counts(&db),vec![1,1,1,2,2,1,1,1,1]);
}
