use super::*;
use crate::error_codes as ec;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
pub struct Member {
    pub id: String,
    name: String,
    role: String,
}
#[derive(Serialize)]
pub struct Family {
    pub token: String,
    username: String,
    pub members: Vec<Member>,
    backups: Vec<String>,
    legacy: Catalog,
}
struct SignedIn {
    username: String,
    db: Connection,
    vault: Vault,
    menu: Option<String>,
    last: Instant,
    member: Option<String>,
}
struct LockedAccount {
    username: String,
    root: PathBuf,
    member: String,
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
    source: Option<&Connection>,
) -> Result<()> {
    let member = id()?;
    let key = format!("{}{}", id()?, id()?);
    let path = vault.path(&member, false)?;
    let writer = staging::Writer::acquire(vault)?;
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
    db.execute(
        "INSERT INTO members(id,name,role,secret) VALUES(?,?,?,?)",
        params![member, name, role, key],
    ).map_err(|e| match e {
        rusqlite::Error::SqliteFailure(code, _) if code.code == rusqlite::ErrorCode::ConstraintViolation => ec::MEMBER_EXISTS,
        _ => ec::STORAGE_FAILED,
    })?;
    stage.registered();
    #[cfg(test)]
    if source.is_some() { crate::tests::interrupt_copy("registered"); }
    stage.finish(&path)?;
    Ok(())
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
    pub fn is_signed_out(&self) -> bool {
        self.signed.is_none() && self.locked.is_none()
    }
    pub fn logout(&mut self) {
        self.signed = None;
        self.locked = None;
    }
    /// Keep the profile identity, not either unlocked database or its token.
    pub fn lock_current(&mut self) {
        if let Some(s) = self.signed.take() {
            self.locked = s.member.map(|member| LockedAccount {
                username: s.username,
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
        let key: String = db
            .query_row("SELECT secret FROM members WHERE id=?", [&locked.member], |r| r.get(0))
            .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
        let mut vault = Vault::new(locked.root.clone())?;
        let data = vault.unlock(Some(locked.member.clone()), &key)?;
        self.signed = Some(SignedIn {
            username: locked.username.clone(),
            db,
            vault,
            menu: None,
            last: Instant::now(),
            member: Some(locked.member.clone()),
        });
        self.locked = None;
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
                db.execute_batch("CREATE TABLE members(id TEXT PRIMARY KEY,name TEXT NOT NULL COLLATE NOCASE UNIQUE,role TEXT NOT NULL,secret TEXT NOT NULL);
 CREATE TABLE events(action TEXT NOT NULL,created TEXT DEFAULT CURRENT_TIMESTAMP);").storage()?;
                create_member(&db, &vault, username.trim(), "selfRole", None)?;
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
        let display: String = db
            .query_row("SELECT name FROM members WHERE role='selfRole'", [], |r| {
                r.get(0)
            })
            .map_err(|_| ec::AUTH_INVALID_CREDENTIALS)?;
        if display.to_lowercase() != name {
            return Err(ec::AUTH_INVALID_CREDENTIALS);
        }
        db.execute(
            "INSERT INTO events(action) VALUES(?)",
            [if register { "register" } else { "login" }],
        )
        .storage()?;
        let vault = Vault::new(root)?;
        self.signed = Some(SignedIn {
            username: display,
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
            s.db.prepare("SELECT id,name,role FROM members ORDER BY rowid")
                .storage()?;
        let mut members = q
            .query_map([], |r| {
                Ok(Member {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    role: r.get(2)?,
                })
            })
            .storage()?
            .collect::<rusqlite::Result<Vec<_>>>()
            .storage()?;
        let catalog = s.vault.catalog()?;
        members.retain(|member| catalog.profiles.contains(&member.id));
        let backups = catalog.backups;
        s.menu = Some(token.clone());
        Ok(Family {
            token,
            username: s.username.clone(),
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
        let key: String =
            s.db.query_row("SELECT secret FROM members WHERE id=?", [member], |r| {
                r.get(0)
            })
            .map_err(|_| ec::SESSION_LOCKED)?;
        let data = s.vault.unlock(Some(member.into()), &key)?;
        s.menu = None;
        s.member = Some(member.into());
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
        self.menu(token)?;
        let name = name.trim();
        if !valid_name(name) {
            return Err(ec::MEMBER_NAME_INVALID);
        }
        let original = match role {
            "legacy" => Some(self.legacy.path(source, false)?),
            "oldBackup" => Some(self.legacy.path(source, true)?),
            "restore" => Some(self.current()?.path(source, true)?),
            "partner" | "child" | "parent" | "otherRole" if source.is_empty() => None,
            _ => return Err(ec::MEMBER_ROLE_INVALID),
        };
        let src = original.map(|p| open(&p, pass, false, true)).transpose()?;
        let s = self.menu(token)?;
        create_member(&s.db, &s.vault, name, role, src.as_ref())?;
        self.family()
    }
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
