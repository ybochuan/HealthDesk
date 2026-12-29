//! Test-only encrypted member rebuilds. Never accept caller-supplied paths or copy unknown DDL.
//! This has no .hdfamily reader/writer or cabinet access.
use super::*;
use rusqlite::types::Value;
use std::io::Read;

const TABLES: [&str; 12] = [
    "measurements",
    "audit",
    "daily_changes",
    "activity_events",
    "sport_import_batch",
    "sport_source",
    "sport_session",
    "sport_stream_chunk",
    "sport_interval",
    "sport_link",
    "sport_activity_head",
    "sport_operation",
];
const MEMBER: u64 = 256 * 1024 * 1024;
const TOTAL: u64 = 1024 * 1024 * 1024;

pub(super) struct Archive {
    pub(super) members: Vec<MemberFile>,
    manifest: [u8; 32],
}
pub(super) struct MemberFile {
    pub(super) path: PathBuf,
    profile: String,
    digest: [u8; 32],
}
impl Drop for MemberFile {
    fn drop(&mut self) {
        discard_created(&self.path)
    }
}

fn charge(remaining: &mut u64, size: u64) -> Result<()> {
    if size == 0 || size > MEMBER {
        return Err(BAD);
    }
    *remaining = remaining.checked_sub(size).ok_or(BAD)?;
    Ok(())
}
fn fingerprint(path: &Path, remaining: &mut u64) -> Result<[u8; 32]> {
    let meta = fs::symlink_metadata(path).storage()?;
    if !regular_path(&meta, false) {
        return Err(BAD);
    }
    charge(remaining, meta.len())?;
    let mut file = fs::File::open(path).storage()?.take(meta.len() + 1);
    let mut h = Sha256::new();
    let mut block = [0u8; 65536];
    let mut n = 0;
    loop {
        let used = file.read(&mut block).storage()?;
        if used == 0 {
            break;
        }
        n += used as u64;
        h.update(&block[..used]);
    }
    if n != meta.len() {
        return Err(BAD);
    }
    Ok(h.finalize().into())
}

fn checked(db: &Connection, profile: &str) -> Result<()> {
    sources::audit(db, profile)?;
    check_supported_domains(db)
}

pub(super) fn check_supported_domains(db: &Connection) -> Result<()> {
    verify(db)?;
    let entries = crate::read(db)?;
    crate::daily::list(db, &entries, None)?;
    // Refuse other records rather than silently losing them on rebuild.
    for (kind, name, _, _) in schema_objects(db)? {
        if kind == "table" && !TABLES.contains(&name.as_str()) {
            if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err(BAD);
            }
            if db
                .prepare(&format!("SELECT 1 FROM {name} LIMIT 1"))
                .storage()?
                .exists([])
                .storage()?
            {
                return Err(BAD);
            }
        }
    }
    Ok(())
}

// Read every column in the known layout. A fresh member needs a fresh partition;
// only its partition and the derived request binding may differ.
fn visit(
    source: &Connection,
    profile: &str,
    mut accept: impl FnMut(&str, &[Value]) -> Result<()>,
) -> Result<()> {
    let part = ledger::partition(profile)?;
    for name in TABLES {
        let mut stmt = source
            .prepare(&format!("SELECT * FROM {name} ORDER BY rowid"))
            .storage()?;
        let n = stmt.column_count();
        let mut rows = stmt.query([]).storage()?;
        while let Some(row) = rows.next().storage()? {
            let mut values = (0..n)
                .map(|i| row.get::<_, Value>(i))
                .collect::<rusqlite::Result<Vec<_>>>()
                .storage()?;
            if name == "sport_source" {
                values[6] = Value::Blob(part.to_vec())
            }
            if name == "sport_operation" {
                let r: Receipt =
                    serde_json::from_slice(row.get_ref(6).storage()?.as_blob().storage()?)
                        .map_err(|_| BAD)?;
                values[2] = Value::Blob(ledger::request(part, &r)?.to_vec());
            }
            accept(name, &values)?;
        }
    }
    Ok(())
}
fn rebuild(
    source: &Connection,
    old: &str,
    dest: &mut Connection,
    new: &str,
    guard: &OperationGuard,
) -> Result<()> {
    guard.check()?;
    checked(source, old)?;
    if installed(dest)? || !list(dest, None)?.is_empty() {
        return Err(BAD);
    }
    let tx = dest
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .storage()?;
    tx.execute_batch(DDL).storage()?;
    tx.pragma_update(None, "user_version", ISOLATED).storage()?;
    visit(source, new, |table, values| {
        guard.check()?;
        let bind = vec!["?"; values.len()].join(",");
        tx.execute(
            &format!("INSERT INTO {table} VALUES({bind})"),
            rusqlite::params_from_iter(values),
        )
        .storage()?;
        Ok(())
    })?;
    checked(&tx, new)?;
    guard.check()?;
    tx.commit().storage()?;
    guard.check()
}

fn compare(
    source: &Connection,
    copy: &Connection,
    profile: &str,
    guard: &OperationGuard,
) -> Result<()> {
    checked(copy, profile)?;
    same_layout(source, copy)?;
    let mut all = HashMap::<&str, usize>::new();
    for table in TABLES {
        let n = copy
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |v| v.get(0))
            .storage()?;
        all.insert(table, n);
    }
    let mut current = String::new();
    let mut index = 0;
    visit(source, profile, |name, values| {
        guard.check()?;
        if name != current {
            current = name.to_owned();
            index = 0
        }
        index += 1;
        let remaining = all.get_mut(name).ok_or(BAD)?;
        *remaining = remaining.checked_sub(1).ok_or(BAD)?;
        let key = if matches!(name, "activity_events" | "measurements" | "daily_changes") {
            "seq"
        } else {
            "rowid"
        };
        let rowid = if matches!(name, "activity_events" | "measurements" | "daily_changes") {
            values[0].clone()
        } else {
            Value::Integer(index)
        };
        let same = copy
            .query_row(
                &format!("SELECT * FROM {name} WHERE {key}=?"),
                [rowid],
                |r| {
                    for (i, v) in values.iter().enumerate() {
                        if &r.get::<_, Value>(i)? != v {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                },
            )
            .storage()?;
        if !same {
            return Err(BAD);
        }
        Ok(())
    })?;
    if all.values().any(|n| *n != 0) {
        return Err(BAD);
    }
    guard.check()
}

pub(super) fn family(input: &mut [(&mut Desk, &str)], pass: &str) -> Result<Archive> {
    if !(1..=64).contains(&input.len()) || !valid_pass(pass) {
        return Err(BAD);
    }
    let mut seen = HashSet::new();
    let mut guards = vec![];
    let mut budget = TOTAL;
    for (desk, token) in input.iter_mut() {
        guards.push(desk.auth(token)?);
        if !seen.insert(desk.profile.clone()) {
            return Err(BAD);
        }
        charge(
            &mut budget,
            fs::metadata(desk.vault.path(&desk.profile, false)?)
                .storage()?
                .len(),
        )?;
    }
    let mut members = vec![];
    let mut remaining = TOTAL;
    for ((desk, token), guard) in input.iter_mut().zip(&guards) {
        let source = desk.vault.db(token)?.transaction().storage()?;
        let path = std::env::temp_dir().join(format!("sd02-backup-{}", id()?));
        let mut out = open(&path, pass, true, false)?;
        let mut member = MemberFile {
            path,
            profile: desk.profile.clone(),
            digest: [0; 32],
        };
        rebuild(&source, &desk.profile, &mut out, &desk.profile, guard)?;
        drop(out);
        let check = encrypted_db(&member.path, pass, false, true)?;
        compare(&source, &check, &desk.profile, guard)?;
        member.digest = fingerprint(&member.path, &mut remaining)?;
        members.push(member);
    }
    for g in guards {
        g.check()?
    }
    Ok(Archive {
        manifest: manifest(&members)?,
        members,
    })
}

// Held separately from the files, in this test process only.
fn manifest(files: &[MemberFile]) -> Result<[u8; 32]> {
    digest(
        &files
            .iter()
            .map(|f| (&f.profile, f.digest))
            .collect::<Vec<_>>(),
    )
}

impl Archive {
    pub(super) fn restore(&self, pass: &str) -> Result<Vec<(Desk, String)>> {
        if self.manifest != manifest(&self.members)? {
            return Err(BAD);
        }
        let mut remaining = TOTAL;
        for file in &self.members {
            if fingerprint(&file.path, &mut remaining)? != file.digest {
                return Err(BAD);
            }
        }
        let mut fresh = vec![];
        for file in &self.members {
            let mut archive = encrypted_db(&file.path, pass, false, true)?;
            let source = archive.transaction().storage()?;
            let (mut desk, t) = Desk::new()?;
            let guard = desk.auth(&t)?;
            let path = desk.vault.path(&desk.profile, false)?;
            rebuild(
                &source,
                &file.profile,
                desk.vault.db(&t)?,
                &desk.profile,
                &guard,
            )?;
            *desk.vault.db(&t)? = Connection::open_in_memory().storage()?;
            let check = encrypted_db(&path, &desk.pass, false, false)?;
            compare(&source, &check, &desk.profile, &guard)?;
            *desk.vault.db(&t)? = check;
            fresh.push((desk, t));
        }
        for (desk, t) in &mut fresh {
            desk.auth(t)?.check()?
        }
        Ok(fresh)
    }
}

#[test]
fn quota_boundaries() {
    let mut remaining = TOTAL;
    assert!(charge(&mut remaining, 0).is_err());
    assert!(charge(&mut remaining, MEMBER + 1).is_err());
    for _ in 0..4 {
        assert!(charge(&mut remaining, MEMBER).is_ok())
    }
    assert!(charge(&mut remaining, 1).is_err());
}

// The opt-in belongs to one randomly created synthetic Accounts root on
// this test thread. It never changes the ordinary profile_schema gate.
thread_local! {
    static FAMILY_ROOT: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}
pub(super) struct FamilyScope;
pub(super) fn enable(root: &Path) -> FamilyScope {
    assert_eq!(root.parent(), Some(std::env::temp_dir().as_path()));
    assert!(root
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("sd02-accounts-")
        .is_some_and(is_id));
    FAMILY_ROOT.with(|r| assert!(r.replace(Some(root.join("accounts"))).is_none()));
    FamilyScope
}
impl Drop for FamilyScope {
    fn drop(&mut self) {
        FAMILY_ROOT.with(|r| r.take());
    }
}

impl Vault {
    pub(crate) fn sport_fixture_enabled(&self) -> bool {
        FAMILY_ROOT.with(|r| {
            r.borrow()
                .as_ref()
                .is_some_and(|v| Some(v.as_path()) == self.root.parent())
        })
    }
    pub(crate) fn sport_member_candidate(&mut self, token: &str) -> Result<bool> {
        if !self.sport_fixture_enabled() {
            return Ok(false);
        }
        Ok(self
            .db(token)?
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .storage()?
            == ISOLATED)
    }
    pub(crate) fn sport_family_source(
        &self,
        path: &Path,
        key: &str,
        member: &str,
        readonly: bool,
    ) -> Result<Option<Connection>> {
        if !self.sport_fixture_enabled() {
            return Ok(None);
        }
        let db = encrypted_db(path, key, false, readonly)?;
        let version = db
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .map_err(|_| BAD)?;
        if version != ISOLATED {
            return Ok(None);
        }
        checked(&db, member)?;
        Ok(Some(db))
    }

    pub(crate) fn sport_family_copy(
        source: &Connection,
        old: &str,
        path: &Path,
        key: &str,
        new: &str,
        g: &OperationGuard,
    ) -> Result<[u8; 32]> {
        g.check()?;
        let snapshot = source.unchecked_transaction().storage()?;
        let mut out = open(path, key, true, false)?;
        rebuild(&snapshot, old, &mut out, new, g)?;
        drop(out);
        let mut budget = MEMBER;
        let proof = fingerprint(path, &mut budget)?;
        let reopened = encrypted_db(path, key, false, true)?;
        compare(&snapshot, &reopened, new, g)?;
        snapshot.commit().storage()?;
        g.check()?;
        Ok(proof)
    }

    pub(crate) fn sport_family_check(
        path: &Path,
        key: &str,
        member: &str,
        proof: [u8; 32],
        g: &OperationGuard,
    ) -> Result<()> {
        g.check()?;
        let mut budget = MEMBER;
        if fingerprint(path, &mut budget)? != proof {
            return Err(BAD);
        }
        let db = encrypted_db(path, key, false, true)?;
        checked(&db, member)?;
        let mut budget = MEMBER;
        if fingerprint(path, &mut budget)? != proof {
            return Err(BAD);
        }
        g.check()
    }
}
