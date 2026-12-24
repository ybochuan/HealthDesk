//! E1b bridge between native Accounts and the local credential store.
//! Native only. No command returns a key; no network I/O while Accounts is held.
use super::{
    credentials::{self, CredentialScope, CredentialTarget, SecretsProvider, Status},
    installation,
    windows_credentials::WindowsCredentials,
};
use crate::{
    accounts::AccountNetworkAuthority, error_codes as ec, Accounts, OperationGuard, Result,
};
use rusqlite::Connection;
use zeroize::Zeroizing;

// Only this bridge can mint one, by revalidating BOTH captured authorities under Accounts.
// A sibling with an account DB and a hand-written member stamp cannot request a vault read.
pub(super) struct AnalysisActor<'a> {
    stamp: &'a super::grants::RequestStamp,
    deadline: std::time::Instant,
}
impl AnalysisActor<'_> {
    pub(super) fn stamp(&self) -> &super::grants::RequestStamp {
        self.stamp
    }
}

fn install_scope(
    db: &Connection,
    root: &std::path::Path,
    account: &str,
    service: u128,
    create: bool,
    guard: &OperationGuard,
) -> Result<Option<CredentialScope>> {
    guard.check()?;
    if service == 0 || !crate::is_id(account) {
        return Err(ec::INPUT_INVALID);
    }
    let account = u128::from_str_radix(account, 16).map_err(|_| ec::AI_AUTHORIZATION_CHANGED)?;
    if account == 0 {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let install = match installation::read(root)? {
        Some(id) => id,
        None => {
            // A missing device identity must not silently make existing handles invisible
            // or recreate an installation capable of mismatching prior permissions.
            if credentials::has_metadata(db)? {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            if !create {
                return Ok(None);
            }
            guard.check()?;
            installation::initialize(root)?
        }
    };
    guard.check()?;
    CredentialScope::new(install, account, service).map(Some)
}

impl Accounts {
    pub(crate) fn with_credential_scope<T>(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        create: bool,
        op: impl FnOnce(&mut Connection, Option<CredentialScope>, &OperationGuard) -> Result<T>,
    ) -> Result<T> {
        let root = self.network_root().to_owned();
        self.with_network_account(auth, |db, account, g| {
            let scope = install_scope(db, &root, account, service, create, g)?;
            op(db, scope, g)
        })
    }
    fn credential_status_with(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        target: &CredentialTarget,
        provider: &mut impl SecretsProvider,
    ) -> Result<Status> {
        self.with_credential_scope(auth, service, false, |db, scope, g| match scope {
            Some(scope) => credentials::status(db, &scope, target, provider, || g.check()),
            None => Ok(Status::default()),
        })
    }
    fn credential_save_with(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        target: &CredentialTarget,
        expected: u64,
        secret: Zeroizing<Vec<u8>>,
        provider: &mut impl SecretsProvider,
    ) -> Result<Status> {
        // Validate bounds before touching the installation marker; secret never leaves this native path.
        if secret.is_empty() || secret.len() > 2560 {
            return Err(ec::INPUT_INVALID);
        }
        self.with_credential_scope(auth, service, true, |db, scope, g| {
            let scope = scope.ok_or(ec::INTERNAL_UNAVAILABLE)?;
            credentials::save(db, &scope, target, expected, secret, provider, || g.check())
        })
    }
    fn credential_revoke_with(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        expected: u64,
        provider: &mut impl SecretsProvider,
    ) -> Result<Status> {
        self.with_credential_scope(auth, service, false, |db, scope, g| match scope {
            Some(scope) => credentials::revoke(db, &scope, expected, provider, || g.check()),
            None if expected == 0 => Ok(Status::default()),
            None => Err(ec::RECORD_REVISION_CONFLICT),
        })
    }
    fn credential_probe_actor(
        &mut self,
        auth: &AccountNetworkAuthority,
        stamp: &super::grants::RequestStamp,
    ) -> Result<()> {
        let super::grants::Authority::Account {
            policy_revision, ..
        } = stamp.binding.actor
        else {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        let (actor, limit) = self.network_account_binding(auth, policy_revision)?;
        if actor != stamp.binding.actor || std::time::Instant::now() >= limit {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
    fn credential_for_probe_with(
        &mut self,
        auth: &AccountNetworkAuthority,
        recipient: &crate::p4_ai_registry::ServiceTarget,
        stamp: &super::grants::RequestStamp,
        provider: &mut impl credentials::SendSecretsProvider,
        gate: impl Fn() -> Result<()>,
    ) -> Result<credentials::SendSecret> {
        gate()?;
        self.credential_probe_actor(auth, stamp)?;
        self.with_credential_scope(auth, stamp.binding.service, false, |db, scope, g| {
            let scope = scope.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
            credentials::for_probe(db, &scope, recipient, stamp, provider, || {
                g.check()?;
                gate()
            })
        })
    }
    /// Native send authority only, called after connection validation. The caller's live policy
    /// guard must be nonblocking and must not acquire Accounts recursively. Never hold Accounts
    /// while sending. Transport must still check live authority immediately before writing.
    pub(crate) fn network_credential_for_probe(
        &mut self,
        auth: &AccountNetworkAuthority,
        recipient: &crate::p4_ai_registry::ServiceTarget,
        stamp: &super::grants::RequestStamp,
        gate: impl Fn() -> Result<()>,
    ) -> Result<credentials::SendSecret> {
        self.credential_for_probe_with(auth, recipient, stamp, &mut WindowsCredentials, gate)
    }
    /// For the transport's final live authority: avoid a second OS read while checking
    /// the exact active slot/revision in the current account; never initializes a store.
    pub(crate) fn network_credential_probe_still_current(
        &mut self,
        auth: &AccountNetworkAuthority,
        recipient: &crate::p4_ai_registry::ServiceTarget,
        stamp: &super::grants::RequestStamp,
    ) -> Result<()> {
        self.credential_probe_actor(auth, stamp)?;
        self.with_credential_scope(auth, stamp.binding.service, false, |db, scope, g| {
            g.check()?;
            credentials::verify_probe_slot(
                db,
                &scope.ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
                recipient,
                stamp,
            )?;
            g.check()
        })
    }
    /// Account credential ownership is necessary but is not authority to send a member's facts.
    /// Require *both* captured, still-live native leases to name the identical member session.
    fn credential_analysis_actor<'a>(
        &mut self,
        auth: &AccountNetworkAuthority,
        member: &crate::MemberAuthority,
        stamp: &'a super::grants::RequestStamp,
    ) -> Result<AnalysisActor<'a>> {
        use super::grants::{Authority, Payload, Purpose};
        let Authority::Member {
            account,
            principal,
            generation,
            policy_revision,
            ..
        } = stamp.binding.actor
        else {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        if stamp.binding.purpose != Purpose::AiAnalysis || stamp.payload != Payload::ConfirmedFacts
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let (actual_member, ml) = self.network_member_binding(member, policy_revision)?;
        let (actual_account, al) = self.network_account_binding(auth, policy_revision)?;
        if actual_member != stamp.binding.actor
            || actual_account
                != (Authority::Account {
                    account,
                    principal,
                    generation,
                    policy_revision,
                })
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(AnalysisActor {
            stamp,
            deadline: ml.min(al),
        })
    }
    /// Called with only the Accounts lock held. The gate must not acquire Accounts.
    fn credential_for_analysis_with(
        &mut self,
        auth: &AccountNetworkAuthority,
        member: &crate::MemberAuthority,
        recipient: &crate::p4_ai_registry::ServiceTarget,
        stamp: &super::grants::RequestStamp,
        provider: &mut impl credentials::SendSecretsProvider,
        gate: impl Fn() -> Result<()>,
    ) -> Result<credentials::SendSecret> {
        gate()?;
        let actor = self.credential_analysis_actor(auth, member, stamp)?;
        let secret =
            self.with_credential_scope(auth, stamp.binding.service, false, |db, scope, g| {
                credentials::for_analysis(
                    db,
                    &scope.ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
                    recipient,
                    &actor,
                    provider,
                    || {
                        member.check()?;
                        g.check()?;
                        gate()
                    },
                )
            })?;
        self.credential_analysis_actor(auth, member, stamp)?;
        gate()?;
        Ok(secret)
    }
    pub(super) fn network_credential_for_analysis(
        &mut self,
        auth: &AccountNetworkAuthority,
        member: &crate::MemberAuthority,
        connected: super::transport::ConnectedAnalysisKey<'_>,
        gate: impl Fn() -> Result<()>,
    ) -> Result<credentials::SendSecret> {
        self.credential_for_analysis_with(
            auth,
            member,
            connected.recipient(),
            connected.stamp(),
            &mut WindowsCredentials,
            gate,
        )
    }
    pub(super) fn analysis_send_current(
        &mut self,
        auth: &AccountNetworkAuthority,
        member: &crate::MemberAuthority,
        recipient: &crate::p4_ai_registry::ServiceTarget,
        stamp: &super::grants::RequestStamp,
        slot_revision: u64,
    ) -> Result<std::time::Instant> {
        let actor = self.credential_analysis_actor(auth, member, stamp)?;
        self.with_credential_scope(auth, stamp.binding.service, false, |db, scope, g| {
            member.check()?;
            g.check()?;
            credentials::verify_analysis_slot(
                db,
                &scope.ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
                recipient,
                &actor,
                slot_revision,
            )?;
            member.check()?;
            g.check()
        })?;
        Ok(actor.deadline)
    }
    pub(crate) fn network_credential_status(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        target: &CredentialTarget,
    ) -> Result<Status> {
        self.credential_status_with(auth, service, target, &mut WindowsCredentials)
    }
    pub(crate) fn network_credential_save(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        target: &CredentialTarget,
        expected: u64,
        secret: Zeroizing<Vec<u8>>,
    ) -> Result<Status> {
        self.credential_save_with(
            auth,
            service,
            target,
            expected,
            secret,
            &mut WindowsCredentials,
        )
    }
    pub(crate) fn network_credential_revoke(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
        expected: u64,
    ) -> Result<Status> {
        self.credential_revoke_with(auth, service, expected, &mut WindowsCredentials)
    }
    pub(crate) fn network_credential_recover(
        &mut self,
        auth: &AccountNetworkAuthority,
        service: u128,
    ) -> Result<()> {
        self.with_credential_scope(auth, service, false, |db, scope, g| {
            if let Some(scope) = scope {
                credentials::recover(db, &scope, &mut WindowsCredentials, || g.check())?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Family, Storage};
    use std::{collections::BTreeMap, fs, path::PathBuf};

    const PASS: &str = "Synthetic P4 source owner!";
    const BACKUP: &str = "Synthetic P4 backup key!";
    const RESTORE: &str = "Synthetic P4 restored owner!";
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn fixture() -> Result<(Temp, Accounts, Family)> {
        let tmp =
            Temp(std::env::temp_dir().join(format!("hd-credential-account-{}", crate::id()?)));
        let mut accounts = Accounts::new(tmp.0.clone())?;
        let family = accounts.authenticate("Synthetic source", PASS, true)?;
        Ok((tmp, accounts, family))
    }
    #[derive(Default)]
    struct FakeStore(BTreeMap<String, Zeroizing<Vec<u8>>>);
    impl SecretsProvider for FakeStore {
        fn write(&mut self, handle: &str, secret: &[u8]) -> Result<()> {
            if self.0.contains_key(handle) {
                return Err(ec::OPERATION_CONFLICT);
            }
            self.0
                .insert(handle.to_owned(), Zeroizing::new(secret.to_vec()));
            Ok(())
        }
        fn delete(&mut self, handle: &str) -> Result<()> {
            self.0.remove(handle);
            Ok(())
        }
        fn contains(&mut self, handle: &str) -> Result<bool> {
            Ok(self.0.contains_key(handle))
        }
    }
    fn target() -> Result<CredentialTarget> {
        CredentialTarget::new(
            "https://synthetic.invalid",
            credentials::Protocol::ChatCompletions,
        )
    }
    fn secret() -> Zeroizing<Vec<u8>> {
        Zeroizing::new(b"fixture-secret-never-transmitted".to_vec())
    }

    #[test]
    fn account_credentials_are_shared_only_in_same_account_and_absent_after_family_restore(
    ) -> Result<()> {
        let (dir, mut accounts, source) = fixture()?;
        let target = target()?;
        let service = 17;
        let mut provider = FakeStore::default();
        let menu = accounts.capture_account(&source.token)?;
        let empty = accounts.credential_status_with(&menu, service, &target, &mut provider)?;
        assert!(!empty.has_key);
        assert_eq!(empty.revision, 0);
        assert!(!dir.0.join("network-installation-v1").exists());
        let saved =
            accounts.credential_save_with(&menu, service, &target, 0, secret(), &mut provider)?;
        assert!(saved.has_key);
        assert_eq!(saved.revision, 1);
        assert!(dir.0.join("network-installation-v1").exists());
        assert_eq!(provider.0.len(), 1);
        // The account SQLCipher connection has metadata, not raw Key; the actual backup
        // restore creates a fresh account and a fresh account.db rather than copying it.
        accounts.with_network_account(&menu, |db, _, _| {
            assert!(credentials::has_metadata(db)?);
            let needle = secret();
            // Both exact approved schema tables are queried as decoded SQL values.
            // Positive metadata demonstrates the assertion did not just scan encrypted bytes.
            let (origin, protocol, handle): (String, String, String) = db
                .query_row(
                    "SELECT origin,protocol,handle FROM main.p4_credential_slots",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .storage()?;
            assert_eq!(origin, "https://synthetic.invalid");
            assert_eq!(protocol, "chat");
            assert_eq!(handle.len(), 32);
            for table in ["p4_credential_slots", "p4_credential_gc"] {
                let mut statement = db
                    .prepare(&format!("SELECT * FROM main.{table}"))
                    .storage()?;
                let columns = statement.column_count();
                let mut rows = statement.query([]).storage()?;
                while let Some(row) = rows.next().storage()? {
                    for i in 0..columns {
                        use rusqlite::types::ValueRef::{Blob, Text};
                        if let Text(bytes) | Blob(bytes) = row.get_ref(i).storage()? {
                            assert!(!bytes.windows(needle.len()).any(|w| w == needle.as_slice()));
                        }
                    }
                }
            }
            Ok(())
        })?;
        let member = accounts.enter(&source.token, &source.self_member_id)?;
        assert!(accounts
            .credential_status_with(&menu, service, &target, &mut provider)
            .is_err());
        let current = accounts.capture_account(&member.token)?;
        assert!(
            accounts
                .credential_status_with(&current, service, &target, &mut provider)?
                .has_key
        );
        let menu_after = accounts.leave(&member.token)?;
        assert!(accounts
            .credential_status_with(&current, service, &target, &mut provider)
            .is_err());
        let pack = accounts.backup_family(
            &menu_after.token,
            vec![source.self_member_id.clone()],
            BACKUP,
        )?;
        let preview = accounts.preview_family_backup(&menu_after.token, &pack, BACKUP)?;
        let family = accounts.restore_family(
            &menu_after.token,
            &pack,
            BACKUP,
            "Synthetic restored",
            RESTORE,
            &preview.digest,
        )?;
        assert_ne!(family.account_id, source.account_id);
        let restored = accounts.authenticate("Synthetic restored", RESTORE, false)?;
        let restored_auth = accounts.capture_account(&restored.token)?;
        assert!(
            !accounts
                .credential_status_with(&restored_auth, service, &target, &mut provider)?
                .has_key
        );
        accounts.with_network_account(&restored_auth, |db, _, _| {
            assert!(!credentials::has_metadata(db)?);
            Ok(())
        })?;
        assert_eq!(provider.0.len(), 1);
        assert!(accounts
            .credential_status_with(&current, service, &target, &mut provider)
            .is_err());
        let original = accounts.authenticate("Synthetic source", PASS, false)?;
        let original_auth = accounts.capture_account(&original.token)?;
        assert!(
            accounts
                .credential_status_with(&original_auth, service, &target, &mut provider)?
                .has_key
        );
        let removed = accounts.credential_revoke_with(&original_auth, service, 1, &mut provider)?;
        assert!(!removed.has_key);
        assert_eq!(removed.revision, 2);
        assert!(provider.0.is_empty());
        Ok(())
    }
    #[test]
    fn native_credential_revision_change_invalidates_an_e1a_grant() -> Result<()> {
        use crate::network_policy::grants::{
            self, Binding, Payload, PolicySnapshot, Purpose, RequestStamp, Target,
        };
        use std::time::{Duration, Instant};
        let (dir, mut accounts, source) = fixture()?;
        let account = accounts.capture_account(&source.token)?;
        let target = target()?;
        let mut provider = FakeStore::default();
        let initial =
            accounts.credential_save_with(&account, 13, &target, 0, secret(), &mut provider)?;
        let (actor, deadline) = accounts.network_account_binding(&account, initial.revision)?;
        let now = Instant::now();
        let mut snapshot = PolicySnapshot::unconfigured(now);
        let mut binding = Binding {
            purpose: Purpose::AiModelTest,
            actor,
            installation: installation::read(&dir.0)?.ok_or(ec::STORAGE_FAILED)?,
            device_epoch: snapshot.pause.epoch(),
            service: 13,
            endpoint_revision: initial.revision,
            secret_revision: initial.revision,
            consent_revision: 1,
            target: Target::Service("https://synthetic.invalid".into()),
        };
        let request = RequestStamp {
            binding: binding.clone(),
            task_id: 1,
            request_digest: [17; 32],
            payload: Payload::SyntheticProbe,
            expires_at: now + Duration::from_secs(30),
        };
        snapshot.enabled = initial.has_key;
        snapshot.binding = Some(binding.clone());
        snapshot.confirmed = Some(request.clone());
        snapshot.authority_expires_at = Some(deadline);
        let grant = grants::decide(&snapshot, &request)?;
        grants::check_stamp(&grant, &snapshot)?;
        let next_target =
            CredentialTarget::new("https://changed.invalid", credentials::Protocol::Responses)?;
        let next = accounts.credential_save_with(
            &account,
            13,
            &next_target,
            initial.revision,
            secret(),
            &mut provider,
        )?;
        assert!(next.has_key && next.revision > initial.revision);
        assert!(
            !accounts
                .credential_status_with(&account, 13, &target, &mut provider)?
                .has_key
        );
        let (actor, expiry) = accounts.network_account_binding(&account, next.revision)?;
        binding.actor = actor;
        binding.endpoint_revision = next.revision;
        binding.secret_revision = next.revision;
        binding.target = Target::Service("https://changed.invalid".into());
        snapshot.now = Instant::now();
        snapshot.authority_expires_at = Some(expiry);
        snapshot.binding = Some(binding);
        // The prior preview is not replaced or silently re-confirmed.
        assert_eq!(
            grants::check_stamp(&grant, &snapshot),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(provider.0.len(), 1);
        Ok(())
    }
    #[test]
    fn missing_install_identity_cannot_renew_existing_credential() -> Result<()> {
        let (dir, mut accounts, source) = fixture()?;
        let auth = accounts.capture_account(&source.token)?;
        let target = target()?;
        let mut provider = FakeStore::default();
        accounts.credential_save_with(&auth, 22, &target, 0, secret(), &mut provider)?;
        // Only this synthetic marker is removed to simulate an interrupted/missing installation.
        fs::remove_file(dir.0.join("network-installation-v1")).storage()?;
        assert!(matches!(
            accounts.credential_status_with(&auth, 22, &target, &mut provider),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        assert!(matches!(
            accounts.credential_save_with(&auth, 22, &target, 1, secret(), &mut provider),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        assert!(!dir.0.join("network-installation-v1").exists());
        assert_eq!(provider.0.len(), 1);
        // Another account with no previous binding can legitimately initialize
        // its device marker; the original account must still fail closed.
        let second = accounts.authenticate("Second synthetic owner", PASS, true)?;
        let second_auth = accounts.capture_account(&second.token)?;
        accounts.credential_save_with(&second_auth, 22, &target, 0, secret(), &mut provider)?;
        let again = accounts.authenticate("Synthetic source", PASS, false)?;
        let again_auth = accounts.capture_account(&again.token)?;
        assert!(matches!(
            accounts.credential_status_with(&again_auth, 22, &target, &mut provider),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        assert!(matches!(
            accounts.credential_revoke_with(&again_auth, 22, 1, &mut provider),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        assert_eq!(provider.0.len(), 2);
        Ok(())
    }
    impl credentials::SendSecretsProvider for FakeStore {
        fn read_authorized(
            &mut self,
            permit: &credentials::ReadPermit<'_>,
        ) -> Result<Zeroizing<Vec<u8>>> {
            self.0
                .get(permit.handle())
                .map(|v| Zeroizing::new(v.as_slice().to_vec()))
                .ok_or(ec::STORAGE_FAILED)
        }
    }
    #[test]
    fn probe_release_requires_current_native_actor_and_metadata_gate_without_an_os_read(
    ) -> Result<()> {
        use crate::{
            network_policy::{
                endpoint::NetworkClass,
                grants::{self, Purpose, Target},
            },
            p4_ai_registry::{self, AuthKind, EndpointInput, CATALOG_VERSION},
        };
        let (dir, mut accounts, family) = fixture()?;
        let auth = accounts.capture_account(&family.token)?;
        let recipient = p4_ai_registry::configure_target(
            CATALOG_VERSION,
            "custom",
            credentials::Protocol::Responses,
            AuthKind::Bearer,
            EndpointInput::Custom {
                origin: "https://synthetic.invalid",
                prefix: "/tenant-a",
                class: NetworkClass::PublicHttps,
            },
        )?;
        let target = CredentialTarget::for_service(&recipient, 1)?;
        let mut store = FakeStore::default();
        accounts.credential_save_with(&auth, 3, &target, 0, secret(), &mut store)?;
        let (_, mut stamp) = grants::test_request(Purpose::AiModelTest);
        stamp.binding.actor = accounts.network_account_binding(&auth, 5)?.0;
        stamp.binding.service = 3;
        stamp.binding.installation = installation::read(&dir.0)?.ok_or(ec::STORAGE_FAILED)?;
        stamp.binding.secret_revision = 1;
        stamp.binding.endpoint_revision = 1;
        stamp.binding.target = Target::Service(recipient.origin().into());
        stamp.request_digest = recipient.synthetic_probe("synthetic-model")?.digest();
        accounts.network_credential_probe_still_current(&auth, &recipient, &stamp)?;
        let mut altered = stamp.clone();
        if let grants::Authority::Account { principal, .. } = &mut altered.binding.actor {
            *principal ^= 1
        }
        assert!(accounts
            .credential_for_probe_with(&auth, &recipient, &altered, &mut store, || Ok(()))
            .is_err());
        let result =
            accounts.credential_for_probe_with(&auth, &recipient, &stamp, &mut store, || Ok(()))?;
        assert!(result.consume_for(&stamp, &recipient)?.as_slice() == secret().as_slice());
        let session = accounts.enter(&family.token, &family.self_member_id)?;
        assert!(accounts
            .network_credential_probe_still_current(&auth, &recipient, &stamp)
            .is_err());
        let new_auth = accounts.capture_account(&session.token)?;
        assert!(accounts
            .credential_for_probe_with(&new_auth, &recipient, &stamp, &mut store, || Ok(()))
            .is_err());
        stamp.binding.actor = accounts.network_account_binding(&new_auth, 5)?.0;
        accounts.credential_revoke_with(&new_auth, 3, 1, &mut store)?;
        assert!(accounts
            .network_credential_probe_still_current(&new_auth, &recipient, &stamp)
            .is_err());
        Ok(())
    }
    #[test]
    fn member_analysis_separates_probe_and_keyless_authority_and_rechecks_live_slot() -> Result<()>
    {
        use crate::{
            network_policy::{
                endpoint::NetworkClass,
                grants::{self, Payload, Purpose, Target},
            },
            p4_ai_registry::{self, AuthKind, EndpointInput, CATALOG_VERSION},
        };
        let (dir, mut a, family) = fixture()?;
        let target = |kind| {
            p4_ai_registry::configure_target(
                CATALOG_VERSION,
                "custom",
                credentials::Protocol::ChatCompletions,
                kind,
                EndpointInput::Custom {
                    origin: "http://127.0.0.1:18602",
                    prefix: "/v1",
                    class: NetworkClass::LoopbackHttp,
                },
            )
        };
        let keyed = target(AuthKind::Bearer)?;
        let keyless = target(AuthKind::NoKey)?;
        let menu = a.capture_account(&family.token)?;
        let mut store = FakeStore::default();
        a.credential_save_with(
            &menu,
            3,
            &CredentialTarget::for_service(&keyed, 1)?,
            0,
            secret(),
            &mut store,
        )?;
        let session = a.enter(&family.token, &family.self_member_id)?;
        let member = a.capture_member(&session.token)?;
        let account = a.capture_account(&session.token)?;
        let (_, mut stamp) = grants::test_request(Purpose::AiAnalysis);
        stamp.binding.actor = a.network_member_binding(&member, 5)?.0;
        stamp.binding.installation = installation::read(&dir.0)?.ok_or(ec::STORAGE_FAILED)?;
        stamp.binding.service = 3;
        stamp.binding.endpoint_revision = 1;
        stamp.binding.secret_revision = 1;
        stamp.binding.target = Target::Service(keyed.origin().into());
        assert!(a
            .analysis_send_current(&menu, &member, &keyed, &stamp, 1)
            .is_err());
        a.analysis_send_current(&account, &member, &keyed, &stamp, 1)?;
        assert!(a
            .analysis_send_current(&account, &member, &keyed, &stamp, 2)
            .is_err());
        assert!(a
            .credential_for_probe_with(&account, &keyed, &stamp, &mut store, || Ok(()))
            .is_err());
        let mut wrong = stamp.clone();
        wrong.payload = Payload::SyntheticProbe;
        wrong.binding.purpose = Purpose::AiModelTest;
        assert!(a
            .analysis_send_current(&account, &member, &keyed, &wrong, 1)
            .is_err());
        wrong = stamp.clone();
        if let grants::Authority::Member { member, .. } = &mut wrong.binding.actor {
            *member ^= 1
        };
        assert!(a
            .credential_for_analysis_with(&account, &member, &keyed, &wrong, &mut store, || Ok(()))
            .is_err());
        let one =
            a.credential_for_analysis_with(&account, &member, &keyed, &stamp, &mut store, || {
                Ok(())
            })?;
        wrong = stamp.clone();
        wrong.request_digest[0] ^= 1;
        assert!(one.consume_for(&wrong, &keyed).is_err());
        let one =
            a.credential_for_analysis_with(&account, &member, &keyed, &stamp, &mut store, || {
                Ok(())
            })?;
        assert!(one.consume_for(&stamp, &keyed)?.as_slice() == secret().as_slice());
        let mut zero = stamp.clone();
        zero.binding.secret_revision = 0;
        assert!(a
            .analysis_send_current(&account, &member, &keyless, &zero, 1)
            .is_err());
        a.credential_revoke_with(&account, 3, 1, &mut store)?;
        assert!(a
            .analysis_send_current(&account, &member, &keyed, &stamp, 1)
            .is_err());
        a.analysis_send_current(&account, &member, &keyless, &zero, 2)?;
        assert!(a
            .analysis_send_current(&account, &member, &keyless, &zero, 0)
            .is_err());
        assert!(a
            .credential_for_analysis_with(&account, &member, &keyless, &zero, &mut store, || Ok(()))
            .is_err());
        let menu = a.leave(&session.token)?;
        let next = a.enter(&menu.token, &family.self_member_id)?;
        let new_account = a.capture_account(&next.token)?;
        assert!(a
            .analysis_send_current(&new_account, &member, &keyless, &zero, 2)
            .is_err());
        Ok(())
    }
}
