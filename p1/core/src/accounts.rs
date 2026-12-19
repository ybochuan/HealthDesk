use super::*;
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
}
pub struct Accounts {
    legacy: Vault,
    signed: Option<SignedIn>,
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
    if let Some(src) = source {
        copy_verified(src, &path, &key)?
    } else {
        open(&path, &key, true, false)?;
    }
    let result = db.execute(
        "INSERT INTO members(id,name,role,secret) VALUES(?,?,?,?)",
        params![member, name, role, key],
    );
    if result.is_err() {
        let _ = fs::remove_file(&path);
        return Err("memberExists");
    }
    Ok(())
}
impl Accounts {
    pub fn new(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("accounts")).storage()?;
        Ok(Self {
            legacy: Vault::new(root)?,
            signed: None,
        })
    }
    pub fn logout(&mut self) {
        self.signed = None
    }
    fn signed(&mut self) -> Result<&mut SignedIn> {
        if self
            .signed
            .as_ref()
            .is_some_and(|s| s.last.elapsed() > Duration::from_secs(900))
        {
            self.logout()
        }
        self.signed.as_mut().ok_or("locked")
    }
    pub fn current(&mut self) -> Result<&mut Vault> {
        Ok(&mut self.signed()?.vault)
    }
    fn menu(&mut self, token: &str) -> Result<&mut SignedIn> {
        let s = self.signed()?;
        if s.menu.as_deref() != Some(token) {
            return Err("locked");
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
            return Err("badName");
        }
        if !valid_pass(pass) {
            return Err("password");
        }
        let key: String = Sha256::digest(name.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let parent = self.legacy.root.join("accounts");
        let root = parent.join(key);
        if register {
            if root.exists() {
                return Err("userExists");
            }
            // Publish only after both the directory and the first member are ready.
            let stage = parent.join(format!("{}.tmp", id()?));
            fs::create_dir(&stage).storage()?;
            {
                let vault = Vault::new(stage.clone())?;
                let db = encrypted_db(&stage.join("account.db"), pass, true, false)?;
                db.execute_batch("CREATE TABLE members(id TEXT PRIMARY KEY,name TEXT NOT NULL COLLATE NOCASE UNIQUE,role TEXT NOT NULL,secret TEXT NOT NULL);
 CREATE TABLE events(action TEXT NOT NULL,created TEXT DEFAULT CURRENT_TIMESTAMP);").storage()?;
                create_member(&db, &vault, username.trim(), "selfRole", None)?;
            }
            fs::rename(&stage, &root).storage()?;
        }
        let db =
            encrypted_db(&root.join("account.db"), pass, false, false).map_err(|_| "badLogin")?;
        let display: String = db
            .query_row("SELECT name FROM members WHERE role='selfRole'", [], |r| {
                r.get(0)
            })
            .map_err(|_| "badLogin")?;
        if display.to_lowercase() != name {
            return Err("badLogin");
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
        });
        self.family()
    }
    fn family(&mut self) -> Result<Family> {
        let legacy = self.legacy.catalog()?;
        let s = self.signed()?;
        let token = id()?;
        let mut q =
            s.db.prepare("SELECT id,name,role FROM members ORDER BY rowid")
                .storage()?;
        let members = q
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
        let backups = s.vault.catalog()?.backups;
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
            .map_err(|_| "locked")?;
        let data = s.vault.unlock(Some(member.into()), &key)?;
        s.menu = None;
        Ok(data)
    }
    pub fn leave(&mut self, token: &str) -> Result<Family> {
        let s = self.signed()?;
        s.vault.touch(token)?;
        s.vault.lock();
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
            return Err("badName");
        }
        let original = match role {
            "legacy" => Some(self.legacy.path(source, false)?),
            "oldBackup" => Some(self.legacy.path(source, true)?),
            "restore" => Some(self.current()?.path(source, true)?),
            "partner" | "child" | "parent" | "otherRole" if source.is_empty() => None,
            _ => return Err("badName"),
        };
        let src = original.map(|p| open(&p, pass, false, true)).transpose()?;
        let s = self.menu(token)?;
        create_member(&s.db, &s.vault, name, role, src.as_ref())?;
        self.family()
    }
}
