use super::*;
use crate::error_codes as ec;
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
    revision INTEGER,created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
PRAGMA user_version=1;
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
    if version != 1 { return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED); }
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
    legacy: Catalog,
}
struct SignedIn {
    identity: Identity,
    db: Connection,
    vault: Vault,
    menu: Option<String>,
    last: Instant,
    member: Option<ActiveMember>,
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
    legacy: Vault,
    signed: Option<SignedIn>,
    locked: Option<LockedAccount>,
}
fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.chars().count()) && !name.chars().any(char::is_control)
}
fn create_member(
    db: &Connection,
    vault: &Vault,
    name: &str,
    role: &str,
    label: &str,
    origin: &str,
    principal: &str,
    source: Option<&Connection>,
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
    if let Some(src) = source {
        copy_verified(src, &stage.path, &key, true)?;
    } else {
        open(&stage.path, &key, true, false)?;
    }
    stage.sync()?;
    #[cfg(test)]
    if source.is_some() { crate::tests::interrupt_copy("verified"); }
    tx.execute(
        "INSERT INTO members(id,display_name,name_key,relationship_code,label,label_key,secret,creation_origin)
         VALUES(?,?,?,?,?,?,?,?)",
        params![member,name,name.to_lowercase(),role,label,label.to_lowercase(),key,origin],
    ).storage()?;
    audit(&tx,"member.created",principal,Some(&member),Some(1))?;
    tx.commit().storage()?;
    stage.registered();
    #[cfg(test)]
    if source.is_some() { crate::tests::interrupt_copy("registered"); }
    stage.finish(&path)?;
    Ok(member)
}
impl Accounts {
    pub fn new(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("accounts")).storage()?;
        Ok(Self {
            legacy: Vault::new(root)?,
            signed: None,
            locked: None,
        })
    }
    pub fn logout(&mut self) {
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
        let locked = self.locked.as_ref().ok_or(ec::SESSION_LOCKED)?;
        let db = encrypted_db(&locked.root.join("account.db"), pass, false, false)
            .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
        let info = identity(&db,&locked.username.to_lowercase())?;
        if info.account_id!=locked.account_id { return Err(ec::SESSION_LOCKED); }
        let vault=Vault::new(locked.root.clone())?;
        let (metadata,key,epoch)=active_member(&db,&locked.member.id)?;
        if epoch!=locked.member.epoch { return Err(ec::SESSION_LOCKED); }
        let mut vault=vault;
        let mut data=vault.unlock(Some(locked.member.id.clone()),&key)?;
        data.member=Some(metadata);
        // Only now transfer the existing lease. Wrong credentials/failed opens
        // leave the locked state and its original OS lock intact.
        let member=self.locked.take().ok_or(ec::SESSION_LOCKED)?.member;
        self.signed=Some(SignedIn{
            identity:info,db,vault,menu:None,last:Instant::now(),
            member:Some(member),
        });
        Ok(data)
    }
    fn signed(&mut self) -> Result<&mut SignedIn> {
        if self
            .signed
            .as_ref()
            .is_some_and(|s| s.last.elapsed() > Duration::from_secs(900))
        {
            self.lock_current()
        }
        self.signed.as_mut().ok_or(ec::SESSION_LOCKED)
    }
    pub fn current(&mut self) -> Result<&mut Vault> {
        Ok(&mut self.signed()?.vault)
    }
    fn menu(&mut self, token: &str) -> Result<&mut SignedIn> {
        let s = self.signed()?;
        if s.menu.as_deref() != Some(token) {
            return Err(ec::SESSION_LOCKED);
        }
        s.last = Instant::now();
        Ok(s)
    }
    pub fn touch(&mut self, token: &str) -> Result<()> {
        let s = self.signed()?;
        if s.menu.as_deref() != Some(token) {
            s.vault.touch(token)?
        }
        s.last = Instant::now();
        Ok(())
    }
    pub fn folder(&mut self, token: &str) -> Result<PathBuf> {
        self.touch(token)?;
        Ok(self.current()?.backups())
    }
    pub fn authenticate(&mut self, username: &str, pass: &str, register: bool) -> Result<Family> {
        self.logout();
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
        let parent = self.legacy.root.join("accounts");
        let root = parent.join(key);
        if register {
            if root.exists() {
                return Err(ec::AUTH_USERNAME_TAKEN);
            }
            // Publish only after both the directory and the first member are ready.
            let stage = parent.join(format!("{}.tmp", id()?));
            fs::create_dir(&stage).storage()?;
            let prepared: Result<()> = (|| {
                let vault = Vault::new(stage.clone())?;
                let db = encrypted_db(&stage.join("account.db"), pass, true, false)?;
                db.execute_batch(ACCOUNT_SCHEMA).storage()?;
                let principal = id()?;
                let member = create_member(&db,&vault,username.trim(),"selfRole","","registration",&principal,None)?;
                db.execute("INSERT INTO account_meta(singleton,account_id,owner_principal_id,login_name,login_canonical,self_member_id) VALUES(1,?,?,?,?,?)",
                    params![id()?,principal,username.trim(),name,member]).storage()?;
                drop(db);
                fs::rename(&stage, &root).storage()?;
                Ok(())
            })();
            if let Err(e) = prepared {
                // A failed registration must not leave its staged account behind.
                let _ = fs::remove_dir_all(&stage);
                return Err(e);
            }
        }
        let db =
            encrypted_db(&root.join("account.db"), pass, false, false)
                .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
        let info=identity(&db,&name)?;
        audit(&db,if register {"register"} else {"login"},&info.owner_principal_id,None,None)?;
        let vault = Vault::new(root)?;
        self.signed = Some(SignedIn {
            identity: info,
            db,
            vault,
            menu: None,
            last: Instant::now(),
            member: None,
        });
        self.family()
    }
    fn family(&mut self) -> Result<Family> {
        let legacy = self.legacy.catalog()?;
        let s = self.signed()?;
        // An interrupted publication must not prevent access to unrelated members.
        if let Ok(writer) = staging::Writer::acquire(&s.vault) {
            writer.recover(&s.vault, Some(&s.db))?;
        }
        let token = id()?;
        let mut q =
            s.db.prepare("SELECT id,display_name,relationship_code,label,creation_origin,state,revision FROM members ORDER BY rowid")
                .storage()?;
        let mut members = q
            .query_map([], member_row)
            .storage()?
            .collect::<rusqlite::Result<Vec<_>>>()
            .storage()?;
        let catalog = s.vault.catalog()?;
        members.retain(|member| catalog.profiles.contains(&member.id));
        let backups = catalog.backups;
        s.menu = Some(token.clone());
        Ok(Family {
            token,
            username:s.identity.login_name.clone(),
            account_id:s.identity.account_id.clone(),
            self_member_id:s.identity.self_member_id.clone(),
            members,
            backups,
            legacy,
        })
    }
    pub fn refresh(&mut self, token: &str) -> Result<Family> {
        self.menu(token)?;
        self.family()
    }
    pub fn enter(&mut self, token: &str, member: &str) -> Result<Session> {
        let s = self.menu(token)?;
        // Validate membership before creating any on-disk lease for this ID.
        let active:bool=s.db.query_row("SELECT EXISTS(SELECT 1 FROM members WHERE id=? AND state='active')",
            [member],|r|r.get(0)).storage()?;
        if !active {return Err(ec::SESSION_LOCKED);}
        let lease=member_lease(&s.vault,member,false)?;
        let (metadata,key,epoch)=active_member(&s.db,member)?;
        let mut data=s.vault.unlock(Some(member.into()),&key)?;
        data.member=Some(metadata);
        s.menu=None;
        s.member=Some(ActiveMember{id:member.into(),epoch,_lease:lease});
        Ok(data)
    }
    pub fn leave(&mut self, token: &str) -> Result<Family> {
        let s = self.signed()?;
        s.vault.touch(token)?;
        s.vault.lock();
        s.member = None;
        s.last = Instant::now();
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
            "legacy" => (Some(self.legacy.path(source,false)?),"unspecified","legacy"),
            "oldBackup" => (Some(self.legacy.path(source,true)?),"unspecified","oldBackup"),
            "restore" => (Some(self.current()?.path(source,true)?),"unspecified","restore"),
            r if relation(r) && source.is_empty() => (None,r,"manual"),
            _=>return Err(ec::MEMBER_ROLE_INVALID),
        };
        let src=original.map(|p|open(&p,pass,false,true)).transpose()?;
        let s=self.menu(token)?;
        create_member(&s.db,&s.vault,name,relation,label,origin,&s.identity.owner_principal_id,src.as_ref())?;
        self.family()
    }
    pub fn edit_member(&mut self,token:&str,member:&str,expected_revision:u32,name:&str,role:&str,label:&str) -> Result<Family> {
        let s=self.menu(token)?;
        let (name,label)=(name.trim(),label.trim());
        names(name,label)?;
        let is_self=member==s.identity.self_member_id;
        if (is_self && role!="selfRole") || (!is_self && !relation(role)) { return Err(ec::MEMBER_ROLE_INVALID); }
        let tx=immediate(&s.db)?;
        let (_,state)=member_revision(&tx,member,expected_revision)?;
        if state!="active" {return Err(ec::RECORD_STATE_CONFLICT);}
        let _lease=member_lease(&s.vault,member,true)?;
        check_name(&tx,name,label,member)?;
        let next=expected_revision.checked_add(1).ok_or(ec::STORAGE_FAILED)?;
        tx.execute("UPDATE members SET display_name=?,name_key=?,relationship_code=?,label=?,label_key=?,revision=? WHERE id=?",
                  params![name,name.to_lowercase(),role,label,label.to_lowercase(),next,member]).storage()?;
        audit(&tx,"member.edited",&s.identity.owner_principal_id,Some(member),Some(next))?;
        tx.commit().storage()?;
        self.family()
    }
    pub fn change_member_state(&mut self,token:&str,member:&str,expected_revision:u32,archived:bool) -> Result<Family> {
        let s=self.menu(token)?;
        if member==s.identity.self_member_id {return Err(ec::RECORD_STATE_CONFLICT);}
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
        tx.commit().storage()?;
        self.family()
    }
}
fn member_row(r:&rusqlite::Row<'_>)->rusqlite::Result<Member> {
    Ok(Member { id:r.get(0)?, name:r.get(1)?, role:r.get(2)?, label:r.get(3)?,
                creation_origin:r.get(4)?,state:r.get(5)?,revision:r.get(6)? })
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
