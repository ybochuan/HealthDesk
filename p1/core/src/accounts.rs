use super::*;
use crate::error_codes as ec;
#[path = "accounts_network.rs"]
mod network;
pub(crate) use network::AccountNetworkAuthority;
use sha2::{Digest, Sha256};
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior};

const ACCOUNT_SCHEMA: &str = r#"
CREATE TABLE members(
    id TEXT PRIMARY KEY NOT NULL, display_name TEXT NOT NULL, name_key TEXT NOT NULL,
    relationship_code TEXT NOT NULL CHECK(relationship_code IN ('selfRole','parent','partner','child','relative','otherRole','unspecified')),
    label TEXT NOT NULL, label_key TEXT NOT NULL, secret TEXT NOT NULL,
    creation_origin TEXT NOT NULL CHECK(creation_origin IN ('registration','manual','legacy','oldBackup','restore')),
    state TEXT NOT NULL DEFAULT 'active' CHECK(state IN ('active','archived')),
    revision INTEGER NOT NULL DEFAULT 1 CHECK(revision >= 1),
    access_epoch INTEGER NOT NULL DEFAULT 1 CHECK(access_epoch >= 1),
    UNIQUE(name_key,label_key),
    CHECK((relationship_code='selfRole')=(creation_origin='registration')),
    CHECK(relationship_code!='selfRole' OR state='active')
);
CREATE UNIQUE INDEX one_self_member ON members(relationship_code) WHERE relationship_code='selfRole';
CREATE TABLE account_meta(
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    account_id TEXT NOT NULL, owner_principal_id TEXT NOT NULL,
    login_name TEXT NOT NULL, login_canonical TEXT NOT NULL,
    self_member_id TEXT NOT NULL REFERENCES members(id)
);
CREATE TABLE events(action TEXT NOT NULL,principal_id TEXT NOT NULL,member_id TEXT,
    revision INTEGER,created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,source_account_id TEXT,source_manifest BLOB);
PRAGMA user_version=2;
"#;

struct Identity {
    account_id: String,
    owner_principal_id: String,
    login_name: String,
    self_member_id: String,
}
fn identity(db: &Connection, login: &str) -> Result<Identity> {
    // First read an encrypted page: a wrong credential is not an old schema.
    let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
    if !matches!(version,2|3|4) { return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED); }
    accounts_device::schema(db,version)?;
    shared_cabinet::validate_schema(db).map_err(|_|ec::ACCOUNT_SCHEMA_UNSUPPORTED)?;
    let row = db.query_row(
        "SELECT account_id,owner_principal_id,login_name,self_member_id
         FROM account_meta a JOIN members m ON m.id=a.self_member_id
         WHERE singleton=1 AND login_canonical=? AND m.relationship_code='selfRole' AND m.state='active'",
        [login], |r| Ok(Identity { account_id:r.get(0)?, owner_principal_id:r.get(1)?,
            login_name:r.get(2)?, self_member_id:r.get(3)? }),
    ).optional().map_err(|_| ec::ACCOUNT_SCHEMA_UNSUPPORTED)?
     .ok_or(ec::AUTH_INVALID_CREDENTIALS)?;
    if !is_id(&row.account_id) || !is_id(&row.owner_principal_id) || !is_id(&row.self_member_id)
        || row.login_name.to_lowercase() != login { return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED); }
    Ok(row)
}
fn verify_account_pages(db:&Connection)->Result<()> {
    let status:String=db.query_row("PRAGMA integrity_check",[],|r|r.get(0)).storage()?;
    if status!="ok" || db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()?
        || db.prepare("PRAGMA foreign_key_check").storage()?.exists([]).storage()? {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(())
}
fn audit(db:&Connection, action:&str, principal:&str, member:Option<&str>, revision:Option<u32>) -> Result<()> {
    db.execute("INSERT INTO events(action,principal_id,member_id,revision) VALUES(?,?,?,?)",
        params![action,principal,member,revision]).storage()?;
    Ok(())
}
fn immediate(db: &Connection) -> Result<Transaction<'_>> {
    Transaction::new_unchecked(db, TransactionBehavior::Immediate).storage()
}
fn relation(v:&str) -> bool {
    matches!(v, "parent"|"partner"|"child"|"otherRole"|"relative"|"unspecified")
}
fn names(name:&str,label:&str) -> Result<()> {
    if !valid_name(name) || label.chars().count()>32 || label.chars().any(char::is_control) {
        return Err(ec::MEMBER_NAME_INVALID);
    }
    Ok(())
}
// Call inside the same write transaction as the INSERT/UPDATE. Archived rows keep their labels.
fn check_name(db:&Connection,name:&str,label:&str,exclude:&str) -> Result<()> {
    let key=label.to_lowercase();
    let exists:bool=db.query_row(
        "SELECT EXISTS(SELECT 1 FROM members WHERE id!=? AND name_key=?
            AND (label_key='' OR ?='' OR label_key=?))",
        params![exclude,name.to_lowercase(),key,key],|r|r.get(0)).storage()?;
    if exists { return Err(ec::MEMBER_EXISTS); }
    Ok(())
}


#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Member {
    pub id: String,
    name: String,
    role: String,
    label: String,
    creation_origin: String,
    profile_available: bool,
    state: String,
    revision: u32,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Family {
    pub token: String,
    pub account_id: String,
    pub self_member_id: String,
    username: String,
    pub members: Vec<Member>,
    backups: Vec<String>,
    restore_cleanup_pending: bool,
}
/// Captured by native code for a single member operation; never IPC input.
pub struct MemberAuthority {
    account:String,actor:String,member:String,epoch:u32,token:String,guard:OperationGuard,
}
impl MemberAuthority {
    pub(crate) fn weather_actor(&self)->&str{&self.actor}
    pub fn check(&self)->Result<()> {self.guard.check()}
}
struct SignedIn {
    device: accounts_device::DeviceRuntime,
    r3_inbox:crate::r3_delivery::R3Inbox,
    ingest: Option<accounts_ingest::IngestPending>,
    lease:SessionLease,
    generation:u64,
    identity: Identity,
    db: Connection,
    vault: Vault,
    menu: Option<String>,
    last: Instant,
    member: Option<ActiveMember>,
}
impl SignedIn {
    fn account_guard(&self)->OperationGuard {
        self.lease.guard(self.vault.barrier.clone(),self.generation,self.last+IDLE_LIMIT)
    }
}
struct ActiveMember {
    id: String,
    epoch: u32,
    _lease: fs::File,
}
// Serialise an archive transition with active sessions, even across two app processes.
// Never use the SQLCipher file itself as an OS lock or hold an account-wide writer.
fn member_lease(vault:&Vault,id:&str,exclusive:bool) -> Result<fs::File> {
    if !is_id(id) { return Err(ec::INPUT_INVALID); }
    let dir=vault.root.join(".member-sessions");
    fs::create_dir_all(&dir).storage()?;
    if !fs::symlink_metadata(&dir).storage()?.is_dir() { return Err(ec::STORAGE_FAILED); }
    let file=fs::OpenOptions::new().create(true).truncate(false).read(true).write(true)
        .open(dir.join(format!("{id}.lock"))).storage()?;
    let locked=if exclusive{file.try_lock()}else{file.try_lock_shared()};
    locked.map_err(|e|match e {
        std::fs::TryLockError::WouldBlock=>ec::MEMBER_IN_USE,
        std::fs::TryLockError::Error(_)=>ec::STORAGE_FAILED,
    })?;
    Ok(file)
}
struct LockedAccount {
    account_id: String,
    username: String,
    root: PathBuf,
    // Keep only an opaque identity/OS lease, no key or connection. Another
    // process cannot archive/relabel a profile whose tray may still notify.
    member: ActiveMember,
}
pub struct Accounts {
    idle_notice: bool,
    root: PathBuf,
    barrier: AccessBarrier,
    signed: Option<SignedIn>,
    locked: Option<LockedAccount>,
}
pub(crate) fn accounts_root(root:&Path)->PathBuf{root.join("accounts")}
fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.chars().count()) && !name.chars().any(char::is_control)
}
use crate::p4_weather_history::scope_v2::{self,RestoreMode};
fn create_member(
    db: &Connection,
    vault: &Vault,
    name: &str,
    role: &str,
    label: &str,
    origin: &str,
    principal: &str,
    source: Option<(&Connection,&str)>,
    scoped:Option<(&scope_v2::Binding,RestoreMode)>,
    gate: impl Fn()->Result<()>,
) -> Result<String> {
    let member = id()?;
    let key = format!("{}{}", id()?, id()?);
    let path = vault.path(&member, false)?;
    let writer = staging::Writer::acquire(vault)?;
    let tx=immediate(db)?;
    check_name(&tx,name,label,"")?;
    let mut stage = writer.stage(&member, true)?;
    if path.try_exists().storage()? {
        return Err(ec::PROFILE_EXISTS);
    }
    let proof=if let Some((binding,mode))=scoped{
        let (src,_)=source.ok_or(ec::INPUT_INVALID)?;
        Some(scope_v2::restore_member(src,&stage.path,&key,&member,principal,binding,mode,&gate)?)
    }else{
    let expected=if let Some((src,backup)) = source {
        let intent=CopyIntent::Restore{scope:RequestedScope::Full,backup,family_source:None,target:&member,actor:principal};
        copy_verified_with_policy(src,&stage.path,&key,true,false,Some(intent),&gate)?
    } else {
        open(&stage.path, &key, true, false)?;None
    };
    stage.sync()?;
    if source.is_some(){w12_copy::proof(&stage.path,&key,&member,expected.as_deref(),source.map(|(db,id)|(db,id,None)),&gate)?}else{None}
    };
    stage.sync()?;
    if let Some(p)=&proof{
        tx.execute("INSERT INTO events(action,principal_id,member_id,source_manifest) VALUES('member.w12-stage',?,?,?)",
            params![principal,member,serde_json::to_vec(p).storage()?]).storage()?;
    }
    #[cfg(test)]
    if source.is_some() { crate::tests::interrupt_copy("verified"); }
    tx.execute(
        "INSERT INTO members(id,display_name,name_key,relationship_code,label,label_key,secret,creation_origin)
         VALUES(?,?,?,?,?,?,?,?)",
        params![member,name,name.to_lowercase(),role,label,label.to_lowercase(),key,origin],
    ).storage()?;
    audit(&tx,"member.created",principal,Some(&member),Some(1))?;
    gate()?;
    tx.commit().storage()?;
    stage.registered();
    // A committed member must not be erased on revocation; staging recovery
    // can complete its publication. Do not deliver its identity to a stale caller.
    gate()?;
    #[cfg(test)]
    if source.is_some() { crate::tests::interrupt_copy("registered"); }
    if source.is_some(){w12_copy::check_stage(&stage.path,&key,&member,proof.as_ref(),&gate)?;}
    stage.finish(&path)?;
    gate()?;
    Ok(member)
}
impl Accounts {
    pub fn new(root: PathBuf) -> Result<Self> {
        Self::new_with_barrier(root,AccessBarrier::new())
    }
    pub fn new_with_barrier(root:PathBuf,barrier:AccessBarrier) -> Result<Self> {
        fs::create_dir_all(accounts_root(&root)).storage()?;
        Ok(Self {
            idle_notice:false,
            root,barrier,
            signed: None,
            locked: None,
        })
    }
    pub fn is_signed_out(&self) -> bool {
        self.signed.is_none() && self.locked.is_none()
    }
    pub fn logout(&mut self) {
        self.idle_notice=false;
        self.signed = None;
        self.locked = None;
    }
    /// Keep the profile identity, not either unlocked database or its token.
    pub fn lock_current(&mut self) {
        if let Some(s) = self.signed.take() {
            self.locked = s.member.map(|member| LockedAccount {
                username: s.identity.login_name,
                account_id:s.identity.account_id,
                root: s.vault.root.clone(),
                member,
            });
        }
    }
    pub fn is_locked_profile(&self) -> bool {
        self.locked.is_some()
    }
    pub fn resume_locked(&mut self, pass: &str) -> Result<Session> {
        let generation=self.barrier.generation();
        let locked = self.locked.as_ref().ok_or(ec::SESSION_LOCKED)?;
        let db = encrypted_db(&locked.root.join("account.db"), pass, false, false)
            .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
        let info = identity(&db,&locked.username.to_lowercase())?;
        if info.account_id!=locked.account_id { return Err(ec::SESSION_LOCKED); }
        let vault=Vault::with_barrier(locked.root.clone(),self.barrier.clone())?;
        let (metadata,key,epoch)=active_member(&db,&locked.member.id)?;
        if epoch!=locked.member.epoch { return Err(ec::SESSION_LOCKED); }
        if !vault.profile_available(&locked.member.id)? {return Err(ec::STORAGE_FAILED);}
        let mut vault=vault;
        let mut data=vault.unlock(Some(locked.member.id.clone()),&key)?;
        data.member=Some(metadata);
        // Only now transfer the existing lease. Wrong credentials/failed opens
        // leave the locked state and its original OS lock intact.
        if self.barrier.generation()!=generation {return Err(ec::SESSION_LOCKED);}
        let last=vault.checked(&data.token)?.last;
        let member=self.locked.take().ok_or(ec::SESSION_LOCKED)?.member;
        self.idle_notice=false;
        self.signed=Some(SignedIn{
            device:Default::default(),r3_inbox:Default::default(),ingest:None,
            identity:info,lease:live_session(),generation,db,vault,menu:None,last,
            member:Some(member),
        });
        Ok(data)
    }
    /// A menu times out to sign-in. Either clock (or an OS invalidation) locks
    /// an open member, dropping both connections and all permits together.
    fn expire_now(&mut self)->bool {
        let now=Instant::now();
        let expire=self.signed.as_ref().is_some_and(|s| {
            now.saturating_duration_since(s.last)>=IDLE_LIMIT
            || s.generation!=s.vault.barrier.generation()
            || (s.member.is_some() && s.vault.invalid_at(now))
        });
        if expire { self.lock_current(); }
        else if let Some(opened)=self.signed.as_mut().and_then(|s| s.vault.active.as_mut()) {
            // The watchdog cleans private keys/tickets even while otherwise idle.
            opened.prune_private();
        }
        if let Some(s)=self.signed.as_mut(){if s.device.purge(){s.r3_inbox.stop();}else{s.r3_inbox.sweep();}if s.ingest.as_ref().is_some_and(|p|p.expired(now)){s.ingest=None;}}
        expire
    }
    pub fn expire_if_idle(&mut self)->bool {
        // Whichever path first locked the archive, notify the shell exactly once.
        let now=self.expire_now();
        std::mem::take(&mut self.idle_notice) || now
    }
    fn signed(&mut self) -> Result<&mut SignedIn> {
        if self.expire_now(){self.idle_notice=true;}
        self.signed.as_mut().ok_or(ec::SESSION_LOCKED)
    }
    pub fn current(&mut self) -> Result<&mut Vault> {
        let s=self.signed()?;
        // All guarded work from the account uses the earliest of the two idle
        // deadlines; a stale (or independent test) clock can only shorten it.
        if let Some(active)=&mut s.vault.active {active.last=active.last.min(s.last);}
        Ok(&mut s.vault)
    }
    pub fn validate_member(&mut self,token:&str)->Result<()> {
        let s=self.signed()?;
        let m=s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        let active=s.vault.checked(token)?;
        if m.id!=active.profile {return Err(ec::SESSION_LOCKED);}
        Ok(())
    }
    pub fn capture_member(&mut self,token:&str)->Result<MemberAuthority>{
        self.validate_member(token)?;
        let guard=self.current()?.operation_guard(token)?;
        let s=self.signed()?;
        let m=s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        Ok(MemberAuthority{account:s.identity.account_id.clone(),actor:s.identity.owner_principal_id.clone(),
            member:m.id.clone(),epoch:m.epoch,token:token.to_owned(),guard})
    }
    pub fn revalidate_member(&mut self,authority:&MemberAuthority)->Result<()> {
        // Check the current native account first so an elapsed deadline also locks it.
        self.validate_member(&authority.token)?;
        authority.check()?;
        let s=self.signed()?;
        let m=s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        if authority.account!=s.identity.account_id || authority.actor!=s.identity.owner_principal_id
            || authority.member!=m.id || authority.epoch!=m.epoch {return Err(ec::SESSION_LOCKED);}
        Ok(())
    }
    /// Native household authority. Account menu and open member sessions are mutually
    /// exclusive; no caller-supplied actor/member/account ids are accepted.
    fn household(&mut self,token:&str)->Result<(&mut SignedIn,OperationGuard,shared_cabinet::SharedCabinetActor)> {
        let s=self.signed()?;
        let (guard,ctx,name)=if s.menu.as_deref()==Some(token) && s.member.is_none() {
            (s.account_guard(),None,None)
        } else {
            let member=s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
            let barrier=s.vault.barrier.clone();
            let active=s.vault.checked(token)?;
            if member.id!=active.profile {return Err(ec::SESSION_LOCKED);}
            let guard=active.lease.guard(barrier,active.generation,active.last.min(s.last)+IDLE_LIMIT);
            let (name,label):(String,String)=s.db.query_row(
                "SELECT display_name,label FROM members WHERE id=? AND access_epoch=? AND state='active'",
                params![member.id,member.epoch],|r| Ok((r.get(0)?,r.get(1)?))).optional().storage()?.ok_or(ec::SESSION_LOCKED)?;
            let display=if label.is_empty(){name}else{format!("{name} ({label})")};
            (guard,Some(member.id.clone()),Some(display))
        };
        guard.check()?;
        let actor=shared_cabinet::SharedCabinetActor{principal_id:s.identity.owner_principal_id.clone(),
            member_context_id:ctx,member_context_name:name};
        Ok((s,guard,actor))
    }
    // Read the current account's selected ordinary
    // member display name and revision; no renderer identity or secret needed.
    pub(super) fn ordinary_export_member_name(&mut self,token:&str)->Result<crate::ordinary_export::MemberName>{
        self.validate_member(token)?;
        let s=self.signed()?;
        let member=s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        let (display,revision)=s.db.query_row(
            "SELECT display_name,revision FROM members WHERE id=? AND state='active'",[&member.id],
            |r|Ok((r.get::<_,String>(0)?,r.get::<_,u32>(1)?))
        ).optional().storage()?.ok_or(ec::SESSION_LOCKED)?;
        Ok(crate::ordinary_export::MemberName{display,revision})
    }
    pub fn read_household_cabinet(&mut self,token:&str)->Result<SharedCabinetBook> {
        let (s,g,_)=self.household(token)?;
        shared_cabinet::read(&s.db,&g)
    }
    pub fn save_household_cabinet(&mut self,token:&str,change:SharedCabinetChange,data:Option<String>)->Result<SharedCabinetBook> {
        let (s,g,actor)=self.household(token)?;
        shared_cabinet::save(&mut s.db,&g,actor,change,data)
    }
    pub fn household_cabinet_original(&mut self,token:&str,owner:&str,file:&str)->Result<Vec<u8>> {
        let (s,g,_)=self.household(token)?;
        shared_cabinet::original(&s.db,&g,owner,file)
    }
    pub fn export_household_cabinet(&mut self,token:&str,scope:SharedCabinetSelection)->Result<String> {
        let (s,g,_)=self.household(token)?;
        let tx=s.db.unchecked_transaction().storage()?;
        let bytes=shared_cabinet::export(&tx,&g,scope)?;
        tx.commit().storage()?;
        shared_cabinet_io::publish_export(&s.vault,&g,&bytes)
    }
    pub fn list_household_cabinet_backups(&mut self,token:&str)->Result<Vec<String>> {
        let (s,g,_)=self.household(token)?;
        shared_cabinet_io::list(&s.vault,&g)
    }
    pub fn household_cabinet_folder(&mut self,token:&str,kind:&str)->Result<PathBuf> {
        let (s,g,_)=self.household(token)?;
        let dir=shared_cabinet_io::folder(&s.vault,kind)?;
        g.check()?; Ok(dir)
    }
    pub fn backup_household_cabinet(&mut self,token:&str,pass:&str)->Result<String> {
        let (s,g,_)=self.household(token)?;
        shared_cabinet_io::backup(&s.db,&s.vault,&s.identity.account_id,&g,pass)
    }
    pub fn restore_household_cabinet(&mut self,token:&str,id:&str,pass:&str)->Result<SharedCabinetBook> {
        let (s,g,actor)=self.household(token)?;
        shared_cabinet_io::restore(&mut s.db,&s.vault,&s.identity.account_id,&g,id,pass,&actor)
    }
    #[cfg(test)]
    pub(crate) fn refuse_w12_receipt_for_test(&mut self,deny:bool)->Result<()>{
        self.signed()?.db.execute_batch(if deny{
          "CREATE TEMP TRIGGER refuse_weather BEFORE INSERT ON events WHEN NEW.action='member.w12-backup' BEGIN SELECT RAISE(ABORT,'test');END;"
        }else{"DROP TRIGGER temp.refuse_weather"}).storage()
    }
    #[cfg(test)]
    pub(crate) fn refuse_backup_audit_for_test(&mut self,deny:bool)->Result<()>{
        self.signed()?.db.execute_batch(if deny{
            "CREATE TEMP TRIGGER refuse_backup_audit BEFORE INSERT ON events WHEN NEW.action='member.backup' BEGIN SELECT RAISE(ABORT,'test');END;"
        }else{"DROP TRIGGER temp.refuse_backup_audit"}).storage()
    }
    /// W12 backups must have a durable binding to the exact staged bytes before
    /// the filename is published. A crash before publication can leave an unused
    /// binding, but never a visible unbound backup. The ordinary success audit
    /// is independent and only records a published backup.
    pub fn backup_member_with_receipt(&mut self,token:&str,pass:&str)->Result<String>{
        let auth=self.capture_member(token)?;
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        if self.current()?.sport_member_candidate(token)? {return self.sport_backup(token,RequestedScope::Full,pass);}
        let has_weather=p4_weather_history::layout(self.current()?.db(token)?)?;
        let name={
            let s=self.signed()?;
            let account_db=&s.db;
            s.vault.backup_scoped(token,pass,Some((&auth.account,&auth.member)),|name,path|{
                auth.check()?;
                let staged=open(path,pass,false,true)?;
                let staged_weather=p4_weather_history::layout(&staged)?;
                drop(staged);
                if staged_weather!=has_weather{return Err(ec::RESTORE_SCHEMA_UNSUPPORTED);}
                if staged_weather{
                    let tx=immediate(account_db)?;
                    w12_copy::record_backup(&tx,&auth.actor,&auth.account,&auth.member,name,path,pass,&||auth.check())?;
                    auth.check()?;tx.commit().storage()?;
                }
                auth.check()
            })?
        };
        self.revalidate_member(&auth)?;
        let s=self.signed()?;
        let receipt=(||->Result<()>{
            let tx=immediate(&s.db)?;
            audit(&tx,"member.backup",&auth.actor,Some(&auth.member),None)?;
            auth.check()?;tx.commit().storage()
        })();
        if let Err(code)=receipt{
            // The published backup already has its required W12 binding.
            // An optional success audit failure must not cause a duplicate backup.
            crate::error::log_error(&crate::error::AppError::new(code));
        }
        auth.check()?;Ok(name)
    }
    pub fn settings_last_backup(&mut self,token:&str)->Result<Option<u64>>{
        let auth=self.capture_member(token)?;
        let s=self.signed()?;
        let seconds:Option<i64>=s.db.query_row(
            "SELECT CAST(strftime('%s',created) AS INTEGER) FROM events WHERE action='member.backup' AND member_id=? ORDER BY rowid DESC LIMIT 1",
            [&auth.member],|r|r.get::<_,Option<i64>>(0)).optional().storage()?.flatten();
        let time=seconds.and_then(|s|u64::try_from(s).ok()).and_then(|s|s.checked_mul(1000));
        self.revalidate_member(&auth)?;Ok(time)
    }
    pub fn settings_storage(&mut self, token:&str)->Result<StorageUsage>{
        let s=self.menu(token)?;let g=s.account_guard();settings_support::storage(&s.vault.root,&g)
    }
    pub fn settings_backup_ids(&mut self,token:&str,kind:BackupKind)->Result<Vec<String>>{
        let s=self.menu(token)?;let g=s.account_guard();settings_support::backup_ids(&s.vault.root,kind,&g)
    }
    pub fn settings_verify_backup(&mut self,token:&str,kind:BackupKind,id:&str,pass:&str)->Result<()>{
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        if matches!(kind,BackupKind::Member) && self.sport_bound(token,id)? {return self.verify_sport(token,id,pass);}
        let s=self.menu(token)?;let g=s.account_guard();
        let path=settings_support::backup_path(&s.vault.root,kind,id,&g)?;
        match kind{
            BackupKind::Member=>{let db=open(&path,pass,false,true)?;w12_copy::check_known(&s.db,&db,&path,id,&||g.check())?;settings_support::check_db(&db,&g)?;},
            BackupKind::Family=>family_backup::verify_settings_backup(&s.vault,id,pass,&g)?,
            BackupKind::Cabinet=>shared_cabinet_io::verify_settings_backup(&path,pass,&g)?,
        }
        g.check()
    }
    pub fn settings_database_check(&mut self,token:&str)->Result<()>{
        let authority=self.capture_member(token)?;
        let v=self.current()?;let g=v.operation_guard(token)?;
        settings_support::check_db(v.db(token)?,&g)?;
        self.revalidate_member(&authority)
    }
    fn menu(&mut self, token: &str) -> Result<&mut SignedIn> {
        let s = self.signed()?;
        if s.menu.as_deref() != Some(token) {
            return Err(ec::SESSION_LOCKED);
        }
        Ok(s)
    }
    pub fn touch(&mut self, token: &str) -> Result<()> {
        self.touch_at(token,Instant::now())
    }
    /// Validate expiration *now*, then count only the original input instant.
    /// A busy database or a coalesced wheel event cannot grant extra idle time.
    pub fn touch_at(&mut self, token: &str, observed:Instant) -> Result<()> {
        let observed=observed.min(Instant::now());
        let s = self.signed()?;
        if s.menu.as_deref()==Some(token) {
            s.last=s.last.max(observed);
        } else {
            let m=s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
            let active=s.vault.checked(token)?;
            if active.profile!=m.id {return Err(ec::SESSION_LOCKED);}
            active.last=active.last.max(observed);
            s.last=s.last.max(observed);
        }
        Ok(())
    }
    pub fn folder(&mut self, token: &str) -> Result<PathBuf> {
        let s=self.signed()?;
        if s.menu.as_deref()!=Some(token) {s.vault.validate_session(token)?;}
        s.vault.backups()
    }
    pub fn change_account_password(&mut self, token:&str, current:&str, next:&str)->Result<()> {
        let s=self.menu(token)?;
        let guard=s.account_guard();
        if !valid_pass(next) || current==next {return Err(ec::AUTH_PASSWORD_INVALID);}
        let path=s.vault.root.join("account.db");
        let login=s.identity.login_name.to_lowercase();
        let account=s.identity.account_id.clone();
        let db=encrypted_db(&path,current,false,false).map_err(|_|ec::AUTH_INVALID_CREDENTIALS)?;
        if identity(&db,&login)?.account_id!=account {return Err(ec::AUTH_INVALID_CREDENTIALS);}
        guard.check()?;
        // Keep the exclusive lock across the SQLCipher-managed rekey transaction.
        db.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE; COMMIT;").storage()?;
        let journal:String=db.pragma_query_value(None,"journal_mode",|r|r.get(0)).storage()?;
        if journal!="delete" {return Err(ec::STORAGE_FAILED);}
        verify_account_pages(&db)?;
        guard.check()?;
        let result=(|| {
            db.pragma_update(None,"rekey",format!("HealthDesk-P1:{next}")).storage()?;
            drop(db);
            let verified=encrypted_db(&path,next,false,true)?;
            if identity(&verified,&login)?.account_id!=account {return Err(ec::STORAGE_FAILED);}
            verify_account_pages(&verified)?;
            guard.check()
        })();
        // Never reuse a connection with cached pages after a rekey attempt.
        self.logout();
        result.map_err(|_|ec::SESSION_LOCKED)
    }
    pub fn authenticate(&mut self, username: &str, pass: &str, register: bool) -> Result<Family> {
        self.logout();
        let generation=self.barrier.generation();
        let name = username.trim().to_lowercase();
        if !valid_name(&name) {
            return Err(ec::MEMBER_NAME_INVALID);
        }
        if !valid_pass(pass) {
            return Err(ec::AUTH_PASSWORD_INVALID);
        }
        let key: String = Sha256::digest(name.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let parent = self.root.join("accounts");
        let root = parent.join(key);
        if register {
            if root.exists() {
                return Err(ec::AUTH_USERNAME_TAKEN);
            }
            let check=|| if self.barrier.generation()==generation {Ok(())} else {Err(ec::SESSION_LOCKED)};
            family_backup::register(&parent,&root,username.trim(),&name,pass,check)?;
        }
        let db =
            encrypted_db(&root.join("account.db"), pass, false, false)
                .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
        let info=identity(&db,&name)?;
        audit(&db,if register {"register"} else {"login"},&info.owner_principal_id,None,None)?;
        let vault = Vault::with_barrier(root,self.barrier.clone())?;
        if self.barrier.generation()!=generation {return Err(ec::SESSION_LOCKED);}
        self.signed = Some(SignedIn {
            device:Default::default(),r3_inbox:Default::default(),ingest:None,
            identity: info,
            lease:live_session(),
            generation,
            db,
            vault,
            menu: None,
            last: Instant::now(),
            member: None,
        });
        self.family()
    }
    fn family(&mut self) -> Result<Family> {
        let mut restore_cleanup_pending = true;
        let s = self.signed()?;
        // An interrupted publication must not prevent access to unrelated members.
        if let Ok(writer) = staging::Writer::acquire(&s.vault) {
            let recovery=s.account_guard();writer.recover(&s.vault, Some(&s.db),||recovery.check())?;
            restore_cleanup_pending=family_backup::recover_stages(&s.vault).is_err();
        }
        let gate=s.account_guard();
        let token = id()?;
        let mut q =
            s.db.prepare("SELECT id,display_name,relationship_code,label,creation_origin,state,revision FROM members ORDER BY rowid")
                .storage()?;
        let mut members = q
            .query_map([], member_row)
            .storage()?
            .collect::<rusqlite::Result<Vec<_>>>()
            .storage()?;
        let backups = s.vault.backup_ids()?;
        for m in &mut members {m.profile_available=s.vault.profile_available(&m.id)?;}
        gate.check()?;
        s.ingest=None;s.device.clear_pair();s.r3_inbox.clear();
        s.lease=live_session(); // retire capabilities bound to the previous menu ticket
        s.menu = Some(token.clone());
        Ok(Family {
            token,
            username:s.identity.login_name.clone(),
            account_id:s.identity.account_id.clone(),
            self_member_id:s.identity.self_member_id.clone(),
            members,
            backups,
            restore_cleanup_pending,
        })
    }
    pub fn refresh(&mut self, token: &str) -> Result<Family> {
        self.menu(token)?;
        self.family()
    }
    pub fn enter(&mut self, token: &str, member: &str) -> Result<Session> {
        self.enter_on_transition(token,member,||{})
    }
    /// Run member-scoped teardown only after the current menu ticket, target
    /// and new archive are valid. Stale IPC must not disturb a later member.
    pub fn enter_on_transition(&mut self, token: &str, member: &str, transitioned: impl FnOnce()) -> Result<Session> {
        let s = self.menu(token)?;
        let gate=s.account_guard();
        // Validate membership before creating any on-disk lease for this ID.
        let active:bool=s.db.query_row("SELECT EXISTS(SELECT 1 FROM members WHERE id=? AND state='active')",
            [member],|r|r.get(0)).storage()?;
        if !active {return Err(ec::SESSION_LOCKED);}
        if !s.vault.profile_available(member)? {return Err(ec::STORAGE_FAILED);}
        let lease=member_lease(&s.vault,member,false)?;
        let (metadata,key,epoch)=active_member(&s.db,member)?;
        let mut data=s.vault.unlock(Some(member.into()),&key)?;
        data.member=Some(metadata);
        if let Err(e)=gate.check(){s.vault.lock();return Err(e);}
        s.last=s.vault.checked(&data.token)?.last;
        transitioned();
        s.ingest=None;s.device.clear_pair();s.r3_inbox.clear();
        s.lease=live_session(); // old household menu capabilities are no longer usable
        s.menu=None;
        s.member=Some(ActiveMember{id:member.into(),epoch,_lease:lease});
        Ok(data)
    }
    pub fn leave(&mut self, token: &str) -> Result<Family> {
        self.leave_on_transition(token,||{})
    }
    pub fn leave_on_transition(&mut self, token: &str, transitioned: impl FnOnce()) -> Result<Family> {
        let s = self.signed()?;
        s.vault.validate_session(token)?;
        transitioned(); // Family catalogue I/O may fail after exit.
        s.vault.lock();
        s.member = None;
        self.family()
    }
    pub fn add_member(
        &mut self,
        token: &str,
        name: &str,
        role: &str,
        source: &str,
        pass: &str,
    ) -> Result<Family> {
        self.add_member_labeled(token,name,role,source,pass,"")
    }
    pub fn add_member_labeled(&mut self,token:&str,name:&str,role:&str,source:&str,pass:&str,label:&str) -> Result<Family> {
        self.menu(token)?;
        let (name,label)=(name.trim(),label.trim());
        names(name,label)?;
        let (original,relation,origin)=match role {
            "restore" => (Some(self.current()?.path(source,true)?),"unspecified","restore"),
            r if relation(r) && source.is_empty() => (None,r,"manual"),
            _=>return Err(ec::MEMBER_ROLE_INVALID),
        };
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        if original.is_some() && self.sport_bound(token,source)? {return self.restore_sport(token,name,label,source,pass,RestoreMode::Full);}
        let src=original.map(|p|open(&p,pass,false,true)).transpose()?;
        if let Some(db)=src.as_ref(){family_backup::current_format(db)?;}
        let s=self.menu(token)?;
        let guard=s.account_guard();
        if let Some(db)=&src{w12_copy::check_known(&s.db,db,&s.vault.path(source,true)?,source,&||guard.check())?;}
        create_member(&s.db,&s.vault,name,relation,label,origin,&s.identity.owner_principal_id,src.as_ref().map(|db|(db,source)),None,||guard.check())?;
        self.family()
    }
    #[cfg(test)]
    pub(crate) fn restore_scoped_member(&mut self,token:&str,name:&str,proof:&scope_v2::scope_copy::StageProof,pass:&str,mode:RestoreMode)->Result<Family>{
        let s=self.menu(token)?;
        let guard=s.account_guard();
        names(name,"")?;
        let binding=proof.binding();
        if !binding.matches(&s.identity.account_id,None,&proof.backup_id){return Err(ec::INPUT_INVALID)}
        let path=s.vault.path(&proof.backup_id,true)?;
        proof.verify(&path,pass,&||guard.check())?;
        let db=encrypted_db(&path,pass,false,true)?;
        family_backup::current_format(&db)?;
        create_member(&s.db,&s.vault,name,"unspecified","","restore",&s.identity.owner_principal_id,
          Some((&db,&proof.backup_id)),Some((&binding,mode)),||guard.check())?;
        self.family()
    }
    pub fn edit_member(&mut self,token:&str,member:&str,expected_revision:u32,name:&str,role:&str,label:&str) -> Result<Family> {
        let s=self.menu(token)?;
        let (name,label)=(name.trim(),label.trim());
        names(name,label)?;
        let is_self=member==s.identity.self_member_id;
        if (is_self && role!="selfRole") || (!is_self && !relation(role)) { return Err(ec::MEMBER_ROLE_INVALID); }
        let guard=s.account_guard();
        let tx=immediate(&s.db)?;
        let (_,state)=member_revision(&tx,member,expected_revision)?;
        if state!="active" {return Err(ec::RECORD_STATE_CONFLICT);}
        let _lease=member_lease(&s.vault,member,true)?;
        check_name(&tx,name,label,member)?;
        let next=expected_revision.checked_add(1).ok_or(ec::STORAGE_FAILED)?;
        tx.execute("UPDATE members SET display_name=?,name_key=?,relationship_code=?,label=?,label_key=?,revision=? WHERE id=?",
                  params![name,name.to_lowercase(),role,label,label.to_lowercase(),next,member]).storage()?;
        audit(&tx,"member.edited",&s.identity.owner_principal_id,Some(member),Some(next))?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        self.family()
    }
    pub fn change_member_state(&mut self,token:&str,member:&str,expected_revision:u32,archived:bool) -> Result<Family> {
        let s=self.menu(token)?;
        if member==s.identity.self_member_id {return Err(ec::RECORD_STATE_CONFLICT);}
        let guard=s.account_guard();
        let tx=immediate(&s.db)?;
        let (key,state)=member_revision(&tx,member,expected_revision)?;
        let target=if archived{"archived"}else{"active"};
        if state==target {return Err(ec::RECORD_STATE_CONFLICT);}
        let _lease=member_lease(&s.vault,member,true)?;
        // Never switch on/off a private profile's preference as a side effect. The
        // account writer + exclusive member lease excludes concurrent native changes.
        let profile=open(&s.vault.path(member,false)?,&key,false,true)?;
        if alerts::load(&profile,None)?.enabled {return Err(ec::MEMBER_ALERTS_ENABLED);}
        let next=expected_revision.checked_add(1).ok_or(ec::STORAGE_FAILED)?;
        tx.execute("UPDATE members SET state=?,revision=?,access_epoch=access_epoch+1 WHERE id=?",
                   params![target,next,member]).storage()?;
        audit(&tx,if archived{"member.archived"}else{"member.restored"},&s.identity.owner_principal_id,Some(member),Some(next))?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        self.family()
    }
}
fn member_row(r:&rusqlite::Row<'_>)->rusqlite::Result<Member> {
    Ok(Member { id:r.get(0)?, name:r.get(1)?, role:r.get(2)?, label:r.get(3)?,
                creation_origin:r.get(4)?,profile_available:true,state:r.get(5)?,revision:r.get(6)? })
}
fn active_member(db:&Connection,member:&str) -> Result<(Member,String,u32)> {
    db.query_row("SELECT id,display_name,relationship_code,label,creation_origin,state,revision,secret,access_epoch
                  FROM members WHERE id=? AND state='active'",[member],|r|Ok((member_row(r)?,r.get(7)?,r.get(8)?)))
        .optional().storage()?.ok_or(ec::SESSION_LOCKED)
}
fn member_revision(db:&Connection,member:&str,expected:u32) -> Result<(String,String)> {
    let row:Option<(String,String,u32)>=db.query_row("SELECT secret,state,revision FROM members WHERE id=?",[member],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().storage()?;
    let (key,state,revision)=row.ok_or(ec::RECORD_STATE_CONFLICT)?;
    if revision!=expected {return Err(ec::RECORD_REVISION_CONFLICT);}
    Ok((key,state))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locked_account_requires_password_and_issues_new_session() -> Result<()> {
        let root = std::env::temp_dir().join(format!("healthdesk-account-lock-{}", id()?));
        let result = (|| {
            let mut accounts = Accounts::new(root.clone())?;
            let pass = "Synthetic-account-pass!";
            let family = accounts.authenticate("Synthetic account", pass, true)?;
            let profile = accounts.enter(&family.token, &family.members[0].id)?;
            assert!(!accounts.is_locked_profile());
            accounts.lock_current();
            assert!(accounts.signed.is_none());
            assert!(accounts.is_locked_profile());
            assert!(matches!(accounts.resume_locked(""), Err(crate::error_codes::AUTH_INVALID_CREDENTIALS)));
            assert!(matches!(accounts.resume_locked("Wrong-synthetic-pass!"), Err(crate::error_codes::AUTH_INVALID_CREDENTIALS)));
            assert!(matches!(accounts.touch(&profile.token), Err(crate::error_codes::SESSION_LOCKED)));
            let resumed = accounts.resume_locked(pass)?;
            assert!(!accounts.is_locked_profile());
            assert_ne!(resumed.token, profile.token);
            accounts.touch(&resumed.token)?;
            assert!(accounts.touch(&profile.token).is_err());
            accounts.lock_current();
            accounts.logout();
            assert!(matches!(accounts.resume_locked(pass), Err(crate::error_codes::SESSION_LOCKED)));
            Ok(())
        })();
        let _ = fs::remove_dir_all(root);
        result
    }
}

#[cfg(test)]
#[path="account_lifecycle_tests.rs"]
mod lifecycle_tests;

#[cfg(test)]
#[path="shared_cabinet_account_tests.rs"]
mod shared_cabinet_account_tests;

#[path="dose_sharing.rs"]
mod dose_sharing;
pub use dose_sharing::DoseSharing;
#[path="accounts_cabinet_links.rs"]
mod accounts_cabinet_links;
#[cfg(test)]
#[path="family_backup_tests.rs"]
mod family_backup_tests;

#[path="family_backup.rs"]
mod family_backup;
pub use family_backup::{FamilyBackupPreview,FamilyRestoreReceipt};

#[cfg(test)]
#[path="accounts_ingest_tests.rs"]
mod accounts_ingest_tests;

#[path="accounts_ingest.rs"]
mod accounts_ingest;
pub use accounts_ingest::{IngestPackagePreview,IngestGroupReview,IngestGroupOutcome};

#[path="accounts_device.rs"] pub(crate) mod accounts_device;
pub use accounts_device::{DeviceRegistry,DeviceScopeInput,PairOffer};
#[path="accounts_device_ingest.rs"] mod accounts_device_ingest;
#[cfg(any(test,feature="mobile-r3-candidate"))]
pub use accounts_device_ingest::ReceiptCheck;
#[cfg(test)]
#[path="accounts_device_tests.rs"] mod accounts_device_tests;

#[cfg(test)]
#[path="d5_privacy_tests.rs"]
mod d5_privacy_tests;

#[derive(serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeReceipt{backup:String,file:String,binding:scope_v2::Binding}
impl Accounts {
    pub(crate) fn publish_scoped_member(&mut self,selection:scope_v2::scope_copy::Selection,scope:RequestedScope,pass:&str)->Result<String>{
        self.revalidate_member(selection.authority())?;
        let auth=self.capture_member(&selection.authority().token)?;
        let s=self.signed()?;
        let db=&s.db;
        let proof=scope_v2::scope_copy::confirm(&mut s.vault,&auth.token,selection,scope,pass,|p|{
            let receipt=ScopeReceipt{backup:p.backup_id.clone(),file:p.file_digest.clone(),binding:p.binding()};
            let tx=immediate(db)?;
            tx.execute("INSERT INTO events(action,principal_id,member_id,source_account_id,source_manifest) VALUES('member.scope-v2',?,?,?,?)",
                params![auth.actor,auth.member,auth.account,serde_json::to_vec(&receipt).storage()?]).storage()?;
            auth.check()?;
            tx.commit().storage()
        },&|_|Ok(()))?;
        auth.check()?;
        Ok(proof.backup_id)
    }
    pub(crate) fn restore_member_receipt(&mut self,token:&str,name:&str,id:&str,pass:&str,mode:RestoreMode)->Result<Family>{
        #[cfg(all(test, feature = "sport-workbench-candidate"))]
        if self.sport_bound(token,id)? {return self.restore_sport(token,name,"",id,pass,mode);}
        let s=self.menu(token)?;
        let guard=s.account_guard();
        names(name,"")?;
        let path=s.vault.path(id,true)?;
        let raw:Vec<u8>=s.db.query_row("SELECT source_manifest FROM events WHERE action='member.scope-v2' AND source_account_id=? AND json_extract(CAST(source_manifest AS TEXT),'$.backup')=? GROUP BY source_account_id HAVING count(*)=1",
            params![s.identity.account_id,id],|r|r.get(0)).storage()?;
        let receipt:ScopeReceipt=serde_json::from_slice(&raw).storage()?;
        let gate=||guard.check();
        if receipt.backup!=id||!receipt.binding.matches(&s.identity.account_id,None,id)||receipt.file!=w12_copy::file_hash(&path,&gate)?{return Err(ec::RESTORE_CONFLICT)}
        let db=encrypted_db(&path,pass,false,true)?;
        family_backup::current_format(&db)?;
        create_member(&s.db,&s.vault,name,"unspecified","","restore",&s.identity.owner_principal_id,
            Some((&db,id)),Some((&receipt.binding,mode)),gate)?;
        self.family()
    }
    pub(crate) fn prepare_scope_fixture(
        &mut self,token:&str,scope:crate::p4_weather_history::transfer::RequestedScope,
    )->Result<crate::p4_weather_history::scope_v2::scope_copy::Selection>{
        let authority=self.capture_member(token)?;
        let (account,member)=(authority.account.clone(),authority.member.clone());
        let source=self.current()?.db(token)?;
        crate::p4_weather_history::scope_v2::scope_copy::Selection::prepare(
            authority,account,member,scope,source,
        )
    }

    #[cfg(test)]
    pub(crate) fn confirm_scope_fixture(
        &mut self,selection:crate::p4_weather_history::scope_v2::scope_copy::Selection,
        scope:crate::p4_weather_history::transfer::RequestedScope,
        pass:&str,
        checkpoint:&impl Fn(crate::p4_weather_history::scope_v2::scope_copy::Checkpoint<'_>)->Result<()>,
    )->Result<crate::p4_weather_history::scope_v2::scope_copy::StageProof>{
        self.revalidate_member(selection.authority())?;
        let token=selection.authority().token.clone();
        crate::p4_weather_history::scope_v2::scope_copy::confirm(
            self.current()?,&token,selection,scope,pass,|_|Ok(()),checkpoint,
        )
    }
}

#[cfg(all(test, feature = "sport-workbench-candidate"))]
#[path = "../tests/sport/member.rs"]
pub(crate) mod sport_member;
