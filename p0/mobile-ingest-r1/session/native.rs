//! Included as a test-only child of an isolated copy of the real native library.
use super::*;
#[path = "../../../p0/mobile-ingest-r1/src/contract.rs"]
mod contract;
// The imported R1 module has other assertions in its original standalone suite.
#[allow(dead_code)]
#[path = "../../../p0/mobile-ingest-r1/src/ledger.rs"]
mod ledger;
#[path = "r1_session_tests.rs"]
mod session_tests;

use ledger::{Boundary, Lease, Member, Outcome, Parsed, PreviewJob, Review, Runtime, Ticket};

struct Binding {
    token: String,
    profile: String,
    lease: Lease,
}
struct NativeLedger {
    runtime: Runtime,
    members: [String; 2],
    active_token: Option<String>,
}

/// Accounts::current performs the account timeout without touching either idle clock.
/// Look at the active Vault session without Vault::db/touch/refresh (all renew it).
fn active_profile<'a>(accounts: &'a mut Accounts, token: &str) -> Result<&'a str> {
    let vault = accounts.current()?;
    if vault
        .active
        .as_ref()
        .is_some_and(|a| a.last.elapsed() > Duration::from_secs(900))
    {
        vault.lock();
    }
    vault
        .active
        .as_ref()
        .filter(|a| a.token == token)
        .map(|a| a.profile.as_str())
        .ok_or("locked")
}

impl NativeLedger {
    fn new(path: &Path, a: String, b: String) -> Result<Self> {
        if a == b {
            return Err("invalid_fixture");
        }
        Ok(Self {
            runtime: Runtime::open_fixture(path)?,
            members: [a, b],
            active_token: None,
        })
    }
    /// The exact active native token represents the unlock generation. The fixture
    /// member mapping comes from the actual Accounts registry, never JSON.
    fn bind(&mut self, accounts: &mut Accounts, token: &str) -> Result<Binding> {
        let profile = active_profile(accounts, token)?.to_owned();
        let slot = if profile == self.members[0] {
            Member::A
        } else if profile == self.members[1] {
            Member::B
        } else {
            return Err("locked");
        };
        let lease = self.runtime.enter(slot);
        self.active_token = Some(token.to_owned());
        Ok(Binding {
            token: token.to_owned(),
            profile,
            lease,
        })
    }
    fn check_native(&mut self, accounts: &mut Accounts, binding: &Binding) -> Result<()> {
        if self.active_token.as_deref() != Some(binding.token.as_str()) {
            return Err("locked");
        }
        if Self::native_matches(accounts, binding).is_err() {
            self.invalidate();
            return Err("locked");
        }
        Ok(())
    }
    fn invalidate(&mut self) {
        self.active_token = None;
        self.runtime.revoke();
    }
    fn native_matches(accounts: &mut Accounts, binding: &Binding) -> Result<()> {
        match active_profile(accounts, &binding.token) {
            Ok(profile) if profile == binding.profile => Ok(()),
            _ => Err("locked"),
        }
    }
    fn begin(&mut self, accounts: &mut Accounts, binding: &Binding) -> Result<PreviewJob> {
        self.check_native(accounts, binding)?;
        self.runtime.begin(&binding.lease)
    }
    fn finish(
        &mut self,
        accounts: &mut Accounts,
        binding: &Binding,
        parsed: Parsed,
    ) -> Result<Ticket> {
        self.check_native(accounts, binding)?;
        let result = self.runtime.finish(parsed);
        self.check_native(accounts, binding)?;
        result
    }
    fn review(
        &mut self,
        accounts: &mut Accounts,
        binding: &Binding,
        ticket: &Ticket,
    ) -> Result<Review<'_>> {
        self.check_native(accounts, binding)?;
        self.runtime.review(&binding.lease, ticket)
    }
    fn confirm(
        &mut self,
        accounts: &mut Accounts,
        binding: &Binding,
        ticket: Ticket,
        mut checkpoint: impl FnMut(Boundary, &mut Accounts) -> Result<()>,
    ) -> Result<Outcome> {
        self.check_native(accounts, binding)?;
        let result = self
            .runtime
            .confirm_boundary(&binding.lease, ticket, |point, _| {
                checkpoint(point, accounts)?;
                Self::native_matches(accounts, binding)
            });
        // Also revalidate on failure paths and ordinary replays before any result escapes.
        self.check_native(accounts, binding)?;
        result
    }
}
