//! SD02-A test-only FIT vertical slice. No profile opener, migration marker or IPC.
//! Exact legacy ActivityEvent replay and real Vault permission gate still require verification.
#[path = "parsers/fit.rs"]
mod fit;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,HashMap},fs,path::Path,time::{Duration,Instant}};

const DDL:&str=include_str!("../../../../docs/sport/candidate.sql");
const MAX_BYTES:usize=4*1024*1024;
const STAGED_MAX:usize=16*1024*1024;
const TICKET_MAX:usize=20;
const TTL:Duration=Duration::from_secs(300);
const PARSER:i64=1;
const LOCATOR:&str="fit:0";

#[derive(Debug,PartialEq,Eq)]
enum Reject { Invalid,Denied,Expired,Conflict,Overlap,ReviewRequired,Storage }
type Outcome<T>=Result<T,Reject>;
trait Stored<T>{fn stored(self)->Outcome<T>;}
impl<T,E> Stored<T> for Result<T,E>{fn stored(self)->Outcome<T>{self.map_err(|_|Reject::Storage)}}
fn digest(bytes:&[u8])->[u8;32]{Sha256::digest(bytes).into()}
fn hex(bytes:&[u8])->String{bytes.iter().map(|b|format!("{b:02x}")).collect()}
fn id()->Outcome<String>{let mut out=[0u8;16];getrandom::fill(&mut out).stored()?;Ok(hex(&out))}
fn valid_id(v:&str)->bool{v.len()==32&&v.bytes().all(|b|b.is_ascii_hexdigit())}
fn source_id(partition:&[u8;32],file:&[u8;32])->String{
    let mut h=Sha256::new();h.update(b"healthdesk-sport-local-file-v1\0");h.update(partition);h.update(file);h.update(LOCATOR.as_bytes());hex(&h.finalize())
}

/// Synthetic partition and token, but the actual native session guard implementation.
/// This module remains exclusively in the test target.
#[derive(Clone,Debug,PartialEq,Eq)]
struct SessionKey{partition:[u8;32],epoch:u64,token:String}
struct Gate{
    active:Option<SessionKey>,epoch:u64,partition:[u8;32],
    barrier:super::access_context::AccessBarrier,
    lease:Option<super::access_context::SessionLease>,
    guard:Option<super::access_context::OperationGuard>,
    // Deterministic test-only fault injection: invalidate the real OS barrier
    // immediately before the Nth guard check in a controlled operation.
    revoke_on_check:std::cell::Cell<Option<usize>>,
}
impl Gate{
    fn new(member:&str)->Self{Self{active:None,epoch:0,partition:digest(format!("sd02a-test-owner:{member}").as_bytes()),barrier:Default::default(),lease:None,guard:None,revoke_on_check:std::cell::Cell::new(None)}}
    fn unlock(&mut self)->Outcome<SessionKey>{
        self.epoch=self.epoch.checked_add(1).ok_or(Reject::Denied)?;
        let key=SessionKey{partition:self.partition,epoch:self.epoch,token:id()?};
        let lease=super::access_context::live_session();
        let guard=lease.guard(self.barrier.clone(),self.barrier.generation(),Instant::now()+Duration::from_secs(900));
        self.lease=Some(lease);self.guard=Some(guard);self.active=Some(key.clone());self.revoke_on_check.set(None);Ok(key)
    }
    fn lock(&mut self){self.active=None;self.guard=None;self.lease=None;self.revoke_on_check.set(None);}
    fn check(&self,key:&SessionKey)->Outcome<()>{
        if let Some(n)=self.revoke_on_check.get(){
            if n==1{
                self.revoke_on_check.set(None);
                let barrier=self.barrier.clone();
                std::thread::spawn(move||barrier.invalidate()).join().map_err(|_|Reject::Denied)?;
            }else{self.revoke_on_check.set(Some(n-1));}
        }
        if self.active.as_ref()!=Some(key){return Err(Reject::Denied);}
        self.guard.as_ref().ok_or(Reject::Denied)?.check().map_err(|_|Reject::Denied)
    }
}
/// Isolated, exclusively created scratch SQLCipher database. No recognized profile marker.
struct CandidateDb{conn:Connection,partition:[u8;32]}
fn open_cipher(path:&Path,pass:&str)->Outcome<Connection>{
    let c=Connection::open_with_flags(path,OpenFlags::SQLITE_OPEN_READ_WRITE).stored()?;
    c.pragma_update(None,"key",format!("HealthDesk-P1:{pass}")).stored()?;
    let ver:String=c.query_row("PRAGMA cipher_version",[],|r|r.get(0)).stored()?;
    if ver.is_empty(){return Err(Reject::Storage);}
    c.execute_batch("PRAGMA temp_store=MEMORY;PRAGMA foreign_keys=ON;PRAGMA trusted_schema=OFF;PRAGMA secure_delete=ON;").stored()?;Ok(c)
}
fn layout(c:&Connection)->Outcome<()>{
    c.execute_batch("CREATE TABLE activity_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL);
        CREATE TABLE sd02a_test_owner(single INTEGER PRIMARY KEY CHECK(single=1),partition BLOB NOT NULL CHECK(length(partition)=32)) STRICT;").stored()?;
    c.execute_batch(DDL).stored()
}
fn schema(c:&Connection)->Outcome<Vec<(String,String,String,Option<String>)>>{
    let mut q=c.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name").stored()?;
    let rows=q.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).stored()?;
    rows.collect::<rusqlite::Result<Vec<_>>>().stored()
}
impl CandidateDb{
    fn create(path:&Path,pass:&str,gate:&Gate)->Outcome<Self>{
        fs::OpenOptions::new().create_new(true).write(true).open(path).stored()?;
        let result=(||{
            let mut conn=open_cipher(path,pass)?;
            let tx=conn.transaction_with_behavior(TransactionBehavior::Immediate).stored()?;
            layout(&tx)?;tx.execute("INSERT INTO sd02a_test_owner VALUES(1,?1)",[&gate.partition[..]]).stored()?;
            tx.commit().stored()?;Ok(Self{conn,partition:gate.partition})
        })();
        if result.is_err(){let _=fs::remove_file(path);}result
    }
    fn reopen(path:&Path,pass:&str,gate:&Gate)->Outcome<Self>{
        if !fs::symlink_metadata(path).stored()?.file_type().is_file()||fs::metadata(path).stored()?.len()==0{return Err(Reject::Invalid);}
        let conn=open_cipher(path,pass)?;
        let owner:Vec<u8>=conn.query_row("SELECT partition FROM sd02a_test_owner WHERE single=1",[],|r|r.get(0)).stored()?;
        if owner!=gate.partition{return Err(Reject::Denied);}
        let expected=Connection::open_in_memory().stored()?;layout(&expected)?;
        if schema(&conn)?!=schema(&expected)?||conn.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).stored()?!=0||
            conn.prepare("PRAGMA foreign_key_check").stored()?.exists([]).stored()?{return Err(Reject::Storage);}
        Ok(Self{conn,partition:gate.partition})
    }
    fn guard(&self,gate:&Gate,key:&SessionKey)->Outcome<()>{gate.check(key)?;if self.partition!=key.partition{Err(Reject::Denied)}else{Ok(())}}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum DayEvidence{Unknown,ConfirmedUtc}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection{start_minute:u64,end_minute:u64,distance_km:Option<String>,midnight_minutes:Vec<u64>}
fn project(s:&fit::Session,day:DayEvidence)->Outcome<Projection>{
    if day!=DayEvidence::ConfirmedUtc{return Err(Reject::ReviewRequired);}
    // Existing TCX minute/aggregate rounding, only explicit UTC test day.
    let start_minute=s.span.start_ms/60000;
    let elapsed=s.span.end_ms.checked_sub(s.span.start_ms).ok_or(Reject::Invalid)?;
    let end_minute=start_minute+((elapsed+30000)/60000).max(1);
    let distance_km=s.distance_cm.map(|cm|{let m=(u64::from(cm)+50)/100;format!("{}.{:03}",m/1000,m%1000)});
    let midnight_minutes=((start_minute/1440+1)..=end_minute/1440).map(|d|d*1440).collect();
    Ok(Projection{start_minute,end_minute,distance_km,midnight_minutes})
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateEvent{schema_version:u8,action:String,operation_id:String,activity_id:String,source_id:String,source_revision:u32,expected_revision:u32,projection:Projection}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt{schema_version:u8,operation_id:String,batch_id:String,activity_id:String,source_id:String,file_hash:String,fact_hash:String,ticket_hash:String,expected_revision:u32,projection:Projection}
fn request_digest(r:&Receipt)->Outcome<[u8;32]>{
    let bytes=serde_json::to_vec(&(1,PARSER,"sportImport","new","confirmed-utc",&r.operation_id,&r.ticket_hash,&r.source_id,&r.file_hash,&r.fact_hash,r.expected_revision,&r.projection)).stored()?;
    Ok(digest(&bytes))
}
fn stored_receipt(db:&Connection,op:&str)->Outcome<Option<Receipt>>{
    let row:Option<(Vec<u8>,Vec<u8>,Vec<u8>,String,i64,String,String,Vec<u8>)>=db.query_row(
        "SELECT o.receipt,b.receipt_sha256,o.canonical_request_digest,o.action,o.expected_revision,o.batch_id,o.target,b.file_manifest
         FROM sport_operation o JOIN sport_import_batch b ON b.batch_id=o.batch_id AND b.commit_operation_id=o.operation_id WHERE o.operation_id=?1",
         [op],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?))).optional().stored()?;
    let Some((bytes,hash,request,action,expected,batch,target,file))=row else{
        if db.query_row("SELECT EXISTS(SELECT 1 FROM sport_operation WHERE operation_id=?1)",[op],|r|r.get::<_,bool>(0)).stored()?{return Err(Reject::Storage);}
        return Ok(None);
    };
    let r:Receipt=serde_json::from_slice(&bytes).stored()?;
    if r.schema_version!=1||r.operation_id!=op||expected!=i64::from(r.expected_revision)||action!="sportImport"||
        r.batch_id!=batch||r.activity_id!=target||r.file_hash!=hex(&file)||digest(&bytes)!=hash.as_slice()||request_digest(&r)?!=request.as_slice(){return Err(Reject::Storage);}
    Ok(Some(r))
}

#[derive(Debug)]
struct Preview{ticket:String,file_hash:String,fact_hash:String,elapsed_ms:u64}
struct Prepared{key:SessionKey,created:Instant,bytes:Vec<u8>,file:[u8;32],fact:[u8;32]}
#[derive(Default)]
struct Stage{tickets:HashMap<String,Prepared>}
impl Stage{
    fn lock(&mut self,gate:&mut Gate){gate.lock();self.tickets.clear();}
    fn purge(&mut self,gate:&Gate,now:Instant){self.tickets.retain(|_,p|gate.check(&p.key).is_ok()&&now.checked_duration_since(p.created).is_some_and(|d|d<TTL));}
    fn preview(&mut self,gate:&Gate,key:&SessionKey,bytes:&[u8],now:Instant)->Outcome<Preview>{
        gate.check(key)?;self.purge(gate,now);
        if !(15..=MAX_BYTES).contains(&bytes.len())||self.tickets.len()>=TICKET_MAX||
            self.tickets.values().map(|p|p.bytes.len()).sum::<usize>()+bytes.len()>STAGED_MAX{return Err(Reject::Invalid);}
        let s=fit::parse(bytes).ok_or(Reject::Invalid)?;let file=digest(bytes);let fact=digest(fit::canonical(&s).as_bytes());let ticket=id()?;
        let preview=Preview{ticket:ticket.clone(),file_hash:hex(&file),fact_hash:hex(&fact),elapsed_ms:s.span.end_ms-s.span.start_ms};
        let staged=Prepared{key:key.clone(),created:now,bytes:bytes.to_vec(),file,fact};
        gate.check(key)?;self.tickets.insert(ticket,staged);Ok(preview)
    }
    fn cancel(&mut self,gate:&Gate,key:&SessionKey,ticket:&str)->Outcome<()>{
        gate.check(key)?;if self.tickets.get(ticket).is_none_or(|p|p.key!=*key){return Err(Reject::Denied);}
        self.tickets.remove(ticket);Ok(())
    }
    fn commit(&mut self,db:&mut CandidateDb,gate:&Gate,key:&SessionKey,ticket:&str,op:&str,expected:u32,day:DayEvidence,now:Instant)->Outcome<Receipt>{
        db.guard(gate,key)?;if !valid_id(ticket)||!valid_id(op){return Err(Reject::Invalid);}
        if day!=DayEvidence::ConfirmedUtc{return Err(Reject::ReviewRequired);}
        let ticket_hash=hex(&digest(ticket.as_bytes()));
        if let Some(prior)=stored_receipt(&db.conn,op)?{
            db.guard(gate,key)?;
            if prior.ticket_hash==ticket_hash&&prior.expected_revision==expected{return Ok(prior);}
            return Err(Reject::Conflict);
        }
        if expected!=0{return Err(Reject::Conflict);}
        let p=self.tickets.get(ticket).ok_or(Reject::Expired)?;
        if p.key!=*key{return Err(Reject::Denied);}
        if now.checked_duration_since(p.created).is_none_or(|d|d>=TTL){self.tickets.remove(ticket);return Err(Reject::Expired);}
        if digest(&p.bytes)!=p.file{return Err(Reject::Invalid);}
        let s=fit::parse(&p.bytes).ok_or(Reject::Invalid)?;let canonical=fit::canonical(&s);
        if digest(canonical.as_bytes())!=p.fact{return Err(Reject::Invalid);}
        let projection=project(&s,day)?;let source=source_id(&db.partition,&p.file);
        let r=Receipt{schema_version:1,operation_id:op.into(),batch_id:id()?,activity_id:id()?,source_id:source,
            file_hash:hex(&p.file),fact_hash:hex(&p.fact),ticket_hash,expected_revision:expected,projection};
        let partition=db.partition;
        let tx=db.conn.transaction_with_behavior(TransactionBehavior::Immediate).stored()?;
        if stored_receipt(&tx,op)?.is_some()||tx.query_row("SELECT EXISTS(SELECT 1 FROM sport_source WHERE source_id=?1)",[&r.source_id],|r|r.get::<_,bool>(0)).stored()?{return Err(Reject::Conflict);}
        check_overlap(&tx,&s,&r.projection)?;write_confirmed(&tx,&partition,p,&s,&canonical,&r)?;
        gate.check(key)?;tx.commit().stored()?;self.tickets.remove(ticket);db.guard(gate,key)?;Ok(r)
    }
}
fn check_overlap(c:&Connection,s:&fit::Session,projection:&Projection)->Outcome<()>{
    let mut q=c.prepare("SELECT e.payload,s.start_utc_ms,s.end_utc_ms FROM sport_activity_head h JOIN sport_session s ON s.source_id=h.primary_source_id AND s.revision=h.revision JOIN activity_events e ON e.seq=h.active_event_seq").stored()?;
    let rows=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,u64>(1)?,r.get::<_,u64>(2)?))).stored()?;
    for row in rows{let(payload,start,end)=row.stored()?;let e:CandidateEvent=serde_json::from_str(&payload).stored()?;
        if e.schema_version!=1||e.action!="sportImport"||end<=start{return Err(Reject::Storage);}
        if (s.span.start_ms<end&&start<s.span.end_ms)||(projection.start_minute<e.projection.end_minute&&e.projection.start_minute<projection.end_minute){return Err(Reject::Overlap);}
    }Ok(())
}
fn metric(m:&fit::Metric)->&'static str{match m{fit::Metric::HeartRate=>"HEART_RATE",fit::Metric::Cadence=>"CADENCE",fit::Metric::Power=>"POWER"}}
fn write_confirmed(c:&Connection,partition:&[u8;32],p:&Prepared,s:&fit::Session,canonical:&str,r:&Receipt)->Outcome<()>{
    let receipt=serde_json::to_vec(r).stored()?;let rh=digest(&receipt);let created=1i64; // synthetic test clock
    c.execute("INSERT INTO sport_import_batch VALUES(?1,?2,?3,'FIT',?4,'confirmed',?5,?6)",params![r.batch_id,created,PARSER,&p.file[..],r.operation_id,&rh[..]]).stored()?;
    c.execute("INSERT INTO sport_source VALUES(?1,1,?2,'FIT','local','file',?3,?4,?5,1,?6,?7,'ms',0,'file')",params![r.source_id,r.batch_id,&partition[..],&p.file[..],LOCATOR,PARSER,&p.fact[..]]).stored()?;
    let header=canonical.lines().take(2).map(|v|format!("{v}\n")).collect::<String>();
    let cuts=serde_json::to_vec(&r.projection.midnight_minutes).stored()?;
    c.execute("INSERT INTO sport_session VALUES(?1,1,'CYCLING','CYCLING',?2,?3,'source-utc;confirmed-utc-day',0,0,?4,?5,?6,NULL,?7)",params![r.source_id,s.span.start_ms,s.span.end_ms,cuts,s.span.end_ms-s.span.start_ms,s.span.timer_ms,header.as_bytes()]).stored()?;
    let laps=canonical.lines().filter(|v|v.starts_with("lap ")).collect::<Vec<_>>();
    if laps.len()!=s.laps.len(){return Err(Reject::Storage);}
    for(i,l)in s.laps.iter().enumerate(){c.execute("INSERT INTO sport_interval VALUES(?1,1,'lap',?2,?3,?4,?5,'SOURCE','unknown')",params![r.source_id,i,l.start_ms-s.span.start_ms,l.end_ms-s.span.start_ms,laps[i].as_bytes()]).stored()?;}
    let points=canonical.lines().filter(|v|v.starts_with("point ")).collect::<Vec<_>>();
    if points.len()!=s.samples.len(){return Err(Reject::Storage);}
    let mut group:BTreeMap<&str,Vec<(u64,&str)>>=BTreeMap::new();
    for(p,line)in s.samples.iter().zip(points){group.entry(metric(&p.metric)).or_default().push((p.at_ms-s.span.start_ms,line));}
    for(name,items)in group{for(i,chunk)in items.chunks(256).enumerate(){
        let blob=chunk.iter().map(|(_,v)|format!("{v}\n")).collect::<String>();let h=digest(blob.as_bytes());
        c.execute("INSERT INTO sport_stream_chunk VALUES(?1,1,?2,?3,?4,?5,?6,1,?7,?8)",params![r.source_id,name,i,chunk[0].0,chunk[chunk.len()-1].0,chunk.len(),blob.as_bytes(),&h[..]]).stored()?;
    }}
    let event=CandidateEvent{schema_version:1,action:"sportImport".into(),operation_id:r.operation_id.clone(),activity_id:r.activity_id.clone(),source_id:r.source_id.clone(),source_revision:1,expected_revision:r.expected_revision,projection:r.projection.clone()};
    c.execute("INSERT INTO activity_events(payload) VALUES(?1)",[serde_json::to_string(&event).stored()?]).stored()?;
    let seq=c.last_insert_rowid();
    c.execute("INSERT INTO sport_link VALUES(?1,?2,1,'sportImport',?3,'attached')",params![r.activity_id,r.source_id,seq]).stored()?;
    c.execute("INSERT INTO sport_activity_head VALUES(?1,?2,1,?3,1)",params![r.activity_id,r.source_id,seq]).stored()?;
    c.execute("INSERT INTO sport_operation VALUES(?1,'sportImport',?2,?3,?4,?5,?6,?7)",params![r.operation_id,&request_digest(r)?[..],r.expected_revision,r.batch_id,r.activity_id,receipt,created]).stored()?;Ok(())
}
impl CandidateDb{
    fn reconcile(&self,gate:&Gate,key:&SessionKey,op:&str)->Outcome<Option<Receipt>>{
        self.guard(gate,key)?;if !valid_id(op){return Err(Reject::Invalid);}
        let r=stored_receipt(&self.conn,op)?;self.guard(gate,key)?;Ok(r)
    }
    /// Read test facts from actual persisted chunks, with exact digest and source/receipt identity.
    fn detail_facts(&self,gate:&Gate,key:&SessionKey,activity:&str)->Outcome<String>{
        self.guard(gate,key)?;
        let (source,hash,header,event,rev,elapsed,partition,file,locator):(String,Vec<u8>,Vec<u8>,String,u32,u64,Vec<u8>,Vec<u8>,String)=self.conn.query_row(
            "SELECT s.source_id,s.content_sha256,d.facts,e.payload,h.revision,d.elapsed_ms,s.partition_hash,s.file_sha256,s.stable_record_locator FROM sport_activity_head h
             JOIN sport_source s ON s.source_id=h.primary_source_id AND s.revision=h.revision
             JOIN sport_session d ON d.source_id=s.source_id AND d.revision=s.revision
             JOIN activity_events e ON e.seq=h.active_event_seq
             JOIN sport_link l ON l.activity_id=h.activity_id AND l.source_id=s.source_id AND l.revision=s.revision AND l.event_seq=e.seq AND l.status='attached'
             WHERE h.activity_id=?1 AND h.head_revision=1",[activity],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?))).stored()?;
        let e:CandidateEvent=serde_json::from_str(&event).stored()?;
        let file_arr:[u8;32]=file.as_slice().try_into().stored()?;
        if e.schema_version!=1||e.action!="sportImport"||rev!=1||e.source_revision!=rev||e.activity_id!=activity||e.source_id!=source||
           e.expected_revision!=0||partition!=self.partition||locator!=LOCATOR||source_id(&self.partition,&file_arr)!=source{return Err(Reject::Storage);}
        let receipt=stored_receipt(&self.conn,&e.operation_id)?.ok_or(Reject::Storage)?;
        if receipt.activity_id!=activity||receipt.source_id!=source||receipt.fact_hash!=hex(&hash)||receipt.file_hash!=hex(&file)||receipt.projection!=e.projection{return Err(Reject::Storage);}
        let mut facts=String::from_utf8(header).stored()?;
        if facts.lines().count()!=2||!facts.ends_with('\n'){return Err(Reject::Storage);}
        {
            let mut q=self.conn.prepare("SELECT ordinal,start_elapsed_ms,end_elapsed_ms,facts FROM sport_interval WHERE source_id=?1 AND revision=1 AND kind='lap' ORDER BY ordinal").stored()?;
            let rows=q.query_map([&source],|r|Ok((r.get::<_,usize>(0)?,r.get::<_,u64>(1)?,r.get::<_,u64>(2)?,r.get::<_,Vec<u8>>(3)?))).stored()?;
            let mut previous=0;
            for(i,row)in rows.enumerate(){let(ordinal,start,end,raw)=row.stored()?;let line=String::from_utf8(raw).stored()?;let a=line.split(' ').collect::<Vec<_>>();
                if ordinal!=i||i>=256||start!=previous||end<=start||end>elapsed||a.len()!=5||a[0]!="lap"||a[1].parse::<u64>().ok()!=Some(start)||a[2].parse::<u64>().ok()!=Some(end){return Err(Reject::Storage);}
                facts.push_str(&line);facts.push('\n');previous=end;
            }if previous!=elapsed{return Err(Reject::Storage);}
        }
        {
            let mut q=self.conn.prepare("SELECT metric,chunk_no,first_elapsed_ms,last_elapsed_ms,point_count,payload,sha256 FROM sport_stream_chunk WHERE source_id=?1 AND revision=1 ORDER BY metric,chunk_no").stored()?;
            let rows=q.query_map([&source],|r|Ok((r.get::<_,String>(0)?,r.get::<_,usize>(1)?,r.get::<_,u64>(2)?,r.get::<_,u64>(3)?,r.get::<_,usize>(4)?,r.get::<_,Vec<u8>>(5)?,r.get::<_,Vec<u8>>(6)?))).stored()?;
            let mut points:Vec<(u64,u8,String)>=vec![];let mut last:BTreeMap<String,(usize,u64)>=BTreeMap::new();
            for row in rows{
                let(name,chunk,first,end,count,blob,sha)=row.stored()?;
                if digest(&blob)!=sha.as_slice()||!(1..=256).contains(&count)||blob.len()>65536||points.len()+count>4096||
                   last.get(&name).map_or(chunk!=0,|(prior,at)|chunk!=prior+1||first<=*at){return Err(Reject::Storage);}
                let rank=match name.as_str(){"HEART_RATE"=>0,"CADENCE"=>1,"POWER"=>2,_=>return Err(Reject::Storage)};
                let text=String::from_utf8(blob).stored()?;if !text.ends_with('\n')||text.lines().count()!=count{return Err(Reject::Storage);}
                let mut prev=None;
                for(i,line)in text.lines().enumerate(){
                    let a=line.split(' ').collect::<Vec<_>>();let at=a.get(1).and_then(|v|v.parse::<u64>().ok()).ok_or(Reject::Storage)?;
                    if a.len()!=9||a[0]!="point"||a[2]!=name||at>elapsed||(i==0&&at!=first)||(i+1==count&&at!=end)||prev.is_some_and(|t|t>=at){return Err(Reject::Storage);}
                    prev=Some(at);points.push((at,rank,line.into()));
                }last.insert(name,(chunk,end));
            }
            if points.is_empty(){return Err(Reject::Storage);}
            points.sort_unstable_by_key(|(at,rank,_)|(*at,*rank));
            for(_,_,line)in points{facts.push_str(&line);facts.push('\n');}
        }
        if digest(facts.as_bytes())!=hash.as_slice(){return Err(Reject::Storage);}
        self.guard(gate,key)?;Ok(facts)
    }
}

#[cfg(test)]
#[path="candidate_tests.rs"]
mod tests;
