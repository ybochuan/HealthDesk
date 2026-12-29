//! B3: selected encrypted member archives + exactly one household cabinet.
//! Outer SQLCipher uses the independent backup password. Per-export random
//! inner archive passwords exist only in this authenticated, encrypted envelope.
use super::*;
use std::{collections::BTreeSet,io::{Read,Write}};
use zeroize::Zeroizing;

const CHUNK:usize=64*1024;
const MEMBER_LIMIT:u64=256*1024*1024;
const TOTAL_LIMIT:u64=1024*1024*1024;
const FILE_LIMIT:u64=TOTAL_LIMIT+128*1024*1024;
const MEMBER_COUNT:usize=64;
const MANIFEST_LIMIT:usize=128*1024;
const MANIFEST_SQL:&str="CREATE TABLE family_manifest(slot INTEGER PRIMARY KEY CHECK(slot=1), payload TEXT NOT NULL, digest TEXT NOT NULL)";
const CHUNKS_SQL:&str="CREATE TABLE family_chunk(member TEXT NOT NULL, n INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY(member,n)) WITHOUT ROWID";
const FMT2:&str="HealthDesk-family-snapshot/2";
const FMT:&str="HealthDesk-family-snapshot/1";
const BAD:&str=ec::INPUT_INVALID;

#[derive(Serialize,Deserialize,Clone)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct FamilyMemberPreview {pub source_member_id:String,pub name:String,pub label:String,pub role:String,pub state:String}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct FamilyBackupPreview {#[serde(skip_serializing_if="Option::is_none")] scopes:Option<std::collections::BTreeMap<String,RequestedScope>>,pub digest:String,pub members:Vec<FamilyMemberPreview>,pub self_source_member_id:String,pub includes_household_cabinet:bool}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct FamilyMemberMapping {pub source_member_id:String,pub target_member_id:String}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct FamilyRestoreReceipt {pub account_id:String,pub new_username:String,pub members:Vec<FamilyMemberMapping>}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Packed {#[serde(default,skip_serializing_if="Option::is_none")] binding:Option<scope_v2::Binding>,member:FamilyMemberPreview, archive_key:String, size:u64, sha256:String}
impl Drop for Packed {fn drop(&mut self){use zeroize::Zeroize;self.archive_key.zeroize();}}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {format:String, source_account:String, self_source:String, ledger_digest:String,members:Vec<Packed>,complete:bool}
fn hex(bytes:&[u8])->String{bytes.iter().map(|b|format!("{b:02x}")).collect()}
fn hash(raw:&[u8])->String{hex(&Sha256::digest(raw))}
fn is_hex(s:&str,n:usize)->bool{s.len()==n&&s.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c))}
fn fingerprint(raw:&[u8])->String{let mut h=Sha256::new();h.update(FMT.as_bytes());h.update([0]);h.update(raw);hex(&h.finalize())}
fn folder(v:&Vault)->Result<PathBuf>{
    let dir=v.root.join("family-backups");
    fs::create_dir_all(&dir).storage()?;
    if !regular_path(&fs::symlink_metadata(&dir).storage()?,true){return Err(ec::STORAGE_FAILED);}
    Ok(dir)
}
fn valid_container_size(n:u64)->bool{n>0 && n<=FILE_LIMIT}
fn input(v:&Vault,id:&str,pass:&str)->Result<Connection>{
    if !is_hex(id,32){return Err(BAD);}
    let path=folder(v)?.join(format!("{id}.hdfamily"));
    let meta=fs::symlink_metadata(&path).storage()?;
    if !regular_path(&meta,false)||!valid_container_size(meta.len()){return Err(BAD);}
    encrypted_db(&path,pass,false,true)
}
fn list(v:&Vault,g:&OperationGuard)->Result<Vec<String>>{
    let mut items=vec![];
    for item in fs::read_dir(folder(v)?).storage()? {
        let e=item.storage()?;
        if !regular_path(&fs::symlink_metadata(e.path()).storage()?,false){continue;}
        let path=e.path();
        if path.extension().and_then(|x|x.to_str())==Some("hdfamily") {
            if let Some(id)=path.file_stem().and_then(|x|x.to_str()).filter(|id|is_hex(id,32)){
                items.push((e.metadata().storage()?.modified().storage()?,id.to_string()));
            }
        }
    }
    items.sort_unstable_by(|a,b|b.cmp(a));g.check()?;Ok(items.into_iter().map(|(_,id)|id).collect())
}
fn validate_manifest(m:&Manifest)->Result<()>{
    if !matches!(m.format.as_str(),FMT|FMT2)||m.members.iter().any(|p|p.binding.is_some()!=(m.format==FMT2))||!m.complete||!is_hex(&m.source_account,32)||!is_hex(&m.self_source,32)
        ||!is_hex(&m.ledger_digest,64)||m.members.is_empty()||m.members.len()>MEMBER_COUNT{return Err(BAD);}
    let mut prev=None;let mut total=0u64;let mut found=false;
    let mut labels:Vec<(String,String)>=vec![];
    for p in &m.members{
        let d=&p.member;
        if !is_hex(&d.source_member_id,32)||prev.is_some_and(|s|s>=d.source_member_id.as_str())
          ||!is_hex(&p.archive_key,64)||!is_hex(&p.sha256,64)||p.size==0||p.size>MEMBER_LIMIT
          ||d.name.trim()!=d.name||d.label.trim()!=d.label||names(&d.name,&d.label).is_err(){return Err(BAD);}
        prev=Some(d.source_member_id.as_str());
        let (name,label)=(d.name.to_lowercase(),d.label.to_lowercase());
        if labels.iter().any(|(n,l)|n==&name&&(l==&label||l.is_empty()||label.is_empty())){return Err(BAD);}
        labels.push((name,label));
        if d.source_member_id==m.self_source{if d.role!="selfRole"||d.state!="active"{return Err(BAD);}found=true;}
        else if !relation(&d.role)||!matches!(d.state.as_str(),"active"|"archived"){return Err(BAD);}
        total=total.checked_add(p.size).filter(|n|*n<=TOTAL_LIMIT).ok_or(BAD)?;
    }
    if !found{return Err(BAD);}Ok(())
}
fn schema(db:&Connection)->Result<()>{
    if db.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).map_err(|_|BAD)?!=1
    ||db.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).storage()? != "ok"
    ||db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()?{return Err(BAD);}
    // WITHOUT ROWID chunk primary key has no separate sqlite_schema entry.
    let count:i64=db.query_row("SELECT count(*) FROM sqlite_schema",[],|r|r.get(0)).storage()?;
    let exact:i64=db.query_row("SELECT count(*) FROM sqlite_schema WHERE
       (type='table' AND tbl_name=name AND ((name='family_manifest' AND sql=?1) OR (name='family_chunk' AND sql=?2)
          OR name='household_cabinet_events')) OR
       (type='index' AND name='sqlite_autoindex_household_cabinet_events_1' AND tbl_name='household_cabinet_events' AND sql IS NULL)",
        params![MANIFEST_SQL,CHUNKS_SQL],|r|r.get(0)).storage()?;
    if count!=4||exact!=4{return Err(BAD);}
    shared_cabinet::validate_schema(db)
}
fn stream_chunks(db:&Connection,p:&Packed,g:&OperationGuard,mut take:impl FnMut(&[u8])->Result<()>)->Result<()>{
    let expected=p.size.div_ceil(CHUNK as u64);
    let mut q=db.prepare("SELECT n,typeof(data),length(data),data FROM family_chunk WHERE member=? ORDER BY n").storage()?;
    let mut rows=q.query([&p.member.source_member_id]).storage()?;
    let mut h=Sha256::new();
    for index in 0..expected {
        g.check()?;
        let row=rows.next().storage()?.ok_or(BAD)?;
        let size=(p.size-index*CHUNK as u64).min(CHUNK as u64);
        if row.get::<_,u64>(0).storage()?!=index||row.get::<_,String>(1).storage()? != "blob"
            ||row.get::<_,u64>(2).storage()?!=size{return Err(BAD);}
        let block=row.get_ref(3).storage()?.as_blob().map_err(|_|BAD)?;
        h.update(block);take(block)?;
    }
    if rows.next().storage()?.is_some()||hex(&h.finalize())!=p.sha256{return Err(BAD);}
    g.check()
}
fn inspect(db:&Connection,g:&OperationGuard)->Result<(Manifest,String)>{
    g.check()?;schema(db)?;
    let (raw,digest):(String,String)=db.query_row("SELECT payload,digest FROM family_manifest WHERE slot=1 AND typeof(payload)='text' AND length(cast(payload AS BLOB)) BETWEEN 1 AND ? AND length(digest)=64 AND (SELECT count(*) FROM family_manifest)=1",
        [MANIFEST_LIMIT],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|BAD)?;
    let raw=Zeroizing::new(raw);
    if fingerprint(raw.as_bytes())!=digest{return Err(BAD);}
    let m:Manifest=serde_json::from_str(&raw).map_err(|_|BAD)?;
    validate_manifest(&m)?;
    let count:u64=db.query_row("SELECT count(*) FROM family_chunk",[],|r|r.get(0)).storage()?;
    if count!=m.members.iter().map(|p|p.size.div_ceil(CHUNK as u64)).sum::<u64>(){return Err(BAD);}
    for p in &m.members{stream_chunks(db,p,g,|_|Ok(()))?;}
    if hex(&shared_cabinet::copy(db,None,g)?)!=m.ledger_digest{return Err(BAD);}
    g.check()?;Ok((m,digest))
}
pub(super) fn current_format(db:&Connection)->Result<()>{
    let version=member_records::base_version(db)?;
    if !(11..=15).contains(&version){return Err(ec::RESTORE_SCHEMA_UNSUPPORTED);}Ok(())
}
fn preview(m:Manifest,digest:String)->FamilyBackupPreview{
    FamilyBackupPreview{scopes:m.members.iter().map(|p|p.binding.as_ref().map(|b|(p.member.source_member_id.clone(),b.scope()))).collect(),members:m.members.iter().map(|x|x.member.clone()).collect(),digest,
       self_source_member_id:m.self_source,includes_household_cabinet:true}
}
fn chunks_from_file(path:&Path,member:&str,db:&Connection,g:&OperationGuard,remaining:u64)->Result<(u64,String)>{
    let mut f=fs::File::open(path).storage()?;
    let size=f.metadata().storage()?.len();
    if size==0||size>MEMBER_LIMIT||size>remaining{return Err(BAD);}
    let mut h=Sha256::new();let mut buf=vec![0u8;CHUNK];
    let mut q=db.prepare("INSERT INTO family_chunk(member,n,data) VALUES(?,?,?)").storage()?;
    for i in 0..size.div_ceil(CHUNK as u64){
        g.check()?;let n=((size-i*CHUNK as u64).min(CHUNK as u64)) as usize;
        f.read_exact(&mut buf[..n]).storage()?;h.update(&buf[..n]);
        q.execute(params![member,i,&buf[..n]]).storage()?;
    }
    if f.read(&mut buf[..1]).storage()?!=0{return Err(BAD);}
    Ok((size,hex(&h.finalize())))
}
fn backup(s:&SignedIn,scopes:Option<&std::collections::BTreeMap<String,RequestedScope>>,ids:Vec<String>,omissions:&[String],pass:&str,g:&OperationGuard)->Result<String>{
    if !valid_pass(pass){return Err(ec::AUTH_PASSWORD_INVALID);}
    let n=ids.len();let selected:BTreeSet<_>=ids.into_iter().collect();
    if selected.len()!=n||n>MEMBER_COUNT||!selected.contains(&s.identity.self_member_id)
         ||selected.iter().any(|x|!is_hex(x,32)){return Err(BAD);}
    let dir=folder(&s.vault)?;let writer=staging::Writer::acquire(&s.vault)?;
    let id=crate::id()?;let stage=writer.stage(&id,false)?;let dest=dir.join(format!("{id}.hdfamily"));
    // Freeze account metadata, cabinet changes AND selected member writes over the same interval.
    // Nonblocking exclusive leases exclude open member sessions across instances.
    let source=immediate(&s.db)?;let mut leases=vec![];
    // Scope is explicit: an unavailable OTHER member can be omitted only after the
    // user confirmed that exact list. Only test filesystem metadata, never open omitted profiles.
    let mut q=source.prepare("SELECT id FROM members").storage()?;
    let roster=q.query_map([],|r|r.get::<_,String>(0)).storage()?.collect::<rusqlite::Result<Vec<_>>>().storage()?;
    drop(q);
    let mut unavailable=BTreeSet::new();
    for id in roster {if !s.vault.profile_available(&id)? {unavailable.insert(id);}}
    if !selected.is_disjoint(&unavailable) || omissions.len()!=unavailable.len()
        || omissions.iter().collect::<BTreeSet<_>>()!=unavailable.iter().collect::<BTreeSet<_>>() {
        return Err(ec::RESTORE_CONFLICT);
    }
    for member in &selected{
        if !source.query_row("SELECT EXISTS(SELECT 1 FROM members WHERE id=?)",[member],|r|r.get::<_,bool>(0)).storage()?{return Err(BAD);}
        leases.push(member_lease(&s.vault,member,true)?);
    }
    let mut out=encrypted_db(&stage.path,pass,true,false)?;
    let tx=out.transaction().storage()?;
    tx.execute_batch(MANIFEST_SQL).storage()?;tx.execute_batch(CHUNKS_SQL).storage()?;
    shared_cabinet::init_schema(&tx)?;tx.pragma_update(None,"user_version",1u32).storage()?;
    let ledger_digest=hex(&shared_cabinet::copy(&source,Some(&tx),g)?);
    let mut members=vec![];let mut remaining=TOTAL_LIMIT;
    for member in selected{
        g.check()?;
        let (d,secret):(FamilyMemberPreview,String)=source.query_row("SELECT display_name,label,relationship_code,state,secret FROM members WHERE id=?", [&member],|r|Ok((FamilyMemberPreview{
            source_member_id:member.clone(),name:r.get(0)?,label:r.get(1)?,role:r.get(2)?,state:r.get(3)?},r.get(4)?))).storage()?;
        let secret=Zeroizing::new(secret);let path=s.vault.path(&member,false)?;
        if fs::symlink_metadata(&path).storage()?.len()>MEMBER_LIMIT {return Err(BAD);}
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        {
            if let Some(db)=s.vault.sport_family_source(&path,&secret,&member,true)? {
                let part=writer.stage(&crate::id()?,false)?;
                let key=format!("{}{}",crate::id()?,crate::id()?);
                let scope=scopes.map(|m|m.get(&member).copied().ok_or(BAD)).transpose()?;
                let (proof,binding)=Vault::sport_pack(&db,&member,&part.path,&key,&s.identity.account_id,&id,true,scope,g)?;
                let (size,sha256)=chunks_from_file(&part.path,&member,&tx,g,remaining)?;
                if sha256!=hex(&proof){return Err(BAD);}
                remaining-=size;
                members.push(Packed{binding,member:d,archive_key:key,size,sha256});
                continue;
            }
        }
        let from=open(&path,&secret,false,true)?;current_format(&from)?;
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        s.vault.sport_ordinary_layout(&from,false)?;
        let part=writer.stage(&crate::id()?,false)?;
        let key=format!("{}{}",crate::id()?,crate::id()?);
        let intent=CopyIntent::Backup{scope:RequestedScope::Full,account:&s.identity.account_id,member:&member,backup:&id,family:true};
        let binding=if let Some(choices)=scopes {
            Some(scope_v2::pack(&from,&part.path,&key,&s.identity.account_id,&member,&id,*choices.get(&member).ok_or(BAD)?,&||g.check())?)
        }else{
            copy_verified_with_policy(&from,&part.path,&key,false,false,Some(intent),||g.check())?;
            None
        };
        // The common verified copy has already proved exact layout equivalence.
        let (size,sha256)=chunks_from_file(&part.path,&member,&tx,g,remaining)?;
        remaining-=size;members.push(Packed{binding,member:d,archive_key:key,size,sha256});
    }
    let m=Manifest{format:if scopes.is_some(){FMT2}else{FMT}.into(),source_account:s.identity.account_id.clone(),self_source:s.identity.self_member_id.clone(),ledger_digest,members,complete:true};
    validate_manifest(&m)?;
    let payload=Zeroizing::new(serde_json::to_string(&m).storage()?);let digest=fingerprint(payload.as_bytes());
    tx.execute("INSERT INTO family_manifest VALUES(1,?,?)",params![payload.as_str(),digest]).storage()?;
    g.check()?;tx.commit().storage()?;drop(out);source.commit().storage()?;drop(leases);
    if !valid_container_size(fs::metadata(&stage.path).storage()?.len()){return Err(BAD);}
    let verify=encrypted_db(&stage.path,pass,false,true)?;
    if inspect(&verify,g)?.1!=digest{return Err(BAD);}drop(verify);
    stage.sync()?;g.check()?;stage.finish(&dest)?;
    if let Err(e)=g.check(){fs::remove_file(dest).storage()?;return Err(e);}
    Ok(id)
}
// A parent-directory marker does not prove ownership of every child. Persist the
// exact randomly chosen output IDs before creating any DB, then refuse the entire
// cleanup if an entry is absent from that manifest. Never recursively unlink.
const OWNED:&str="HealthDesk-family-restore-parent/2:";
const OLD_OWNED:&str="HealthDesk-family-restore-parent/1:";
struct DirStage(PathBuf, Vec<String>);
// Cleanup may see any subset after interruption. Publication requires the exact,
// fully closed layout from the active restore, not merely a subset of its allowlist.
enum StageCheck<'a> { Cleanup, Ready(&'a [String]) }
impl Drop for DirStage{fn drop(&mut self){let _=check_or_clean_stage(&self.0,StageCheck::Cleanup);}}
fn staging_dir(v:&Vault)->Result<PathBuf>{
    let dir=v.root.join(".family-restore-work");
    fs::create_dir_all(&dir).storage()?;
    if !regular_path(&fs::symlink_metadata(&dir).storage()?,true){return Err(ec::STORAGE_FAILED);}Ok(dir)
}
fn check_or_clean_stage(path:&Path,check:StageCheck<'_>)->Result<()> {
    let parent=path.parent().ok_or(ec::STORAGE_FAILED)?;
    if !regular_path(&fs::symlink_metadata(parent).storage()?,true)||
        !regular_path(&fs::symlink_metadata(path).storage()?,true){return Err(ec::STORAGE_FAILED);}
    let id=path.file_name().and_then(|s|s.to_str()).filter(|s|is_hex(s,32)).ok_or(BAD)?;
    let marker=path.join("restore-owner");
    let meta=fs::symlink_metadata(&marker).storage()?;
    if !regular_path(&meta,false)||meta.len()>(128+33*MEMBER_COUNT) as u64{return Err(ec::STORAGE_FAILED);}
    let data=fs::read_to_string(&marker).storage()?;
    let mut lines=data.lines();
    let header=lines.next().ok_or(BAD)?;
    // v1 did not inventory its member files. Preserve any nonempty old stage.
    let old=header==format!("{OLD_OWNED}{id}");
    if !old && header!=format!("{OWNED}{id}"){return Err(ec::STORAGE_FAILED);}
    let ids:Vec<_>=lines.collect();
    if ids.len()>MEMBER_COUNT||(!old&&ids.is_empty())||ids.iter().any(|id|!is_hex(id,32))||
       ids.iter().collect::<BTreeSet<_>>().len()!=ids.len()||old&&!ids.is_empty(){return Err(ec::STORAGE_FAILED);}
    let cleanup=matches!(check,StageCheck::Cleanup);
    if let StageCheck::Ready(expected)=check {
        if old || ids.iter().copied().ne(expected.iter().map(String::as_str)){return Err(ec::STORAGE_FAILED);}
    }
    let mut dirs=BTreeSet::new();
    let mut files=BTreeSet::new();
    if !old{
        for d in ["account","account/profiles","account/backups"] {dirs.insert(path.join(d));}
        for base in std::iter::once(String::from("account/account.db")).chain(ids.iter().map(|id|format!("account/profiles/{id}.db"))){
            files.insert(path.join(&base));
            // A SQL journal/WAL is an owned temporary only; it is never a published file.
            if cleanup {for suffix in ["-journal","-wal","-shm"]{files.insert(path.join(format!("{base}{suffix}")));}}
        }
    }
    let mut walk=vec![path.to_path_buf()];let mut found_dirs=vec![];let mut found_files=vec![];
    while let Some(parent)=walk.pop(){
        for entry in fs::read_dir(parent).storage()?{
            let child=entry.storage()?.path();if child==marker{continue;}
            let kind=fs::symlink_metadata(&child).storage()?;
            if regular_path(&kind,true)&&dirs.contains(&child){walk.push(child.clone());found_dirs.push(child);}
            else if regular_path(&kind,false)&&files.contains(&child)&&(cleanup||kind.len()>0){found_files.push(child);}
            else{return Err(ec::STORAGE_FAILED);}
        }
    }
    if !cleanup {
        if found_dirs.into_iter().collect::<BTreeSet<_>>()!=dirs ||
           found_files.into_iter().collect::<BTreeSet<_>>()!=files {return Err(ec::STORAGE_FAILED);}
        return Ok(());
    }
    for file in found_files{fs::remove_file(file).storage()?;}
    found_dirs.sort_by_key(|d|std::cmp::Reverse(d.components().count()));
    for dir in found_dirs{fs::remove_dir(dir).storage()?;}
    fs::remove_file(marker).storage()?;fs::remove_dir(path).storage()
}
pub(super) fn recover_stages(v:&Vault)->Result<()>{
    let base=v.root.join(".family-restore-work");
    let meta=match fs::symlink_metadata(&base) {
        Ok(m)=>m,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(()),Err(_)=>return Err(ec::STORAGE_FAILED),
    };
    if !regular_path(&meta,true){return Err(ec::STORAGE_FAILED);}
    let mut stages=vec![];
    for result in fs::read_dir(base).storage()?{
        let path=result.storage()?.path();
        if !regular_path(&fs::symlink_metadata(&path).storage()?,true)||
            !path.file_name().and_then(|s|s.to_str()).is_some_and(|s|is_hex(s,32)) {
            return Err(ec::STORAGE_FAILED);
        }
        stages.push(path);
    }
    for path in stages {check_or_clean_stage(&path,StageCheck::Cleanup)?;}
    Ok(())
}
fn stage(v:&Vault,count:usize)->Result<DirStage>{
    recover_stages(v)?;
    create_stage(&staging_dir(v)?,count)
}
fn create_stage(base:&Path,count:usize)->Result<DirStage>{
    let id=crate::id()?;let p=base.join(&id);
    let ids=(0..count).map(|_|crate::id()).collect::<Result<Vec<_>>>()?;
    let content=format!("{OWNED}{id}\n{}\n",ids.join("\n"));
    fs::create_dir(&p).storage()?;
    let owned=DirStage(p,ids);
    let mut f=fs::OpenOptions::new().create_new(true).write(true).open(owned.0.join("restore-owner")).storage()?;
    f.write_all(content.as_bytes()).storage()?;f.sync_all().storage()?;sync_dir(&owned.0)?;
    Ok(owned)
}
// Registration shares the exact closed-file manifest used by family restore.
// Serialize recovery with builders. Never enter pre-manifest *.tmp directories.
pub(super) fn register(parent:&Path,target:&Path,user:&str,login:&str,pass:&str,check:impl Fn()->Result<()>)->Result<()> {
    if !regular_path(&fs::symlink_metadata(parent).storage()?,true){return Err(ec::STORAGE_FAILED);}
    let lock_path=parent.join(".registration.lock");
    let lock=fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&lock_path).storage()?;
    if !regular_path(&fs::symlink_metadata(&lock_path).storage()?,false){return Err(ec::STORAGE_FAILED);}
    lock.try_lock().storage()?;
    let base=parent.join(".registration-work");
    fs::create_dir_all(&base).storage()?;
    if !regular_path(&fs::symlink_metadata(&base).storage()?,true){return Err(ec::STORAGE_FAILED);}
    for entry in fs::read_dir(&base).storage()?{
        let path=entry.storage()?.path();
        // Unrecognized or incomplete manifests cannot authorize deletion.
        let _=check_or_clean_stage(&path,StageCheck::Cleanup);
    }
    check()?;
    let stage=create_stage(&base,1)?;
    let root=stage.0.join("account");
    let vault=Vault::new(root.clone())?;
    let db=encrypted_db(&root.join("account.db"),pass,true,false)?;
    db.execute_batch(ACCOUNT_SCHEMA).storage()?;
    shared_cabinet::init_schema(&db)?;
    check()?;
    let member=&stage.1[0];
    let principal=id()?;
    let key=format!("{}{}",id()?,id()?);
    let profile=vault.path(member,false)?;
    drop(open(&profile,&key,true,false)?);
    sync_file(&profile)?;
    check()?;
    let tx=immediate(&db)?;
    tx.execute("INSERT INTO members(id,display_name,name_key,relationship_code,label,label_key,secret,creation_origin)
        VALUES(?,?,?,'selfRole','','',?,'registration')",params![member,user,login,key]).storage()?;
    audit(&tx,"member.created",&principal,Some(member),Some(1))?;
    tx.execute("INSERT INTO account_meta(singleton,account_id,owner_principal_id,login_name,login_canonical,self_member_id)
        VALUES(1,?,?,?,?,?)",params![id()?,principal,user,login,member]).storage()?;
    check()?;
    tx.commit().storage()?;
    drop(db);
    identity(&encrypted_db(&root.join("account.db"),pass,false,true)?,login)?;
    drop(open(&profile,&key,false,true)?);
    sync_file(&root.join("account.db"))?;
    sync_dir(&root.join("profiles"))?;
    sync_dir(&root)?;
    check_or_clean_stage(&stage.0,StageCheck::Ready(&stage.1))?;
    check()?;
    publish_dir(&root,target)
}
fn sync_file(path:&Path)->Result<()>{fs::OpenOptions::new().write(true).open(path).storage()?.sync_all().storage()}
#[cfg(unix)]
fn sync_dir(path:&Path)->Result<()>{fs::File::open(path).storage()?.sync_all().storage()}
#[cfg(not(unix))]
fn sync_dir(_path:&Path)->Result<()>{Ok(())}
#[cfg(target_os="linux")]
pub(super) fn publish_dir(source:&Path,target:&Path)->Result<()>{
    use std::{ffi::CString,os::unix::ffi::OsStrExt};
    unsafe extern "C" {fn renameat2(old_dir:i32,old:*const std::ffi::c_char,new_dir:i32,new:*const std::ffi::c_char,flags:u32)->i32;}
    let old=CString::new(source.as_os_str().as_bytes()).map_err(|_|BAD)?;
    let new=CString::new(target.as_os_str().as_bytes()).map_err(|_|BAD)?;
    // AT_FDCWD=-100, RENAME_NOREPLACE=1. Never use replacement-capable rename.
    if unsafe{renameat2(-100,old.as_ptr(),-100,new.as_ptr(),1)}!=0{
        return Err(if target.try_exists().storage()?{ec::AUTH_USERNAME_TAKEN}else{ec::STORAGE_FAILED});
    }Ok(())
}
#[cfg(windows)]
pub(super) fn publish_dir(source:&Path,target:&Path)->Result<()>{staging::publish(source,target)}
#[cfg(not(any(target_os="linux",windows)))]
pub(super) fn publish_dir(_source:&Path,_target:&Path)->Result<()>{Err(ec::STORAGE_FAILED)}
fn staged_file<'a>(p:&Packed,db:&Connection,writer:&'a staging::Writer,g:&OperationGuard)->Result<staging::Stage<'a>>{
    let part=writer.stage(&crate::id()?,false)?;
    let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&part.path).storage()?;
    stream_chunks(db,p,g,|bytes|out.write_all(bytes).storage())?;
    out.sync_all().storage()?;drop(out);Ok(part)
}
fn restore(s:&SignedIn,modes:Option<&std::collections::BTreeMap<String,RestoreMode>>,name:&str,pass:&str,user:&str,user_pass:&str,expected:&str,g:&OperationGuard)->Result<FamilyRestoreReceipt>{
    let user=user.trim();let login=user.to_lowercase();
    if !valid_name(&login)||!valid_name(user){return Err(ec::MEMBER_NAME_INVALID);}
    if !valid_pass(user_pass)||user_pass==pass{return Err(ec::AUTH_PASSWORD_INVALID);}
    if !is_hex(expected,64){return Err(BAD);}
    let parent=s.vault.root.parent().ok_or(ec::STORAGE_FAILED)?;
    let target=parent.join(hash(login.as_bytes()));
    if target.try_exists().storage()?{return Err(ec::AUTH_USERNAME_TAKEN);}
    let writer=staging::Writer::acquire(&s.vault)?;
    let source=input(&s.vault,name,pass)?;
    let snapshot=source.unchecked_transaction().storage()?;
    let (m,digest)=inspect(&snapshot,g)?;
    if digest!=expected{return Err(ec::RESTORE_CONFLICT);}
    if modes.is_some_and(|map|map.len()!=m.members.len()){return Err(BAD)}
    for p in &m.members{
        let id=&p.member.source_member_id;
        match (&p.binding,modes){
            (None,None)=>{},
            (Some(b),Some(map)) if b.matches(&m.source_account,Some(id),name)&&map.get(id).is_some_and(|mode|*mode==RestoreMode::HealthOnlyRestore||b.scope()==RequestedScope::Full)=>{},
            _=>return Err(BAD),
        }
    }
    let dir=stage(&s.vault,m.members.len())?;
    let new_root=dir.0.join("account");let vault=Vault::new(new_root.clone())?;
    let acct=crate::id()?;let principal=crate::id()?;
    let mut out=encrypted_db(&new_root.join("account.db"),user_pass,true,false)?;
    #[cfg(test)]
    if INJECT_DISK_FULL.with(|v|v.get()){
        out.pragma_update(None,"max_page_count",1u32).storage()?;
        let result=out.execute_batch(ACCOUNT_SCHEMA);
        assert_eq!(result.err().and_then(|e|e.sqlite_error_code()),Some(rusqlite::ErrorCode::DiskFull));
        return Err(ec::STORAGE_FAILED);
    }
    out.execute_batch(ACCOUNT_SCHEMA).storage()?;
    let tx=out.transaction().storage()?;
    shared_cabinet::init_schema(&tx)?;
    shared_cabinet::restore_family_copy(&snapshot,&tx,g)?;
    let mut mapping=vec![];let mut self_id=None;
    #[cfg(all(test, feature = "sport-workbench-candidate"))]
    let mut sport_proofs=std::collections::BTreeMap::new();
    let mut proofs=vec![];
    for (p,new_id) in m.members.iter().zip(&dir.1) {
        g.check()?;let d=&p.member;
        let part=staged_file(p,&snapshot,&writer,g)?;
        #[allow(unused_labels)]
        let (member,secret)='copy_member: {
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        {
            if let Some(db)=s.vault.sport_archive_source(&part.path,&p.archive_key,&d.source_member_id,p.binding.as_ref(),g)? {
                let member=new_id.clone();let secret=Zeroizing::new(format!("{}{}",crate::id()?,crate::id()?));
                let dest=vault.path(&member,false)?;
                let mode=modes.map(|map|map.get(&d.source_member_id).copied().ok_or(BAD)).transpose()?.unwrap_or(RestoreMode::Full);
                let proof=Vault::sport_restore(&db,&d.source_member_id,&dest,&secret,&member,&principal,p.binding.as_ref(),mode,g)?;
                sync_file(&dest)?;
                sport_proofs.insert(member.clone(),proof);
                proofs.push(None);
                break 'copy_member (member,secret);
            }
        }
        let inner=if p.binding.is_some(){encrypted_db(&part.path,&p.archive_key,false,true)?}else{open(&part.path,&p.archive_key,false,true)?};
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        s.vault.sport_ordinary_layout(&inner,p.binding.is_some())?;
        current_format(&inner)?;
        let member=new_id.clone();let secret=Zeroizing::new(format!("{}{}",crate::id()?,crate::id()?));
        let dest=vault.path(&member,false)?;
        let intent=CopyIntent::Restore{scope:RequestedScope::Full,backup:name,family_source:Some((&m.source_account,&d.source_member_id)),target:&member,actor:&principal};
        if let Some(binding)=&p.binding{
            let mode=*modes.and_then(|map|map.get(&d.source_member_id)).ok_or(BAD)?;
            proofs.push(Some(scope_v2::restore_member(&inner,&dest,&secret,&member,&principal,binding,mode,&||g.check())?));
            sync_file(&dest)?;
        }else{
        let expected_member=copy_verified_with_policy(&inner,&dest,&secret,true,false,Some(intent),||g.check())?;
        let rebuilt=open(&dest,&secret,false,true)?;
        if alerts::load(&rebuilt,None)?.enabled{return Err(BAD);}drop(rebuilt);sync_file(&dest)?;
        proofs.push(w12_copy::proof(&dest,&secret,&member,expected_member.as_deref(),Some((&inner,name,Some((&m.source_account,&d.source_member_id)))),&||g.check())?);
        }
        (member,secret)
        };
        if member==d.source_member_id || acct==m.source_account{return Err(ec::STORAGE_FAILED);}
        let origin=if d.source_member_id==m.self_source{self_id=Some(member.clone());"registration"}else{"restore"};
        check_name(&tx,&d.name,&d.label,"")?;
        tx.execute("INSERT INTO members(id,display_name,name_key,relationship_code,label,label_key,secret,creation_origin,state)
            VALUES(?,?,?,?,?,?,?,?,?)",params![member,d.name,d.name.to_lowercase(),d.role,d.label,d.label.to_lowercase(),secret.as_str(),origin,d.state]).storage()?;
        // Immutable audit of the identity remap, not an authorization mapping.
        let provenance=serde_json::to_vec(&serde_json::json!({"sourceMemberId":d.source_member_id,"manifestDigest":digest})).storage()?;
        tx.execute("INSERT INTO events(action,principal_id,member_id,source_account_id,source_manifest)
            VALUES('member.family-restored',?,?,?,?)",params![s.identity.owner_principal_id,member,m.source_account,provenance]).storage()?;
        mapping.push(FamilyMemberMapping{source_member_id:d.source_member_id.clone(),target_member_id:member});
        checkpoint("member-staged");
    }
    tx.execute("INSERT INTO account_meta VALUES(1,?,?,?,?,?)",params![acct,principal,user,login,self_id.ok_or(BAD)?]).storage()?;
    tx.execute("INSERT INTO events(action,principal_id,source_account_id,source_manifest)
        VALUES('family.restored',?,?,?)",params![s.identity.owner_principal_id,m.source_account,digest.as_bytes()]).storage()?;
    g.check()?;tx.commit().storage()?;drop(out);snapshot.commit().storage()?;
    let validated=encrypted_db(&new_root.join("account.db"),user_pass,false,true)?;
    if identity(&validated,&login)?.account_id!=acct{return Err(BAD);}
    if validated.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).storage()? != "ok"
       || validated.prepare("PRAGMA foreign_key_check").storage()?.exists([]).storage()?
       || validated.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()?{return Err(BAD);}
    shared_cabinet::copy(&validated,None,g)?;drop(validated);
    sync_file(&new_root.join("account.db"))?;sync_dir(&new_root.join("profiles"))?;sync_dir(&new_root)?;
    checkpoint("ready");
    #[cfg(test)]
    if let Some(hook)=BEFORE_READY.with(|v|v.take()){hook(&dir.0,&dir.1)?;}
    check_or_clean_stage(&dir.0,StageCheck::Ready(&dir.1))?;
    let verified=encrypted_db(&new_root.join("account.db"),user_pass,false,true)?;
    if identity(&verified,&login)?.account_id!=acct{return Err(BAD)}
    for (member,proof) in dir.1.iter().zip(&proofs){
        let key=Zeroizing::new(verified.query_row("SELECT secret FROM members WHERE id=?",[member],|r|r.get::<_,String>(0)).storage()?);
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        if let Some(hash)=sport_proofs.remove(member) {
            if proof.is_some(){return Err(BAD);}
            Vault::sport_family_check(&vault.path(member,false)?,&key,member,hash,g)?;
            continue;
        }
        w12_copy::check_stage(&vault.path(member,false)?,&key,member,proof.as_ref(),&||g.check())?;
    }
    #[cfg(all(test, feature = "sport-workbench-candidate"))]
    if !sport_proofs.is_empty(){return Err(BAD);}
    drop(verified);
    g.check()?;publish_dir(&new_root,&target)?;
    // Commit point passed: a fully restored account is preserved even on power loss
    // or revocation immediately afterwards. Never auto-login or return a stale receipt.
    sync_dir(parent)?;checkpoint("published");g.check()?;
    Ok(FamilyRestoreReceipt{account_id:acct,new_username:user.to_string(),members:mapping})
}
#[cfg(test)]
fn checkpoint(label:&str){
    #[cfg(feature = "sport-workbench-candidate")]
    if std::thread::current().name()==Some("activity::sport_slice::account::weather::scoped_family_exit")
        && std::env::var("HEALTHDESK_SD02_SCOPED_EXIT").as_deref()==Ok(label){std::process::exit(88);}
    let worker="accounts::family_backup_tests::family_restore_worker";
    if std::env::var("HD_TEST_FAMILY_PHASE").as_deref()==Ok(label)&&std::thread::current().name()==Some(worker){std::process::exit(87);}
}
#[cfg(not(test))]
fn checkpoint(_label:&str){}
pub(crate) fn verify_settings_backup(v:&Vault,id:&str,pass:&str,g:&OperationGuard)->Result<()>{
    let db=input(v,id,pass)?;let tx=db.unchecked_transaction().storage()?;
    let (m,_)=inspect(&tx,g)?;
    let writer=staging::Writer::acquire(v)?;
    for p in &m.members{
        let part=staged_file(p,&tx,&writer,g)?;
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        if v.sport_archive_source(&part.path,&p.archive_key,&p.member.source_member_id,p.binding.as_ref(),g)?.is_some(){
            if p.binding.as_ref().is_some_and(|b|!b.matches(&m.source_account,Some(&p.member.source_member_id),id)){return Err(BAD)}
            g.check()?;
            continue;
        }
        let inner=if p.binding.is_some(){encrypted_db(&part.path,&p.archive_key,false,true)?}else{open(&part.path,&p.archive_key,false,true)?};
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        v.sport_ordinary_layout(&inner,p.binding.is_some())?;
        current_format(&inner)?;
        verify(&inner)?;
        if let Some(b)=&p.binding{
            if !b.matches(&m.source_account,Some(&p.member.source_member_id),id){return Err(BAD)}
            scope_v2::verify_scope(&inner,b,&||g.check())?;
        }else{w12_copy::verify_backup(&inner,id,Some((&m.source_account,&p.member.source_member_id)),&||g.check())?;}
    }
    tx.commit().storage()?;g.check()
}
impl Accounts{
    pub fn list_family_backups(&mut self,t:&str)->Result<Vec<String>>{
        let s=self.menu(t)?;let g=s.account_guard();list(&s.vault,&g)
    }
    pub fn family_backup_folder(&mut self,t:&str)->Result<PathBuf>{
        let s=self.menu(t)?;let g=s.account_guard();let dir=folder(&s.vault)?;g.check()?;Ok(dir)
    }
    pub(crate) fn backup_scoped_family(&mut self,t:&str,choices:Vec<(String,RequestedScope)>,pass:&str)->Result<String>{
        let s=self.menu(t)?;let g=s.account_guard();
        let ids=choices.iter().map(|(id,_)|id.clone()).collect();
        backup(s,Some(&choices.into_iter().collect()),ids,&[],pass,&g)
    }
    pub(crate) fn restore_scoped_family(&mut self,t:&str,id:&str,pass:&str,user:&str,password:&str,digest:&str,choices:Vec<(String,RestoreMode)>)->Result<FamilyRestoreReceipt>{
        let s=self.menu(t)?;let g=s.account_guard();
        let count=choices.len();
        let modes:std::collections::BTreeMap<_,_>=choices.into_iter().collect();
        if modes.len()!=count{return Err(BAD)}
        restore(s,Some(&modes),id,pass,user,password,digest,&g)
    }
    pub fn backup_family(&mut self,t:&str,member_ids:Vec<String>,pass:&str)->Result<String>{
        self.backup_family_confirmed(t,member_ids,&[],pass)
    }
    pub fn backup_family_confirmed(&mut self,t:&str,member_ids:Vec<String>,omissions:&[String],pass:&str)->Result<String>{
        let s=self.menu(t)?;let g=s.account_guard();backup(s,None,member_ids,omissions,pass,&g)
    }
    pub fn preview_family_backup(&mut self,t:&str,id:&str,pass:&str)->Result<FamilyBackupPreview>{
        let s=self.menu(t)?;let g=s.account_guard();let db=input(&s.vault,id,pass)?;
        let tx=db.unchecked_transaction().storage()?;let (m,d)=inspect(&tx,&g)?;tx.commit().storage()?;g.check()?;
        Ok(preview(m,d))
    }
    pub fn restore_family(&mut self,t:&str,id:&str,pass:&str,new_username:&str,new_pass:&str,expected_digest:&str)->Result<FamilyRestoreReceipt>{
        let s=self.menu(t)?;let g=s.account_guard();restore(s,None,id,pass,new_username,new_pass,expected_digest,&g)
    }
}

#[cfg(test)]
thread_local!{pub(super) static INJECT_DISK_FULL:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

#[cfg(test)]
thread_local!{pub(super) static BEFORE_READY:std::cell::Cell<Option<fn(&Path,&[String])->Result<()>>>=const{std::cell::Cell::new(None)};}

#[cfg(test)]
#[path = "family_budget_tests.rs"]
mod family_budget_tests;


#[cfg(all(test, feature = "sport-workbench-candidate"))]
impl Accounts {
    pub(crate) fn interrupt_sport_stage_for_test() {
        BEFORE_READY.with(|hook|hook.set(Some(|stage,ids| {
            let id=ids.first().ok_or(BAD)?;
            let file=stage.join("account/profiles").join(format!("{id}.db"));
            fs::OpenOptions::new().write(true).open(file).storage()?.set_len(128).storage()
        })));
    }
}
