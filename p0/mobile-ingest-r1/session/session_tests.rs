use super::*;
use ledger::Boundary;
use serde_json::{json, Value};
use tempfile::TempDir;

const PASS: &str = "Synthetic-twin-vault-pass!";
struct World {
    accounts: Accounts,
    native: NativeLedger,
    profile_a: String,
    profile_b: String,
    session: Session,
    _vaults: TempDir,
    _ledger: TempDir,
}
impl World {
    fn new() -> Result<Self> {
        let vaults = tempfile::tempdir().storage()?;
        let store = tempfile::Builder::new()
            .prefix("hd-r1-fixture-")
            .tempdir()
            .storage()?;
        let mut accounts = Accounts::new(vaults.path().to_path_buf())?;
        let owner = accounts.authenticate("Synthetic R1 family", PASS, true)?;
        let a = owner.members[0].id.clone();
        let family =
            accounts.add_member(&owner.token, "Synthetic second member", "otherRole", "", "")?;
        let b = family
            .members
            .iter()
            .find(|m| m.id != a)
            .unwrap()
            .id
            .clone();
        let session = accounts.enter(&family.token, &a)?;
        let native = NativeLedger::new(store.path(), a.clone(), b.clone())?;
        Ok(Self {
            accounts,
            native,
            profile_a: a,
            profile_b: b,
            session,
            _vaults: vaults,
            _ledger: store,
        })
    }
    fn binding(&mut self) -> Result<Binding> {
        self.native.bind(&mut self.accounts, &self.session.token)
    }
    fn ticket(&mut self, binding: &Binding) -> Result<ledger::Ticket> {
        let job = self.native.begin(&mut self.accounts, binding)?;
        let ready = job.read(std::io::Cursor::new(batch().to_string()), || false)?;
        self.native.finish(&mut self.accounts, binding, ready)
    }
    fn switch(&mut self, profile: String) -> Result<()> {
        let menu = self.accounts.leave(&self.session.token)?;
        self.session = self.accounts.enter(&menu.token, &profile)?;
        Ok(())
    }
}
fn batch() -> Value {
    let fixtures: Value = serde_json::from_str(include_str!(
        "../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap();
    fixtures[0]["batch"].clone()
}

#[test]
fn delivery_follows_actual_two_member_switch_and_preserves_manually_entered_records() -> Result<()>
{
    let mut w = World::new()?;
    let mark = Entry {
        id: id()?,
        kind: "weight".into(),
        date: "2026-02-12".into(),
        time: "08:00".into(),
        zone: "Asia/Shanghai".into(),
        offset: 480,
        values: vec!["61.00".into()],
        context: "".into(),
        note: "Synthetic manual".into(),
        source: None,
    };
    w.accounts.current()?.add(&w.session.token, mark.clone())?;
    assert!(matches!(
        w.native.bind(&mut w.accounts, "unknown"),
        Err("locked")
    ));
    let a = w.binding()?;
    let job = w.native.begin(&mut w.accounts, &a)?;
    let work =
        std::thread::spawn(move || job.read(std::io::Cursor::new(batch().to_string()), || false));
    w.switch(w.profile_b.clone())?;
    let ready = work.join().unwrap()?;
    assert!(matches!(
        w.native.finish(&mut w.accounts, &a, ready),
        Err("locked")
    ));
    let b = w.binding()?;
    let t = w.ticket(&b)?;
    let o = w.native.confirm(&mut w.accounts, &b, t, |_, _| Ok(()))?;
    assert_eq!(o.receipt["items"], json!(["inserted"]));
    assert!(w
        .accounts
        .current()?
        .refresh(&w.session.token)?
        .entries
        .is_empty());
    w.switch(w.profile_a.clone())?;
    let a = w.binding()?;
    assert_eq!(w.native.runtime.counts(&a.lease)?, (0, 0, 0));
    assert_eq!(
        w.accounts.current()?.refresh(&w.session.token)?.entries,
        vec![mark]
    );
    Ok(())
}
#[test]
fn lock_then_resume_real_profile_rejects_old_preview_and_opaque_token() -> Result<()> {
    let mut w = World::new()?;
    let a = w.binding()?;
    let t = w.ticket(&a)?;
    assert_eq!(
        w.native.review(&mut w.accounts, &a, &t)?.projections[0]["kilograms"],
        "60.125"
    );
    assert_eq!(w.native.review(&mut w.accounts, &a, &t)?.batch, &batch());
    w.accounts.lock_current();
    assert!(matches!(
        w.native.review(&mut w.accounts, &a, &t),
        Err("locked")
    ));
    assert!(w
        .accounts
        .resume_locked("wrong-password-for-fixture")
        .is_err());
    w.session = w.accounts.resume_locked(PASS)?;
    assert_ne!(w.session.token, a.token);
    let fresh = w.binding()?;
    assert!(matches!(
        w.native.confirm(&mut w.accounts, &fresh, t, |_, _| Ok(())),
        Err("invalid_preview")
    ));
    assert_eq!(w.native.runtime.counts(&fresh.lease)?, (0, 0, 0));
    Ok(())
}
#[test]
fn preview_and_confirm_never_touch_either_native_idle_clock() -> Result<()> {
    let mut w = World::new()?;
    let a = w.binding()?;
    let account_before = accounts::r1_clock::last(&w.accounts)?;
    let vault_before = w.accounts.current()?.active.as_ref().unwrap().last;
    let t = w.ticket(&a)?;
    let _ = w.native.review(&mut w.accounts, &a, &t)?;
    let _ = w.native.confirm(&mut w.accounts, &a, t, |_, _| Ok(()))?;
    assert_eq!(accounts::r1_clock::last(&w.accounts)?, account_before);
    assert_eq!(
        w.accounts.current()?.active.as_ref().unwrap().last,
        vault_before
    );
    Ok(())
}
#[test]
fn either_account_or_vault_expiry_before_commit_rolls_back() -> Result<()> {
    for account in [true, false] {
        let mut w = World::new()?;
        let a = w.binding()?;
        let t = w.ticket(&a)?;
        let result = w.native.confirm(&mut w.accounts, &a, t, |point, accounts| {
            if point == Boundary::BeforeCommit {
                let old = Instant::now() - Duration::from_secs(901);
                if account {
                    accounts::r1_clock::set(accounts, old)?;
                } else {
                    accounts.current()?.active.as_mut().unwrap().last = old;
                }
            }
            Ok(())
        });
        assert!(matches!(result, Err("locked")));
        assert_eq!(w.accounts.is_locked_profile(), account);
        let session = if account {
            w.accounts.resume_locked(PASS)?
        } else {
            let menu = w
                .accounts
                .authenticate("Synthetic R1 family", PASS, false)?;
            w.accounts.enter(&menu.token, &w.profile_a)?
        };
        let current = w.native.bind(&mut w.accounts, &session.token)?;
        assert_eq!(w.native.runtime.counts(&current.lease)?, (0, 0, 0));
    }
    Ok(())
}
#[test]
fn real_signout_after_commit_suppresses_result_without_erasing_receipt() -> Result<()> {
    let mut w = World::new()?;
    let a = w.binding()?;
    let t = w.ticket(&a)?;
    let result = w.native.confirm(&mut w.accounts, &a, t, |point, accounts| {
        if point == Boundary::AfterCommit {
            accounts.logout();
        }
        Ok(())
    });
    assert!(matches!(result, Err("locked")));
    let menu = w
        .accounts
        .authenticate("Synthetic R1 family", PASS, false)?;
    w.session = w.accounts.enter(&menu.token, &w.profile_a)?;
    let fresh = w.binding()?;
    let t = w.ticket(&fresh)?;
    assert!(
        w.native
            .confirm(&mut w.accounts, &fresh, t, |_, _| Ok(()))?
            .replayed
    );
    Ok(())
}
#[test]
fn failed_native_login_and_menu_only_state_never_authorize_ingest() -> Result<()> {
    let mut w = World::new()?;
    let a = w.binding()?;
    let job = w.native.begin(&mut w.accounts, &a)?;
    let ready = job.read(std::io::Cursor::new(batch().to_string()), || false)?;
    assert!(w
        .accounts
        .authenticate("Synthetic R1 family", "wrong-password-for-fixture", false)
        .is_err());
    assert!(matches!(
        w.native.finish(&mut w.accounts, &a, ready),
        Err("locked")
    ));
    let menu = w
        .accounts
        .authenticate("Synthetic R1 family", PASS, false)?;
    assert!(matches!(
        w.native.bind(&mut w.accounts, &menu.token),
        Err("locked")
    ));
    Ok(())
}

#[test]
fn fixture_reopen_restores_original_members_receipt_independent_of_input_order() -> Result<()> {
    let mut w = World::new()?;
    let binding = w.binding()?;
    let ticket = w.ticket(&binding)?;
    let first = w
        .native
        .confirm(&mut w.accounts, &binding, ticket, |_, _| Ok(()))?;
    w.native = NativeLedger::new(w._ledger.path(), w.profile_b.clone(), w.profile_a.clone())?;
    let binding = w.binding()?;
    let ticket = w.ticket(&binding)?;
    let replay = w
        .native
        .confirm(&mut w.accounts, &binding, ticket, |_, _| Ok(()))?;
    assert!(replay.replayed);
    assert_eq!(replay.receipt, first.receipt);
    Ok(())
}

#[test]
fn native_fixture_does_not_adopt_an_unbound_legacy_ledger() -> Result<()> {
    let w = World::new()?;
    let legacy = tempfile::Builder::new()
        .prefix("hd-r1-fixture-")
        .tempdir()
        .storage()?;
    {
        let mut old = Runtime::open_fixture(legacy.path())?;
        let lease = old.enter(Member::A);
        let ticket = old.preview(&lease, std::io::Cursor::new(batch().to_string()), || false)?;
        old.confirm(&lease, ticket)?;
    }
    assert!(matches!(
        NativeLedger::new(legacy.path(), w.profile_a.clone(), w.profile_b.clone()),
        Err("invalid_fixture")
    ));
    Ok(())
}

#[test]
fn existing_ticket_survives_elapsed_binding_age_with_active_native_session() -> Result<()> {
    let mut w = World::new()?;
    let binding = w.binding()?;
    let ticket = w.ticket(&binding)?;
    // Many minutes have passed since binding. Foreground interaction refreshed
    // the actual account and vault clocks; ingestion must not refresh them.
    w.native.runtime.gate.last = Instant::now() - Duration::from_secs(901);
    w.accounts.touch(&w.session.token)?;
    let account_before = accounts::r1_clock::last(&w.accounts)?;
    let vault_before = w.accounts.current()?.active.as_ref().unwrap().last;
    w.native.review(&mut w.accounts, &binding, &ticket)?;
    let result = w
        .native
        .confirm(&mut w.accounts, &binding, ticket, |_, _| Ok(()))?;
    assert_eq!(result.receipt["items"], json!(["inserted"]));
    assert_eq!(accounts::r1_clock::last(&w.accounts)?, account_before);
    assert_eq!(
        w.accounts.current()?.active.as_ref().unwrap().last,
        vault_before
    );
    Ok(())
}

#[test]
fn fixture_profile_binding_rejects_changed_profile_set_without_losing_original() -> Result<()> {
    let mut w = World::new()?;
    let binding = w.binding()?;
    let ticket = w.ticket(&binding)?;
    let original = w
        .native
        .confirm(&mut w.accounts, &binding, ticket, |_, _| Ok(()))?;
    assert!(matches!(
        NativeLedger::new(
            w._ledger.path(),
            w.profile_a.clone(),
            "unrelated-synthetic-profile".into()
        ),
        Err("invalid_fixture")
    ));
    w.native = NativeLedger::new(w._ledger.path(), w.profile_a.clone(), w.profile_b.clone())?;
    let binding = w.binding()?;
    let ticket = w.ticket(&binding)?;
    let replay = w
        .native
        .confirm(&mut w.accounts, &binding, ticket, |_, _| Ok(()))?;
    assert!(replay.replayed);
    assert_eq!(replay.receipt, original.receipt);
    Ok(())
}
