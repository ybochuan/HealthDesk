//! A cabinet backup is an independently password-protected SQLCipher file, not
//! a copy of account.db. Only cabinet events may appear in its data table.
use super::*;
use crate::error_codes as ec;
use std::io::Write;
use sha2::{Digest,Sha256};

const MANIFEST: &str="CREATE TABLE cabinet_backup_manifest(
    singleton INTEGER PRIMARY KEY CHECK(singleton=1), account_id TEXT NOT NULL,
    digest BLOB NOT NULL CHECK(length(digest)=32), complete INTEGER NOT NULL CHECK(complete=1)
)";
fn fingerprint(source:&str,ledger:&[u8;32])->[u8;32]{
    let mut h=Sha256::new();h.update(b"HealthDesk household cabinet backup v1:");
    h.update(source.as_bytes());h.update(ledger);h.finalize().into()
}
pub(crate) fn folder(vault:&Vault,kind:&str)->Result<PathBuf> {
    let name=match kind {"backups"=>"household-cabinet-backups","exports"=>"household-cabinet-exports",_=>return Err(ec::INPUT_INVALID)};
    let path=vault.root.join(name);
    fs::create_dir_all(&path).storage()?;
    if !fs::symlink_metadata(&path).storage()?.is_dir(){return Err(ec::STORAGE_FAILED);}
    if kind=="exports"{staging::recover_plaintext_stages(&path)?;}
    Ok(path)
}
pub(crate) fn list(v:&Vault,g:&OperationGuard)->Result<Vec<String>> {
    g.check()?;
    let mut items=Vec::new();
    for entry in fs::read_dir(folder(v,"backups")?).storage()? {
        let e=entry.storage()?;
        if !e.file_type().storage()?.is_file(){continue;}
        let p=e.path();
        if p.extension().and_then(|x|x.to_str())!=Some("hdcab"){continue;}
        if let Some(id)=p.file_stem().and_then(|s|s.to_str()).filter(|s|is_id(s)){
            items.push((e.metadata().storage()?.modified().storage()?,id.to_owned()));
        }
    }
    items.sort_unstable_by(|a,b|b.cmp(a));
    g.check()?; Ok(items.into_iter().map(|(_,s)|s).collect())
}
fn verify_file(db:&Connection,g:&OperationGuard)->Result<(String,[u8;32])> {
    g.check()?;
    if db.query_row("PRAGMA user_version",[],|r|r.get::<_,u32>(0)).map_err(|_|ec::INPUT_INVALID)?!=1
        || db.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).storage()? != "ok"
        || db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()? {
        return Err(ec::INPUT_INVALID);
    }
    let valid:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table'
        AND name='cabinet_backup_manifest' AND tbl_name=name AND sql=?) AND
        (SELECT count(*) FROM sqlite_schema)=3 AND NOT EXISTS(SELECT 1 FROM sqlite_schema
        WHERE NOT((type='table' AND tbl_name=name AND name IN ('household_cabinet_events','cabinet_backup_manifest'))
           OR (type='index' AND name='sqlite_autoindex_household_cabinet_events_1'
                AND tbl_name='household_cabinet_events' AND sql IS NULL)))",
        [MANIFEST],|r|r.get(0)).storage()?;
    if !valid{return Err(ec::INPUT_INVALID);}
    shared_cabinet::validate_schema(db)?;
    let (acct,digest):(String,Vec<u8>)=db.query_row(
      "SELECT account_id,digest FROM cabinet_backup_manifest WHERE singleton=1 AND complete=1 AND (SELECT count(*) FROM cabinet_backup_manifest)=1",
      [],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|ec::INPUT_INVALID)?;
    if !is_id(&acct){return Err(ec::INPUT_INVALID);}
    let canonical=shared_cabinet::copy(db,None,g)?;
    if digest.as_slice()!=fingerprint(&acct,&canonical) {return Err(ec::INPUT_INVALID);}
    g.check()?;Ok((acct,canonical))
}
pub(crate) fn verify_settings_backup(path:&Path,pass:&str,g:&OperationGuard)->Result<()>{
    let meta=fs::symlink_metadata(path).storage()?;
    if !regular_path(&meta,false)||meta.len()==0||meta.len()>96*1024*1024{return Err(ec::INPUT_INVALID);}
    let db=encrypted_db(path,pass,false,true)?;let tx=db.unchecked_transaction().storage()?;
    verify_file(&tx,g)?;tx.commit().storage()?;g.check()
}
pub(crate) fn backup(db:&Connection,v:&Vault,account:&str,g:&OperationGuard,pass:&str)->Result<String> {
    if !valid_pass(pass){return Err(ec::AUTH_PASSWORD_INVALID);}
    g.check()?;
    let dir=folder(v,"backups")?;
    let writer=staging::Writer::acquire(v)?;
    let name=id()?;
    let target=dir.join(format!("{name}.hdcab"));
    let stage=writer.stage(&name,false)?;
    let source=db.unchecked_transaction().storage()?;
    let mut dest=encrypted_db(&stage.path,pass,true,false)?;
    let tx=dest.transaction().storage()?;
    shared_cabinet::init_schema(&tx)?;
    tx.execute_batch(MANIFEST).storage()?;
    tx.pragma_update(None,"user_version",1i64).storage()?;
    let digest=shared_cabinet::copy(&source,Some(&tx),g)?;
    tx.execute("INSERT INTO cabinet_backup_manifest VALUES(1,?,?,1)",params![account,fingerprint(account,&digest).as_slice()]).storage()?;
    g.check()?;tx.commit().storage()?; drop(dest);source.commit().storage()?;
    let verify=encrypted_db(&stage.path,pass,false,true)?;
    if verify_file(&verify,g)?!=(account.to_owned(),digest){return Err(ec::INPUT_INVALID);}
    drop(verify);stage.sync()?;g.check()?;stage.finish(&target)?;
    if let Err(e)=g.check(){fs::remove_file(target).storage()?;return Err(e);}
    Ok(name)
}
pub(crate) fn restore(db:&mut Connection,v:&Vault,account:&str,g:&OperationGuard,name:&str,pass:&str,
                      actor:&shared_cabinet::SharedCabinetActor)->Result<SharedCabinetBook>{
    if !is_id(name){return Err(ec::INPUT_INVALID);}
    if !valid_pass(pass){return Err(ec::AUTH_PASSWORD_INVALID);}
    g.check()?;
    let path=folder(v,"backups")?.join(format!("{name}.hdcab"));
    let meta=fs::symlink_metadata(&path).storage()?;
    if !meta.is_file() || meta.len()==0 || meta.len()>96*1024*1024{return Err(ec::INPUT_INVALID);}
    let source=encrypted_db(&path,pass,false,true)?;
    let snapshot=source.unchecked_transaction().storage()?;
    let (source_account,digest)=verify_file(&snapshot,g)?;
    let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
    if tx.query_row("SELECT EXISTS(SELECT 1 FROM household_cabinet_events)",[],|r|r.get::<_,bool>(0)).storage()?{
        return Err(ec::RESTORE_CONFLICT);
    }
    if shared_cabinet::copy(&snapshot,Some(&tx),g)?!=digest || shared_cabinet::copy(&tx,None,g)?!=digest{
        return Err(ec::INPUT_INVALID);
    }
    if tx.execute("INSERT INTO events(action,principal_id,member_id,source_account_id,source_manifest)
                 SELECT 'cabinet.restored',?,?,?,? FROM account_meta WHERE singleton=1 AND account_id=?",
                 params![actor.principal_id,actor.member_context_id,source_account,fingerprint(&source_account,&digest).as_slice(),account]).storage()?!=1{return Err(ec::SESSION_LOCKED);}
    snapshot.commit().storage()?;
    g.check()?;tx.commit().storage()?;g.check()?;
    shared_cabinet::read(db,g)
}
pub(crate) fn publish_export(v:&Vault,g:&OperationGuard,bytes:&[u8])->Result<String>{
    g.check()?;
    let dir=folder(v,"exports")?;
    let export_id=id()?;
    let name=format!("HealthDesk-Cabinet-{export_id}.json");
    let target=dir.join(&name);
    let (stage,mut out)=staging::PlaintextStage::new(&dir,&export_id)?;
    let result=(||{for chunk in bytes.chunks(64*1024){g.check()?;out.write_all(chunk).storage()?;}out.sync_all().storage()})();
    drop(out);result?;g.check()?;stage.finish(&target)?;
    if let Err(e)=g.check(){fs::remove_file(target).storage()?;return Err(e);}
    Ok(name)
}
