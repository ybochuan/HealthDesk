// Fixture-only clock access, compiling as a child of the copied Accounts module.
use super::*;
pub(crate) fn last(accounts: &Accounts) -> Result<Instant> {
    accounts.signed.as_ref().map(|s| s.last).ok_or("locked")
}
pub(crate) fn set(accounts: &mut Accounts, last: Instant) -> Result<()> {
    accounts.signed.as_mut().ok_or("locked")?.last = last;
    Ok(())
}
