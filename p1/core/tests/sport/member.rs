//! Candidate-only member backups bound to the source account event.
use super::*;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Stop {
    Return,
    BeforeCommit,
    Registered,
    Published,
}

thread_local! { static STOP: Cell<Option<Stop>> = const { Cell::new(None) }; }

fn checkpoint(phase: Stop) {
    if STOP.get() == Some(phase) {
        std::process::exit(match phase {
            Stop::BeforeCommit => 84,
            Stop::Registered => 85,
            Stop::Published => 86,
            Stop::Return => unreachable!(),
        });
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    account: String,
    member: String,
    backup: String,
    scope: RequestedScope,
    file: String,
    #[serde(default)]
    binding: Option<scope_v2::Binding>,
}

fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn check_file(path: &Path, expected: &str, gate: &impl Fn() -> Result<()>) -> Result<()> {
    if w12_copy::file_hash(path, gate)? != expected {
        return Err(ec::RESTORE_CONFLICT);
    }
    gate()
}

fn source(
    s: &SignedIn,
    backup: &str,
    pass: &str,
    g: &OperationGuard,
) -> Result<(Connection, Receipt)> {
    let path = s.vault.path(backup, true)?;
    let (member, raw): (String, Vec<u8>) =
        s.db.query_row(
            "SELECT member_id,source_manifest FROM events
         WHERE action='member.sport-backup' AND source_account_id=?
         AND json_extract(CAST(source_manifest AS TEXT),'$.backup')=?
         GROUP BY source_account_id HAVING count(*)=1",
            params![s.identity.account_id, backup],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .storage()?;
    let r: Receipt = serde_json::from_slice(&raw).storage()?;
    if r.account != s.identity.account_id
        || r.backup != backup
        || r.member != member
        || !is_id(&member)
        || r.binding
            .as_ref()
            .is_some_and(|b| !b.matches(&r.account, None, backup) || b.scope() != r.scope)
    {
        return Err(ec::RESTORE_CONFLICT);
    }
    check_file(&path, &r.file, &|| g.check())?;
    let db = s
        .vault
        .sport_archive_source(&path, pass, &member, r.binding.as_ref(), g)?
        .ok_or(ec::RESTORE_SCHEMA_UNSUPPORTED)?;
    check_file(&path, &r.file, &|| g.check())?;
    Ok((db, r))
}

impl Accounts {
    pub(crate) fn interrupt_sport_member() {
        STOP.set(Some(Stop::Return))
    }
    pub(crate) fn exit_sport_member(phase: Stop) {
        STOP.set(Some(phase))
    }
    pub(super) fn sport_bound(&mut self, token: &str, backup: &str) -> Result<bool> {
        let s = self.menu(token)?;
        if !s.vault.sport_fixture_enabled() {
            return Ok(false);
        }
        s.db.prepare(
            "SELECT 1 FROM events WHERE action='member.sport-backup' AND source_account_id=?
         AND json_extract(CAST(source_manifest AS TEXT),'$.backup')=?",
        )
        .storage()?
        .exists(params![s.identity.account_id, backup])
        .storage()
    }
    pub(super) fn verify_sport(&mut self, token: &str, backup: &str, pass: &str) -> Result<()> {
        let s = self.menu(token)?;
        let g = s.account_guard();
        source(s, backup, pass, &g)?;
        g.check()
    }
    pub(crate) fn sport_backup(
        &mut self,
        token: &str,
        scope: RequestedScope,
        pass: &str,
    ) -> Result<String> {
        let a = self.capture_member(token)?;
        if !self.current()?.sport_member_candidate(token)? {
            return Err(ec::RESTORE_SCHEMA_UNSUPPORTED);
        }
        let s = self.signed()?;
        let backup = id()?;
        s.vault.backups()?;
        let writer = staging::Writer::acquire(&s.vault)?;
        let stage = writer.stage(&backup, false)?;
        let (proof, binding) = Vault::sport_pack(
            s.vault.db(token)?,
            &a.member,
            &stage.path,
            pass,
            &a.account,
            &backup,
            false,
            Some(scope),
            &a.guard,
        )?;
        stage.sync()?;
        let r = Receipt {
            account: a.account.clone(),
            member: a.member.clone(),
            backup: backup.clone(),
            scope,
            file: hex(proof),
            binding,
        };
        check_file(&stage.path, &r.file, &|| a.check())?;
        let tx = immediate(&s.db)?;
        tx.execute(
            "INSERT INTO events(action,principal_id,member_id,source_account_id,source_manifest)
             VALUES('member.sport-backup',?,?,?,?)",
            params![
                a.actor,
                a.member,
                a.account,
                serde_json::to_vec(&r).storage()?
            ],
        )
        .storage()?;
        a.check()?;
        tx.commit().storage()?;
        check_file(&stage.path, &r.file, &|| a.check())?;
        stage.finish(&s.vault.path(&backup, true)?)?;
        drop(writer);
        self.revalidate_member(&a)?;
        // Match the ordinary entry point. The durable binding precedes publication.
        // A failure of the optional success audit cannot undo the published file.
        let receipt = (|| -> Result<()> {
            let signed = self.signed()?;
            let tx = immediate(&signed.db)?;
            audit(&tx, "member.backup", &a.actor, Some(&a.member), None)?;
            a.check()?;
            tx.commit().storage()
        })();
        if let Err(code) = receipt {
            crate::error::log_error(&crate::error::AppError::new(code));
        }
        a.check()?;
        Ok(backup)
    }
    pub(super) fn restore_sport(
        &mut self,
        token: &str,
        name: &str,
        label: &str,
        backup: &str,
        pass: &str,
        mode: RestoreMode,
    ) -> Result<Family> {
        let s = self.menu(token)?;
        let g = s.account_guard();
        names(name, label)?;
        let (src, r) = source(s, backup, pass, &g)?;
        if mode == RestoreMode::Full && r.scope != RequestedScope::Full {
            return Err(ec::RESTORE_CONFLICT);
        }
        let member = id()?;
        let key = format!("{}{}", id()?, id()?);
        let path = s.vault.path(&member, false)?;
        let writer = staging::Writer::acquire(&s.vault)?;
        let tx = immediate(&s.db)?;
        check_name(&tx, name, label, "")?;
        let mut stage = writer.stage(&member, true)?;
        if path.try_exists().storage()? {
            return Err(ec::PROFILE_EXISTS);
        }
        let proof = Vault::sport_restore(
            &src,
            &r.member,
            &stage.path,
            &key,
            &member,
            &s.identity.owner_principal_id,
            r.binding.as_ref(),
            mode,
            &g,
        )?;
        stage.sync()?;
        check_file(&s.vault.path(backup, true)?, &r.file, &|| g.check())?;
        let file = hex(proof);
        check_file(&stage.path, &file, &|| g.check())?;
        let principal = &s.identity.owner_principal_id;
        tx.execute(
            "INSERT INTO members(id,display_name,name_key,relationship_code,label,label_key,secret,creation_origin)
             VALUES(?,?,?,'unspecified',?,?,?,'restore')",
            params![member,name,name.to_lowercase(),label,label.to_lowercase(),key]).storage()?;
        audit(&tx, "member.created", principal, Some(&member), Some(1))?;
        tx.execute(
            "INSERT INTO events(action,principal_id,member_id,source_account_id,source_manifest)
             VALUES('member.sport-stage',?,?,?,?)",
            params![
                principal,
                member,
                r.account,
                serde_json::to_vec(&(backup, mode, file.as_str())).storage()?
            ],
        )
        .storage()?;
        g.check()?;
        checkpoint(Stop::BeforeCommit);
        tx.commit().storage()?;
        stage.registered();
        checkpoint(Stop::Registered);
        if STOP.get() == Some(Stop::Return) {
            STOP.set(None);
            return Err(ec::STORAGE_FAILED);
        }
        check_file(&stage.path, &file, &|| g.check())?;
        stage.finish(&path)?;
        checkpoint(Stop::Published);
        g.check()?;
        drop(writer);
        self.family()
    }
}

// Called under the existing writer lock. Never let a rejected bound stage
// fall through to the ordinary v11 reader, even after file substitution.
pub(crate) fn recover(
    vault: &Vault,
    db: &Connection,
    path: &Path,
    dest: &Path,
    key: &str,
    member: &str,
    gate: &impl Fn() -> Result<()>,
) -> Result<bool> {
    let mut stmt = db
        .prepare(
            "SELECT source_manifest FROM events WHERE action='member.sport-stage' AND member_id=?",
        )
        .storage()?;
    let mut rows = stmt.query([member]).storage()?;
    let Some(row) = rows.next().storage()? else {
        return Ok(false);
    };
    let raw = row.get::<_, Vec<u8>>(0).storage();
    let checked = || -> Result<()> {
        let raw = raw?;
        let (_, _, file): (String, RestoreMode, String) = serde_json::from_slice(&raw).storage()?;
        if rows.next().storage()?.is_some() {
            return Err(ec::RESTORE_CONFLICT);
        }
        check_file(path, &file, gate)?;
        vault
            .sport_family_source(path, key, member, true)?
            .ok_or(ec::RESTORE_SCHEMA_UNSUPPORTED)?;
        check_file(path, &file, gate)?;
        staging::publish(path, dest)
    };
    let _ = checked();
    gate()?;
    Ok(true)
}
