//! P4 E1b: native-only network actors. No IPC, secrets, transport or private grants.
//! An actor is borrowed at issuance and checked again before dispatch/publication.
//! Never hold Accounts (or its database connection) while waiting for networking.
use super::*;
use crate::network_policy::grants::Authority;

pub(crate) struct AccountNetworkAuthority(AccountOrigin);

enum AccountOrigin {
    Menu {
        account: String,
        principal: String,
        token: String,
        guard: OperationGuard,
    },
    Member(MemberAuthority),
}

impl AccountNetworkAuthority {
    fn parts(&self) -> (&str, &str, &OperationGuard) {
        match &self.0 {
            AccountOrigin::Menu {
                account,
                principal,
                guard,
                ..
            } => (account, principal, guard),
            AccountOrigin::Member(m) => (&m.account, &m.actor, &m.guard),
        }
    }
}

fn numeric_id(s: &str) -> Result<u128> {
    if !is_id(s) {
        return Err(ec::SESSION_LOCKED);
    }
    u128::from_str_radix(s, 16)
        .ok()
        .filter(|n| *n != 0)
        .ok_or(ec::SESSION_LOCKED)
}

impl Accounts {
    pub(crate) fn network_root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn capture_account(&mut self, token: &str) -> Result<AccountNetworkAuthority> {
        let s = self.signed()?;
        let origin = if s.member.is_none() {
            if s.menu.as_deref() != Some(token) {
                return Err(ec::SESSION_LOCKED);
            }
            let guard = s.account_guard();
            guard.check()?;
            AccountOrigin::Menu {
                account: s.identity.account_id.clone(),
                principal: s.identity.owner_principal_id.clone(),
                token: token.to_owned(),
                guard,
            }
        } else {
            // Do not substitute an account-wide lease for a member lease: changing
            // profiles must retire even an account-scoped model probe or secret read.
            AccountOrigin::Member(self.capture_member(token)?)
        };
        Ok(AccountNetworkAuthority(origin))
    }

    pub(crate) fn revalidate_account(&mut self, authority: &AccountNetworkAuthority) -> Result<()> {
        match &authority.0 {
            AccountOrigin::Member(m) => self.revalidate_member(m),
            AccountOrigin::Menu {
                account,
                principal,
                token,
                guard,
            } => {
                let s = self.menu(token)?;
                if s.member.is_some()
                    || *account != s.identity.account_id
                    || *principal != s.identity.owner_principal_id
                {
                    return Err(ec::SESSION_LOCKED);
                }
                guard.check()
            }
        }
    }

    /// policy_revision must be supplied by the trusted native policy owner, never IPC.
    pub(crate) fn network_account_binding(
        &mut self,
        authority: &AccountNetworkAuthority,
        policy_revision: u64,
    ) -> Result<(Authority, Instant)> {
        self.revalidate_account(authority)?;
        let (account, principal, guard) = authority.parts();
        let (generation, deadline) = guard.network_stamp()?;
        Ok((
            Authority::Account {
                account: numeric_id(account)?,
                principal: numeric_id(principal)?,
                generation,
                policy_revision,
            },
            deadline,
        ))
    }

    pub(crate) fn network_member_binding(
        &mut self,
        authority: &MemberAuthority,
        policy_revision: u64,
    ) -> Result<(Authority, Instant)> {
        self.revalidate_member(authority)?;
        let (generation, deadline) = authority.guard.network_stamp()?;
        Ok((
            Authority::Member {
                account: numeric_id(&authority.account)?,
                principal: numeric_id(&authority.actor)?,
                member: numeric_id(&authority.member)?,
                generation,
                policy_revision,
            },
            deadline,
        ))
    }

    /// Local credential-store operation only. A writer must check the supplied
    /// guard immediately before transaction commit. The second authority check
    /// withholds late successes/errors but does not undo an already lawful commit.
    pub(crate) fn with_network_account<T>(
        &mut self,
        authority: &AccountNetworkAuthority,
        operation: impl FnOnce(&mut Connection, &str, &OperationGuard) -> Result<T>,
    ) -> Result<T> {
        self.revalidate_account(authority)?;
        let (account, _, guard) = authority.parts();
        let s = self.signed()?;
        guard.check()?;
        let value = operation(&mut s.db, account, guard);
        self.revalidate_account(authority)?;
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PASS: &str = "Synthetic network owner!";
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn fixture() -> Result<(Temp, Accounts, Family)> {
        let tmp = Temp(std::env::temp_dir().join(format!("healthdesk-e1b-account-{}", id()?)));
        let mut a = Accounts::new(tmp.0.clone())?;
        let f = a.authenticate("Network family", PASS, true)?;
        Ok((tmp, a, f))
    }
    #[test]
    fn real_menu_renewal_member_switch_and_login_retire_every_prior_lease() -> Result<()> {
        let (_temp, mut a, f) = fixture()?;
        let before = a.signed.as_ref().unwrap().last;
        let menu = a.capture_account(&f.token)?;
        assert!(a.capture_member(&f.token).is_err());
        assert!(a.capture_account("not-a-ticket").is_err());
        let (first, expiry) = a.network_account_binding(&menu, 4)?;
        assert_eq!(expiry, before + IDLE_LIMIT);
        assert_eq!(a.signed.as_ref().unwrap().last, before);
        let fresh = a.add_member(&f.token, "Child", "child", "", "")?;
        assert!(a.network_account_binding(&menu, 4).is_err());
        let menu2 = a.capture_account(&fresh.token)?;
        assert!(first != a.network_account_binding(&menu2, 4)?.0);
        let child = fresh.members[1].id.clone();
        let s = a.enter(&fresh.token, &fresh.self_member_id)?;
        assert!(a.revalidate_account(&menu2).is_err());
        let mine = a.capture_member(&s.token)?;
        let account = a.capture_account(&s.token)?;
        let (member_binding, _) = a.network_member_binding(&mine, 4)?;
        let (account_binding, _) = a.network_account_binding(&account, 4)?;
        assert!(matches!((&member_binding,&account_binding),
            (Authority::Member{account:a,principal:p,member,generation:g,..},
             Authority::Account{account:b,principal:q,generation:h,..})
            if a==b && p==q && g==h && *member==numeric_id(&fresh.self_member_id).unwrap()));
        let m = a.leave(&s.token)?;
        let s2 = a.enter(&m.token, &child)?;
        assert!(a.revalidate_account(&account).is_err());
        assert!(a.network_member_binding(&mine, 4).is_err());
        let account2 = a.capture_account(&s2.token)?;
        assert!(account_binding != a.network_account_binding(&account2, 4)?.0);
        let same = a.authenticate("Network family", PASS, false)?;
        assert!(a.revalidate_account(&account2).is_err());
        let same = a.capture_account(&same.token)?;
        assert!(first != a.network_account_binding(&same, 4)?.0);
        let second = a.authenticate("Other network family", PASS, true)?;
        let other = a.capture_account(&second.token)?;
        assert!(a
            .with_network_account(&same, |_, _, _| -> Result<()> {
                panic!("stale DB callback")
            })
            .is_err());
        a.with_network_account(&other, |db, account, _| {
            let selected: String = db
                .query_row("SELECT account_id FROM account_meta", [], |r| r.get(0))
                .storage()?;
            assert_eq!(selected, account);
            assert_eq!(account, second.account_id);
            Ok(())
        })
    }
    #[test]
    fn e1a_grants_cannot_cross_reentry_of_the_same_member() -> Result<()> {
        use crate::network_policy::grants::{check_stamp, decide, test_request_for, Purpose};
        let (_tmp, mut a, f) = fixture()?;
        let session = a.enter(&f.token, &f.self_member_id)?;
        let mut cases = Vec::new();
        for (purpose, task) in [(Purpose::AiModelTest, 8), (Purpose::AiAnalysis, 9)] {
            let (mut snapshot, mut request) = test_request_for(purpose, task);
            let (actor, deadline) = if purpose == Purpose::AiModelTest {
                let captured = a.capture_account(&session.token)?;
                a.network_account_binding(&captured, 4)?
            } else {
                let captured = a.capture_member(&session.token)?;
                a.network_member_binding(&captured, 4)?
            };
            request.binding.actor = actor;
            snapshot.binding = Some(request.binding.clone());
            snapshot.confirmed = Some(request.clone());
            snapshot.authority_expires_at = Some(deadline);
            let grant = decide(&snapshot, &request)?;
            check_stamp(&grant, &snapshot)?;
            cases.push((purpose, snapshot, grant));
        }
        let f = a.leave(&session.token)?;
        let fresh = a.enter(&f.token, &f.self_member_id)?;
        for (purpose, mut snapshot, grant) in cases {
            let (actor, deadline) = if purpose == Purpose::AiModelTest {
                let captured = a.capture_account(&fresh.token)?;
                a.network_account_binding(&captured, 4)?
            } else {
                let captured = a.capture_member(&fresh.token)?;
                a.network_member_binding(&captured, 4)?
            };
            snapshot.binding.as_mut().unwrap().actor = actor;
            snapshot.authority_expires_at = Some(deadline);
            snapshot.now = Instant::now();
            assert_eq!(
                check_stamp(&grant, &snapshot),
                Err(ec::AI_AUTHORIZATION_CHANGED)
            );
        }
        Ok(())
    }
    #[test]
    fn captured_member_lease_is_frozen_and_never_refreshes_either_idle_clock() -> Result<()> {
        let (_t, mut a, f) = fixture()?;
        let s = a.enter(&f.token, &f.self_member_id)?;
        let before = Instant::now() - Duration::from_secs(800);
        let active = a.signed.as_mut().unwrap();
        active.last = before;
        active.vault.active.as_mut().unwrap().last = before;
        let owner = a.capture_account(&s.token)?;
        let member = a.capture_member(&s.token)?;
        assert_eq!(a.network_account_binding(&owner, 8)?.1, before + IDLE_LIMIT);
        assert_eq!(a.network_member_binding(&member, 8)?.1, before + IDLE_LIMIT);
        assert_eq!(a.signed.as_ref().unwrap().last, before);
        assert_eq!(
            a.signed
                .as_ref()
                .unwrap()
                .vault
                .active
                .as_ref()
                .unwrap()
                .last,
            before
        );
        a.touch(&s.token)?;
        assert_eq!(a.network_account_binding(&owner, 8)?.1, before + IDLE_LIMIT);
        a.signed.as_mut().unwrap().last -= Duration::from_secs(901);
        assert!(a.network_member_binding(&member, 8).is_err());
        let resumed = a.resume_locked(PASS)?;
        assert!(a.revalidate_account(&owner).is_err());
        assert!(a.capture_account(&resumed.token).is_ok());
        Ok(())
    }
    #[test]
    fn asynchronous_os_barrier_checks_before_commit_and_before_return() -> Result<()> {
        let (_t, mut a, f) = fixture()?;
        let barrier = a.barrier.clone();
        let menu = a.capture_account(&f.token)?;
        let failed = a.with_network_account(&menu, |db, _, guard| {
            let tx = db.transaction().storage()?;
            tx.execute_batch("CREATE TABLE not_published(x)")
                .storage()?;
            barrier.invalidate();
            guard.check()?;
            tx.commit().storage()
        });
        assert_eq!(failed, Err(ec::SESSION_LOCKED));
        let m = a.authenticate("Network family", PASS, false)?;
        let menu = a.capture_account(&m.token)?;
        let late = a.with_network_account(&menu, |db, _, _| {
            let n: u32 = db
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE name='not_published'",
                    [],
                    |r| r.get(0),
                )
                .storage()?;
            assert_eq!(n, 0);
            barrier.invalidate();
            Ok(42)
        });
        assert_eq!(late, Err(ec::SESSION_LOCKED));
        Ok(())
    }
    #[test]
    fn restored_family_has_fresh_account_principal_and_no_old_authority() -> Result<()> {
        let (_t, mut a, f) = fixture()?;
        let former = a.capture_account(&f.token)?;
        let (old, _) = a.network_account_binding(&former, 1)?;
        let key = "Synthetic backup secret!";
        let target = "Synthetic restored secret!";
        let pack = a.backup_family(&f.token, vec![f.self_member_id.clone()], key)?;
        let summary = a.preview_family_backup(&f.token, &pack, key)?;
        a.restore_family(
            &f.token,
            &pack,
            key,
            "Restored network family",
            target,
            &summary.digest,
        )?;
        let fresh = a.authenticate("Restored network family", target, false)?;
        assert!(a.revalidate_account(&former).is_err());
        let new = a.capture_account(&fresh.token)?;
        let (new, _) = a.network_account_binding(&new, 1)?;
        assert!(
            matches!((old,new),(Authority::Account{account:a,principal:p,generation:g,..},
            Authority::Account{account:b,principal:q,generation:h,..}) if a!=b && p!=q && g!=h)
        );
        Ok(())
    }
}
