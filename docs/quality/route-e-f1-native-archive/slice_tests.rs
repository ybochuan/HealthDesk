//! Real bundled SQLCipher native slice. All paths and rows are synthetic.
use super::*;
use rusqlite::hooks::{AuthAction,AuthContext,Authorization};
use std::sync::{Arc,Mutex,atomic::{AtomicUsize,Ordering}};
const PASS:&str="F1 encrypted fixture key only!";
const WRONG:&str="F1 incorrect fixture key only!";
const BAD:&str=ec::RESTORE_SCHEMA_UNSUPPORTED;
static NEXT:AtomicUsize=AtomicUsize::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new()->Result<Self>{
        let path=std::env::temp_dir().join(format!("hd-f1-slice-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::SeqCst)));
        fs::create_dir(&path).storage()?;
        Ok(Self(path))
    }
    fn path(&self,name:&str)->PathBuf{self.0.join(name)}
}
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn check_file(p:&Path)->Result<Vec<u8>>{
    let bytes=fs::read(p).storage()?;
    assert!(!bytes.starts_with(b"SQLite format 3\0")&&!bytes.is_empty());
    Ok(bytes)
}
fn unchanged(p:&Path,before:&[u8])->Result<()>{
    assert!(fs::read(p).storage()?==before,"synthetic encrypted bytes changed");
    Ok(())
}
fn cipher_integrity(db:&Connection)->Result<()>{
    let cipher:String=db.query_row("PRAGMA cipher_version",[],|r|r.get(0)).storage()?;
    assert!(!cipher.is_empty());
    assert_eq!(db.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).storage()?,"ok");
    assert!(!db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()?);
    Ok(())
}
fn source_file(path:&Path,opaque:bool)->Result<()>{
    let db=encrypted_db(path,PASS,true,false)?;
    db.execute_batch("CREATE TABLE ordinary_fact(id TEXT PRIMARY KEY,value TEXT NOT NULL) STRICT; INSERT INTO ordinary_fact VALUES('A','61.200');").storage()?;
    if opaque {
        db.execute_batch("CREATE TABLE excluded_fixture(opaque BLOB); INSERT INTO excluded_fixture VALUES(x'998877661122');").storage()?;
    }
    cipher_integrity(&db)
}
#[test]
fn actual_cipher_wrong_key_and_damage_never_rewrite()->Result<()>{
    let tmp=Scratch::new()?;
    let p=tmp.path("source.db");
    source_file(&p,true)?;
    let good=check_file(&p)?;
    let db=encrypted_db(&p,PASS,false,true)?;
    let version:String=db.query_row("PRAGMA cipher_version",[],|r|r.get(0)).storage()?;
    println!("bundled native cipher_version={version}");
    cipher_integrity(&db)?;
    assert_eq!(db.query_row("SELECT value FROM ordinary_fact",[],|r|r.get::<_,String>(0)).storage()?,"61.200");
    drop(db);
    let wrong=encrypted_db(&p,WRONG,false,true).and_then(|db|db.query_row("SELECT value FROM ordinary_fact",[],|r|r.get::<_,String>(0)).storage());
    assert!(wrong.is_err());
    unchanged(&p,&good)?;
    let damaged=tmp.path("damaged-copy.db");
    let mut corrupt=good.clone();corrupt[0]^=0x40;
    fs::write(&damaged,&corrupt).storage()?;
    assert!(encrypted_db(&damaged,PASS,false,true).and_then(|db|db.query_row("SELECT value FROM ordinary_fact",[],|r|r.get::<_,String>(0)).storage()).is_err());
    unchanged(&damaged,&corrupt)?;
    assert!(encrypted_db(&p,PASS,true,false).is_err());
    unchanged(&p,&good)?;
    Ok(())
}
fn old_header(path:&Path)->Result<()>{
    source_file(path,false)?;
    let db=encrypted_db(path,PASS,false,false)?;
    // An exact legacy scope header L47-53 and one row only. This is NOT a
    // real legacy manifest/copier authorization, just the original layout gate.
    db.execute_batch(legacy_scope::HEADER_DDL).storage()?;
    db.execute("INSERT INTO member_archive_scope_v2 VALUES(1,?,?)",params!["{}","a".repeat(64)]).storage()?;
    Ok(())
}
#[test]
fn original_scope_parser_and_reserved_header_on_native_cipher()->Result<()>{
    use legacy_intent::{RequestedScope,parse_scope_intent};
    assert_eq!(parse_scope_intent(r#"{"schemaVersion":2,"requestedScope":"full"}"#)?,RequestedScope::Full);
    assert_eq!(parse_scope_intent(r#"{"schemaVersion":2,"requestedScope":"healthOnly"}"#)?,RequestedScope::HealthOnly);
    for bad in [r#"{"schemaVersion":2,"requestedScope":"ordinaryOnly"}"#,r#"{"schemaVersion":3,"requestedScope":"full"}"#]{
        assert!(parse_scope_intent(bad).is_err());
    }
    let tmp=Scratch::new()?;
    let p=tmp.path("legacy-layout.db");
    old_header(&p)?;
    let before=check_file(&p)?;
    let db=encrypted_db(&p,PASS,false,true)?;
    assert!(legacy_scope::layout_header(&db)?);
    assert_eq!(legacy_scope::reject_legacy_header(&db),Err(BAD));
    drop(db);
    unchanged(&p,&before)?;
    let plain=tmp.path("no-scope.db");
    source_file(&plain,false)?;
    let plain_bytes=check_file(&plain)?;
    let db=encrypted_db(&plain,PASS,false,true)?;
    assert!(!legacy_scope::layout_header(&db)?);
    assert!(legacy_scope::reject_legacy_header(&db).is_ok());
    db.execute_batch("CREATE TEMP TABLE Member_Archive_Scope_Unknown(x)").storage()?;
    assert_eq!(legacy_scope::reject_legacy_header(&db),Err(BAD));
    assert!(legacy_scope::layout_header(&db).is_err());
    drop(db);
    unchanged(&plain,&plain_bytes)?;
    Ok(())
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {id:String,value:String}
#[derive(Default)]
struct Trace {reads:Vec<(String,String)>,denied:u64}
fn authorizer(db:&Connection)->Arc<Mutex<Trace>>{
    let trace=Arc::new(Mutex::new(Trace::default()));
    let copy=trace.clone();
    db.authorizer(Some(move |ctx:AuthContext<'_>|{
        let mut t=match copy.lock(){Ok(t)=>t,Err(_)=>return Authorization::Deny};
        if ctx.accessor.is_some(){t.denied+=1;return Authorization::Deny}
        match ctx.action{
            AuthAction::Select=>Authorization::Allow,
            AuthAction::Read{table_name,column_name} if ctx.database_name==Some("main")&&
                table_name=="ordinary_fact"&&matches!(column_name,"id"|"value")=>{
                t.reads.push((table_name.into(),column_name.into()));
                Authorization::Allow
            }
            _=>{t.denied+=1;Authorization::Deny}
        }
    }));
    trace
}
fn clear_authorizer(db:&Connection){db.authorizer(None::<fn(AuthContext<'_>)->Authorization>);}
fn select_rows(db:&Connection)->Result<Vec<Row>>{
    let mut q=db.prepare("SELECT id,value FROM ordinary_fact ORDER BY id").storage()?;
    let rows=q.query_map([],|r|Ok(Row{id:r.get(0)?,value:r.get(1)?})).storage()?
        .collect::<rusqlite::Result<Vec<_>>>().storage()?;
    Ok(rows)
}
const FMT:&str="HealthDesk-ordinary-native-slice-fixture/1";
const PROBE_DDL:&str=r#"
CREATE TABLE member_archive_scope_ordinary_f1_fixture(slot INTEGER PRIMARY KEY CHECK(slot=1),format TEXT NOT NULL,row_count INTEGER NOT NULL,digest TEXT NOT NULL) STRICT;
CREATE TABLE ordinary_probe_rows(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL) STRICT;
"#;
fn valid_row(row:&Row)->bool {
    !row.id.is_empty()&&row.id.len()<=64&&row.id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-')
        &&!row.value.is_empty()&&row.value.len()<=64&&row.value.bytes().all(|b|b.is_ascii_digit()||b==b'.')
}
fn valid_rows(rows:&[Row])->bool {
    rows.len()<=100&&rows.iter().all(valid_row)&&rows.windows(2).all(|w|w[0].id<w[1].id)
}
fn seal_probe(path:&Path,rows:&[Row],gate:&impl Fn()->Result<()>)->Result<()>{
    gate()?;
    if !valid_rows(rows){return Err(BAD)}
    // Only after independent create-new succeeds may this test discard its own stage.
    let mut db=encrypted_db(path,PASS,true,false)?;
    let result=(||{
        let tx=db.transaction().storage()?;
        tx.execute_batch(PROBE_DDL).storage()?;
        tx.pragma_update(None,"user_version",1u32).storage()?;
        for (i,row) in rows.iter().enumerate(){
            tx.execute("INSERT INTO ordinary_probe_rows VALUES(?,?)",params![i+1,serde_json::to_string(row).storage()?]).storage()?;
        }
        tx.execute("INSERT INTO member_archive_scope_ordinary_f1_fixture VALUES(1,?,?,?)",
            params![FMT,rows.len(),hex(&serde_json::to_vec(rows).storage()?)]).storage()?;
        gate()?;
        tx.commit().storage()?;
        gate()
    })();
    drop(db);
    if result.is_err(){discard_created(path)}
    result
}
fn read_probe(path:&Path,password:&str)->Result<Vec<Row>>{
    let db=encrypted_db(path,password,false,true)?;
    // Recognize our distinct fixture header first, never infer coverage from
    // legacy/unknown table presence or inspect a source excluded-domain layout.
    let (format,count,digest):(String,i64,String)=db.query_row(
        "SELECT format,row_count,digest FROM member_archive_scope_ordinary_f1_fixture WHERE slot=1",
        [],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|BAD)?;
    if format!=FMT||!(0..=100).contains(&count){return Err(BAD)}
    let reference=Connection::open_in_memory().storage()?;
    reference.execute_batch(PROBE_DDL).storage()?;
    if schema_objects(&db)?!=schema_objects(&reference)?||
        db.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).storage()?!=1||
        db.query_row("SELECT count(*) FROM member_archive_scope_ordinary_f1_fixture",[],|r|r.get::<_,i64>(0)).storage()?!=1||
        db.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).storage()?!="ok"||
        db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()?{return Err(BAD)}
    let mut stmt=db.prepare("SELECT seq,payload FROM ordinary_probe_rows ORDER BY seq").storage()?;
    let mut iter=stmt.query([]).storage()?;
    let mut rows=vec![];
    while let Some(r)=iter.next().storage()?{
        if rows.len()>=count as usize||r.get::<_,i64>(0).storage()?!=rows.len() as i64+1{return Err(BAD)}
        let raw:String=r.get(1).storage()?;
        let row:Row=serde_json::from_str(&raw).map_err(|_|BAD)?;
        if serde_json::to_string(&row).storage()?!=raw{return Err(BAD)}
        rows.push(row);
    }
    if rows.len()!=count as usize||!valid_rows(&rows)||hex(&serde_json::to_vec(&rows).storage()?)!=digest{return Err(BAD)}
    Ok(rows)
}

#[test]
fn file_backed_ordinary_positive_exact_layout_and_no_probe_of_excluded_source()->Result<()>{
    let tmp=Scratch::new()?;
    let mut rows_out=vec![];
    let mut read_traces=vec![];
    let mut outputs=vec![];
    for i in [0,1] {
        let source=tmp.path(&format!("src{i}.db"));
        source_file(&source,i==1)?;
        let before=check_file(&source)?;
        let db=encrypted_db(&source,PASS,false,true)?;
        // Authenticate ordinary source prior to installing the strictly scoped read authorizer.
        assert_eq!(db.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).storage()?,0);
        let trace=authorizer(&db);
        let rows=select_rows(&db)?;
        assert_eq!(trace.lock().map_err(|_|BAD)?.denied,0);
        read_traces.push(trace.lock().map_err(|_|BAD)?.reads.clone());
        if i==1 {
            // Actual negative: even metadata existence discovery is rejected.
            assert!(db.prepare("SELECT name FROM sqlite_schema WHERE name='excluded_fixture'").is_err());
            assert!(trace.lock().map_err(|_|BAD)?.denied>0);
        }
        clear_authorizer(&db);
        drop(db);
        unchanged(&source,&before)?;
        let output=tmp.path(&format!("ordinary{i}.db"));
        seal_probe(&output,&rows,&||Ok(()))?;
        let sealed=check_file(&output)?;
        assert_eq!(read_probe(&output,PASS)?,rows);
        assert!(read_probe(&output,WRONG).is_err());
        let native=encrypted_db(&output,PASS,false,true)?;
        cipher_integrity(&native)?;
        assert_eq!(legacy_scope::reject_legacy_header(&native),Err(BAD));
        assert!(legacy_scope::layout_header(&native).is_err());
        outputs.push(schema_objects(&native)?);
        rows_out.push(rows);
        drop(native);
        unchanged(&output,&sealed)?;
        assert!(read_probe(&source,PASS).is_err());
        unchanged(&source,&before)?;
    }
    assert_eq!(rows_out[0],rows_out[1]);
    assert_eq!(read_traces[0],read_traces[1]);
    assert!(!read_traces[0].is_empty());
    assert_eq!(outputs[0],outputs[1]);
    let old=tmp.path("old-header.db");
    old_header(&old)?;
    let before=check_file(&old)?;
    assert!(read_probe(&old,PASS).is_err());unchanged(&old,&before)?;
    Ok(())
}
#[test]
fn draft_reader_exact_shape_tamper_and_revoked_stage_are_rejected()->Result<()>{
    let tmp=Scratch::new()?;
    let rows=vec![Row{id:"A".into(),value:"61.200".into()}];
    let p=tmp.path("probe.db");seal_probe(&p,&rows,&||Ok(()))?;
    let bytes=check_file(&p)?;
    for (name,sql) in [("extra","CREATE TABLE unexpected_fixture(x)"),("digest","UPDATE member_archive_scope_ordinary_f1_fixture SET digest='wrong'"),("rows","UPDATE ordinary_probe_rows SET payload='{}'")]{
        let copy=tmp.path(name);fs::copy(&p,&copy).storage()?;
        let db=encrypted_db(&copy,PASS,false,false)?;db.execute_batch(sql).storage()?;drop(db);
        let corrupt=check_file(&copy)?;assert!(read_probe(&copy,PASS).is_err());unchanged(&copy,&corrupt)?;
        unchanged(&p,&bytes)?;
    }
    let cancelled=tmp.path("revoked-stage.db");
    let calls=std::cell::Cell::new(0);
    assert!(seal_probe(&cancelled,&rows,&||{calls.set(calls.get()+1);if calls.get()==2{Err(ec::SESSION_LOCKED)}else{Ok(())}}).is_err());
    assert_eq!(calls.get(),2);
    assert!(!cancelled.exists());
    unchanged(&p,&bytes)?;
    Ok(())
}
#[test]
fn original_rust_partition_and_receipt_sql_on_cipher_no_live_ack()->Result<()>{
    let tmp=Scratch::new()?;
    let p=tmp.path("ledger-fixture.db");
    let db=encrypted_db(&p,PASS,true,false)?;
    for (_,sql) in DDL{db.execute_batch(sql).storage()?}
    let (account,member,binding)=("a".repeat(32),"b".repeat(32),"c".repeat(32));
    let a=historical_scope(&account,&member,&binding,1)?;
    let renewed=historical_scope(&account,&member,&binding,2)?;
    let new_owner=historical_scope(&"d".repeat(32),&"e".repeat(32),&binding,1)?;
    assert_eq!(a.partition,renewed.partition);assert_ne!(a.partition,new_owner.partition);
    assert_eq!(fact_ns("fixture.ns",Some(&a)),fact_ns("fixture.ns",Some(&renewed)));
    assert_ne!(receipt_ns("fixture.ns",Some(&a)),receipt_ns("fixture.ns",Some(&renewed)));
    let zero=[0u8;32];let digest=[1u8;32];
    // Pure fixture payload: does NOT claim an authenticated R3 payload, verified
    // head chain, device grant or ACK. Tests the original SQL key/DDL only.
    db.execute("INSERT INTO r2_receipt VALUES(1,?,?,?,?,?,?)",params![receipt_ns("fixture.ns",Some(&a)),"fixture-device","batch-fixture","fixture-only",&digest[..],&zero[..]]).storage()?;
    db.execute("INSERT INTO r2_fact VALUES(1,?,?,?,?,1,0)",params![fact_ns("fixture.ns",Some(&a)),"fixture-device","fact-fixture",1]).storage()?;
    db.execute("INSERT INTO r2_head VALUES(1,1,1,12,?)",[&digest[..]]).storage()?;
    let lookup=|o:&DeviceOrigin|->Result<bool>{
        db.prepare("SELECT payload,digest,seq FROM r2_receipt WHERE ns=? AND instance=? AND bid=?").storage()?
            .exists(params![receipt_ns("fixture.ns",Some(o)),"fixture-device","batch-fixture"]).storage()
    };
    assert!(lookup(&a)?);assert!(!lookup(&renewed)?);assert!(!lookup(&new_owner)?);
    db.execute_batch("SAVEPOINT duplicate_fixture").storage()?;
    db.execute("INSERT INTO r2_receipt VALUES(2,?,?,?,?,?,?)",params![receipt_ns("fixture.ns",Some(&renewed)),"fixture-device","batch-fixture","fixture-only",&digest[..],&zero[..]]).storage()?;
    assert!(db.execute("INSERT INTO r2_fact VALUES(2,?,?,?,?,2,0)",params![fact_ns("fixture.ns",Some(&renewed)),"fixture-device","fact-fixture",1]).is_err());
    db.execute_batch("ROLLBACK TO duplicate_fixture; RELEASE duplicate_fixture").storage()?;
    cipher_integrity(&db)?;
    drop(db);
    let bytes=check_file(&p)?;
    let r=encrypted_db(&p,PASS,false,true)?;
    assert!(r.prepare("SELECT payload,digest,seq FROM r2_receipt WHERE ns=? AND instance=? AND bid=?").storage()?.exists(params![receipt_ns("fixture.ns",Some(&a)),"fixture-device","batch-fixture"]).storage()?);
    drop(r);unchanged(&p,&bytes)?;
    Ok(())
}
