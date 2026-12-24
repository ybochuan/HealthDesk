//! Account-only service configuration. No health records, network, grants or credential reads.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        credentials::{self, CredentialScope, CredentialTarget, SecretsProvider, Status},
        endpoint::{FrozenRequest, NetworkClass, ProbeProtocol, ProbeStage},
        installation,
        windows_credentials::WindowsCredentials,
    },
    p4_ai_registry::{configure_target, AuthKind, EndpointInput, Region, ServiceTarget},
    Accounts, Result, Storage,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
use zeroize::Zeroizing;
const MAX_PROFILES: usize = 16;
const MAX_REVISION: u64 = (1 << 53) - 1; // exact JSON/JavaScript integers
const DDL: &str = "CREATE TABLE p4_ai_profiles(id TEXT PRIMARY KEY NOT NULL CHECK(length(id)=32 AND id NOT GLOB '*[^0-9a-f]*' AND id!='00000000000000000000000000000000'),account TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 9007199254740991),endpoint_revision INTEGER NOT NULL CHECK(endpoint_revision BETWEEN 1 AND revision),draft TEXT NOT NULL CHECK(length(CAST(draft AS BLOB)) BETWEEN 1 AND 4096)) STRICT";

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiProfileDraft {
    catalog_version: u32,
    preset_id: String,
    protocol: String,
    auth_kind: String,
    model_id: String,
    destination: Destination,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Destination {
    Preset {},
    Workspace {
        region: String,
        workspace: String,
    },
    Custom {
        origin: String,
        prefix: String,
        network_class: String,
    },
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProfile {
    id: String,
    revision: u64,
    endpoint_revision: u64,
    draft: AiProfileDraft,
    origin: String,
    path_prefix: String,
    key_revision: u64,
    has_key: bool,
    cleanup_pending: bool,
    needs_revoke: bool,
}
impl AiProfileDraft {
    fn target(&self) -> Result<ServiceTarget> {
        let invalid = ec::INPUT_INVALID;
        let protocol = match self.protocol.as_str() {
            "chatCompletions" => ProbeProtocol::ChatCompletions,
            "responses" => ProbeProtocol::Responses,
            "messages" => ProbeProtocol::Messages,
            _ => return Err(invalid),
        };
        let auth = match self.auth_kind.as_str() {
            "noKey" => AuthKind::NoKey,
            "bearer" => AuthKind::Bearer,
            "anthropicKey" => AuthKind::AnthropicKey,
            _ => return Err(invalid),
        };
        let input = match &self.destination {
            Destination::Preset {} => EndpointInput::Preset,
            Destination::Workspace { region, workspace } => EndpointInput::Workspace {
                region: match region.as_str() {
                    "beijing" => Region::Beijing,
                    "singapore" => Region::Singapore,
                    "tokyo" => Region::Tokyo,
                    "frankfurt" => Region::Frankfurt,
                    "virginia" => Region::Virginia,
                    "hongKong" => Region::HongKong,
                    _ => return Err(invalid),
                },
                workspace,
            },
            Destination::Custom {
                origin,
                prefix,
                network_class,
            } => {
                if origin.len() > 512 || prefix.len() > 512 || prefix.ends_with('/') {
                    return Err(invalid);
                }
                EndpointInput::Custom {
                    origin,
                    prefix,
                    class: match network_class.as_str() {
                        "publicHttps" => NetworkClass::PublicHttps,
                        "loopbackHttp" => NetworkClass::LoopbackHttp,
                        "loopbackHttps" => NetworkClass::LoopbackHttps,
                        _ => return Err(invalid),
                    },
                }
            }
        };
        let target =
            configure_target(self.catalog_version, &self.preset_id, protocol, auth, input)?;
        // Reuse the native model ID limit; this freezes only metadata, never sends.
        FrozenRequest::service_probe(&target, ProbeStage::Reachability, &self.model_id)?;
        Ok(target)
    }
}
fn service(id: &str) -> Result<u128> {
    if id.len() != 32
        || !id
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    {
        return Err(ec::INPUT_INVALID);
    }
    u128::from_str_radix(id, 16)
        .ok()
        .filter(|x| *x != 0)
        .ok_or(ec::INPUT_INVALID)
}
fn next(rev: u64) -> Result<u64> {
    if rev >= MAX_REVISION {
        Err(ec::RECORD_REVISION_CONFLICT)
    } else {
        Ok(rev + 1)
    }
}
fn schema(db: &Connection, account: &str, create: bool) -> Result<bool> {
    let owner: String = db
        .query_row(
            "SELECT account_id FROM main.account_meta WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .storage()?;
    if owner != account {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    let stored: Option<String> = db
        .query_row(
            "SELECT sql FROM main.sqlite_schema WHERE name='p4_ai_profiles' COLLATE NOCASE",
            [],
            |r| r.get(0),
        )
        .optional()
        .storage()?;
    let extras:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE tbl_name='p4_ai_profiles' COLLATE NOCASE AND (type='trigger' OR (type='index' AND sql IS NOT NULL))) OR EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE name='p4_ai_profiles' COLLATE NOCASE OR tbl_name='p4_ai_profiles' COLLATE NOCASE)",[],|r|r.get(0)).storage()?;
    if extras {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    match stored.as_deref() {
        Some(DDL) => {}
        None if create => db.execute_batch(DDL).storage()?,
        None => return Ok(false),
        Some(_) => return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED),
    }
    let bad:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM main.p4_ai_profiles WHERE account<>?1) OR EXISTS(SELECT 1 FROM main.p4_ai_profiles LIMIT 1 OFFSET 16)",[account],|r|r.get(0)).storage()?;
    if bad {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    Ok(true)
}
struct Stored {
    id: String,
    revision: u64,
    endpoint_revision: u64,
    draft: AiProfileDraft,
    target: ServiceTarget,
}
impl Stored {
    fn credential_target(&self) -> Result<Option<CredentialTarget>> {
        if self.target.auth_kind() == AuthKind::NoKey {
            Ok(None)
        } else {
            CredentialTarget::for_service(&self.target, self.endpoint_revision).map(Some)
        }
    }
    fn view(self, k: Status, needs_revoke: bool) -> Result<AiProfile> {
        if k.revision > MAX_REVISION {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
        Ok(AiProfile {
            id: self.id,
            revision: self.revision,
            endpoint_revision: self.endpoint_revision,
            draft: self.draft,
            origin: self.target.origin().into(),
            path_prefix: self.target.path_prefix().into(),
            key_revision: k.revision,
            has_key: k.has_key,
            cleanup_pending: k.cleanup_pending,
            needs_revoke,
        })
    }
}
fn get(db: &Connection, account: &str, id: &str) -> Result<Stored> {
    service(id)?;
    if !schema(db, account, false)? {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    let (revision,endpoint_revision,raw):(u64,u64,String)=db.query_row("SELECT revision,endpoint_revision,draft FROM main.p4_ai_profiles WHERE account=?1 AND id=?2 AND length(CAST(draft AS BLOB)) BETWEEN 1 AND 4096",params![account,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().storage()?.ok_or(ec::RECORD_REVISION_CONFLICT)?;
    if endpoint_revision == 0 || endpoint_revision > revision || revision > MAX_REVISION {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    let draft: AiProfileDraft =
        serde_json::from_str(&raw).map_err(|_| ec::ACCOUNT_SCHEMA_UNSUPPORTED)?;
    let target = draft.target().map_err(|_| ec::ACCOUNT_SCHEMA_UNSUPPORTED)?;
    Ok(Stored {
        id: id.to_owned(),
        revision,
        endpoint_revision,
        draft,
        target,
    })
}
fn expected(db: &Connection, account: &str, id: &str, revision: u64) -> Result<Stored> {
    let row = get(db, account, id)?;
    if row.revision != revision {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    Ok(row)
}
/// Called from a single snapshot or a writer transaction; no OS credential is inspected.
fn slot(
    db: &Connection,
    root: &Path,
    account: &str,
    id: &str,
    target: Option<&CredentialTarget>,
) -> Result<(Status, bool, bool)> {
    if !credentials::has_metadata(db)? {
        return Ok((Status::default(), false, false));
    }
    let install = installation::read(root)?.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
    let scope = CredentialScope::new(install, service(account)?, service(id)?)?;
    credentials::profile_slot(db, &scope, target)
}
fn view(db: &Connection, root: &Path, account: &str, row: Stored) -> Result<AiProfile> {
    let (k, _, needs_revoke) = slot(
        db,
        root,
        account,
        &row.id,
        row.credential_target()?.as_ref(),
    )?;
    row.view(k, needs_revoke)
}
fn key_fence(
    db: &Connection,
    account: &str,
    id: &str,
    revision: u64,
    scope: &CredentialScope,
    target: &CredentialTarget,
) -> Result<()> {
    let live = expected(db, account, id, revision)?;
    if live.credential_target()?.as_ref() != Some(target) {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    if credentials::profile_slot(db, scope, Some(target))?.2 {
        return Err(ec::OPERATION_CONFLICT);
    }
    Ok(())
}
/// Narrow native read model. Neither deserializable nor exposed over IPC.
pub(crate) struct ProbeProfile {
    pub target: ServiceTarget,
    pub model: String,
    pub revision: u64,
    pub endpoint_revision: u64,
    pub service: u128,
    pub installation: Option<u128>,
    pub key: Status,
    pub needs_revoke: bool,
    pub device_revision: u64,
    pub paused: bool,
}
impl Accounts {
    pub(crate) fn saved_probe_profile(
        &mut self,
        auth: &AccountNetworkAuthority,
        id: &str,
        rev: u64,
    ) -> Result<ProbeProfile> {
        let root = self.network_root().to_owned();
        self.with_network_account(auth, |db, account, guard| {
            let tx = db.transaction().storage()?;
            let row = expected(&tx, account, id, rev)?;
            let (key, _, needs_revoke) =
                slot(&tx, &root, account, id, row.credential_target()?.as_ref())?;
            let installation = installation::read(&root)?;
            let (device_revision, paused) =
                crate::p4_device_settings::probe_policy(&root, || guard.check())?;
            tx.commit().storage()?;
            Ok(ProbeProfile {
                target: row.target,
                model: row.draft.model_id,
                revision: row.revision,
                endpoint_revision: row.endpoint_revision,
                service: service(id)?,
                installation,
                key,
                needs_revoke,
                device_revision,
                paused,
            })
        })
    }
    pub fn p4_list_ai_profiles(&mut self, token: &str) -> Result<Vec<AiProfile>> {
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth, |db, account, g| {
            let tx = db.transaction().storage()?;
            if !schema(&tx, account, false)? {
                return Ok(vec![]);
            }
            let mut q = tx
                .prepare("SELECT id FROM main.p4_ai_profiles WHERE account=?1 ORDER BY id LIMIT 16")
                .storage()?;
            let ids = q
                .query_map([account], |r| r.get::<_, String>(0))
                .storage()?
                .collect::<rusqlite::Result<Vec<_>>>()
                .storage()?;
            drop(q);
            let mut out = vec![];
            for id in ids {
                g.check()?;
                out.push(view(&tx, &root, account, get(&tx, account, &id)?)?)
            }
            tx.commit().storage()?;
            Ok(out)
        })
    }
    pub fn p4_save_ai_profile(
        &mut self,
        token: &str,
        id: Option<String>,
        expected_revision: u64,
        draft: AiProfileDraft,
    ) -> Result<AiProfile> {
        let auth = self.capture_account(token)?;
        let target = draft.target()?;
        let raw = serde_json::to_string(&draft).map_err(|_| ec::INPUT_INVALID)?;
        if raw.len() > 4096 {
            return Err(ec::INPUT_INVALID);
        }
        let root = self.network_root().to_owned();
        self.with_network_account(&auth,|db,account,g|{
            let tx=db.transaction_with_behavior(TransactionBehavior::Immediate).storage()?;
            schema(&tx,account,true)?;
            let id=if let Some(id)=id{
                let old=expected(&tx,account,&id,expected_revision)?;
                let change=!old.target.same_recipient(&target);
                // Explicit revoke first: never transfer an old handle, even on an edit back
                // to the same recipient. Preserve the old profile on pending OS cleanup.
                if change && slot(&tx,&root,account,&id,None)?.1{return Err(ec::OPERATION_CONFLICT)}
                let endpoint=if change{next(old.endpoint_revision)?}else{old.endpoint_revision};
                let n=tx.execute("UPDATE main.p4_ai_profiles SET revision=?1,endpoint_revision=?2,draft=?3 WHERE account=?4 AND id=?5 AND revision=?6",params![next(old.revision)?,endpoint,raw,account,id,expected_revision]).storage()?;
                if n!=1{return Err(ec::RECORD_REVISION_CONFLICT)}
                id
            }else{
                if expected_revision!=0{return Err(ec::RECORD_REVISION_CONFLICT)}
                let n:usize=tx.query_row("SELECT count(*) FROM main.p4_ai_profiles",[],|r|r.get(0)).storage()?;
                if n>=MAX_PROFILES{return Err(ec::INPUT_INVALID)}
                let id=crate::id()?;service(&id)?;
                let (s,occupied,_)=slot(&tx,&root,account,&id,None)?;
                if occupied || s.revision!=0{return Err(ec::OPERATION_CONFLICT)}
                tx.execute("INSERT INTO main.p4_ai_profiles(id,account,revision,endpoint_revision,draft) VALUES(?1,?2,1,1,?3)",params![id,account,raw]).storage()?;
                id
            };
            let out=view(&tx,&root,account,get(&tx,account,&id)?)?;
            g.check()?;tx.commit().storage()?;Ok(out)
        })
    }
    pub fn p4_delete_ai_profile(
        &mut self,
        token: &str,
        id: &str,
        expected_revision: u64,
    ) -> Result<()> {
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth, |db, account, g| {
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .storage()?;
            expected(&tx, account, id, expected_revision)?;
            if slot(&tx, &root, account, id, None)?.1 {
                return Err(ec::OPERATION_CONFLICT);
            }
            let n = tx
                .execute(
                    "DELETE FROM main.p4_ai_profiles WHERE account=?1 AND id=?2 AND revision=?3",
                    params![account, id, expected_revision],
                )
                .storage()?;
            if n != 1 {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            g.check()?;
            tx.commit().storage()
        })
    }
    fn key_subject(
        &mut self,
        token: &str,
        id: &str,
        rev: u64,
    ) -> Result<(AccountNetworkAuthority, String, Stored)> {
        let auth = self.capture_account(token)?;
        let (account, profile) = self.with_network_account(&auth, |db, account, _| {
            let tx = db.transaction().storage()?;
            let p = expected(&tx, account, id, rev)?;
            tx.commit().storage()?;
            Ok((account.to_owned(), p))
        })?;
        Ok((auth, account, profile))
    }
    fn key_result(
        &mut self,
        auth: &AccountNetworkAuthority,
        id: &str,
        revision: u64,
        committed: Status,
    ) -> Result<AiProfile> {
        let root = self.network_root().to_owned();
        self.with_network_account(auth, |db, account, _| {
            let tx = db.transaction().storage()?;
            let row = expected(&tx, account, id, revision)?;
            let (current, _, needs_revoke) =
                slot(&tx, &root, account, id, row.credential_target()?.as_ref())?;
            // Never report a Key saved for an earlier recipient/revision.
            if current != committed {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            let out = row.view(current, needs_revoke)?;
            tx.commit().storage()?;
            Ok(out)
        })
    }
    fn save_profile_key_with(
        &mut self,
        token: &str,
        id: &str,
        revision: u64,
        key_revision: u64,
        key: Zeroizing<Vec<u8>>,
        p: &mut impl SecretsProvider,
    ) -> Result<AiProfile> {
        let (auth, account, row) = self.key_subject(token, id, revision)?;
        let target = row.credential_target()?.ok_or(ec::INPUT_INVALID)?;
        if key.is_empty() || key.len() > 2560 || !key.iter().all(|b| (0x21..=0x7e).contains(b)) {
            return Err(ec::INPUT_INVALID);
        }
        next(key_revision)?;
        let out = self.with_credential_scope(&auth, service(id)?, true, |db, s, g| {
            let s = s.ok_or(ec::INTERNAL_UNAVAILABLE)?;
            credentials::save_checked(
                db,
                &s,
                &target,
                key_revision,
                key,
                p,
                || g.check(),
                |tx| key_fence(tx, &account, id, revision, &s, &target),
            )
        })?;
        self.key_result(&auth, id, revision, out)
    }
    pub fn p4_save_ai_key(
        &mut self,
        token: &str,
        id: &str,
        expected_revision: u64,
        expected_key_revision: u64,
        key: Zeroizing<Vec<u8>>,
    ) -> Result<AiProfile> {
        self.save_profile_key_with(
            token,
            id,
            expected_revision,
            expected_key_revision,
            key,
            &mut WindowsCredentials,
        )
    }
    fn revoke_profile_key_with(
        &mut self,
        token: &str,
        id: &str,
        revision: u64,
        key_revision: u64,
        p: &mut impl SecretsProvider,
    ) -> Result<AiProfile> {
        let (auth, account, _) = self.key_subject(token, id, revision)?;
        let out = self.with_credential_scope(&auth, service(id)?, false, |db, s, g| match s {
            Some(s) => credentials::revoke_checked(
                db,
                &s,
                key_revision,
                p,
                || g.check(),
                |tx| expected(tx, &account, id, revision).map(|_| ()),
            ),
            None if key_revision == 0 => Ok(Status::default()),
            None => Err(ec::RECORD_REVISION_CONFLICT),
        })?;
        self.key_result(&auth, id, revision, out)
    }
    pub fn p4_revoke_ai_key(
        &mut self,
        token: &str,
        id: &str,
        expected_revision: u64,
        expected_key_revision: u64,
    ) -> Result<AiProfile> {
        self.revoke_profile_key_with(
            token,
            id,
            expected_revision,
            expected_key_revision,
            &mut WindowsCredentials,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Family;
    use std::{collections::BTreeMap, path::PathBuf};

    const PASS: &str = "Synthetic profile account!";
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn fixture() -> Result<(Temp, Accounts, Family)> {
        let dir = Temp(std::env::temp_dir().join(format!("hd-ai-profile-{}", crate::id()?)));
        let mut a = Accounts::new(dir.0.clone())?;
        let f = a.authenticate("Synthetic profiles", PASS, true)?;
        Ok((dir, a, f))
    }
    fn draft() -> AiProfileDraft {
        serde_json::from_value(serde_json::json!({"catalogVersion":1,"presetId":"openai","protocol":"responses","authKind":"bearer","modelId":"synthetic-model","destination":{"kind":"preset"}})).unwrap()
    }
    #[derive(Default)]
    struct Store(BTreeMap<String, Zeroizing<Vec<u8>>>);
    impl credentials::SecretsProvider for Store {
        fn write(&mut self, h: &str, k: &[u8]) -> Result<()> {
            if self.0.contains_key(h) {
                return Err(ec::OPERATION_CONFLICT);
            }
            self.0.insert(h.into(), Zeroizing::new(k.to_vec()));
            Ok(())
        }
        fn delete(&mut self, h: &str) -> Result<()> {
            self.0.remove(h);
            Ok(())
        }
        fn contains(&mut self, h: &str) -> Result<bool> {
            Ok(self.0.contains_key(h))
        }
    }
    #[cfg(windows)]
    #[test]
    fn windows_candidate_profile_key_native_vault_roundtrip() -> Result<()> {
        // cfg(test) uses the distinct synthetic-test WinCred namespace.
        let (_dir, mut a, f) = fixture()?;
        let p = a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        let target = CredentialTarget::for_service(&p.draft.target()?, p.endpoint_revision)?;
        let id = service(&p.id)?;
        let stored = a.p4_save_ai_key(
            &f.token, &p.id, p.revision, p.key_revision,
            Zeroizing::new(b"synthetic-profile-settings-only".to_vec()),
        )?;
        let auth = a.capture_account(&f.token)?;
        let actual = a.network_credential_status(&auth,id,&target);
        let serialized = serde_json::to_string(&stored).map_err(|_|ec::INTERNAL_UNAVAILABLE);
        // Revoke before asserting so a synthetic handle is not left behind on an assertion.
        let revoked = a.p4_revoke_ai_key(&f.token,&p.id,p.revision,stored.key_revision)?;
        let post = a.network_credential_status(&auth,id,&target)?;
        assert!(actual?.has_key && stored.has_key);
        assert!(!serialized?.contains("synthetic-profile-settings-only"));
        assert!(!revoked.has_key && !post.has_key && !revoked.cleanup_pending);
        a.p4_delete_ai_profile(&f.token,&p.id,p.revision)?;
        Ok(())
    }
    #[test]
    fn actual_encrypted_account_crud_cas_and_restart() -> Result<()> {
        let (dir, mut a, f) = fixture()?;
        assert!(a.p4_list_ai_profiles("invalid").is_err());
        assert!(a.p4_list_ai_profiles(&f.token)?.is_empty());
        let p = a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        assert_eq!((p.revision, p.endpoint_revision, p.key_revision), (1, 1, 0));
        assert!(!p.has_key);
        let mut d = draft();
        d.model_id = "changed".into();
        let q = a.p4_save_ai_profile(&f.token, Some(p.id.clone()), 1, d.clone())?;
        assert_eq!((q.revision, q.endpoint_revision), (2, 1));
        assert!(matches!(
            a.p4_save_ai_profile(&f.token, Some(p.id.clone()), 1, d),
            Err(ec::RECORD_REVISION_CONFLICT)
        ));
        drop(a);
        let mut a = Accounts::new(dir.0.clone())?;
        let m = a.authenticate("Synthetic profiles", PASS, false)?;
        let r = a.p4_list_ai_profiles(&m.token)?;
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].draft.model_id, "changed");
        a.p4_delete_ai_profile(&m.token, &p.id, 2)?;
        assert!(a.p4_list_ai_profiles(&m.token)?.is_empty());
        Ok(())
    }
    #[test]
    fn key_uses_exact_profile_and_family_restore_inherits_nothing() -> Result<()> {
        let (_dir, mut a, f) = fixture()?;
        let mut os = Store::default();
        let p = a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        let secret = || Zeroizing::new(b"SYNTHETIC_ONLY_not-a-real-key".to_vec());
        let got = a.save_profile_key_with(&f.token, &p.id, 1, 0, secret(), &mut os)?;
        assert!(got.has_key);
        assert_eq!(got.key_revision, 1);
        let json = serde_json::to_string(&got).unwrap();
        assert!(!json.contains("SYNTHETIC_ONLY"));
        let mut q = draft();
        q.preset_id = "deepseek".into();
        q.protocol = "chatCompletions".into();
        assert!(matches!(
            a.p4_save_ai_profile(&f.token, Some(p.id.clone()), 1, q.clone()),
            Err(ec::OPERATION_CONFLICT)
        ));
        assert!(matches!(
            a.p4_delete_ai_profile(&f.token, &p.id, 1),
            Err(ec::OPERATION_CONFLICT)
        ));
        let archive = a.backup_family(&f.token, vec![f.self_member_id.clone()], PASS)?;
        let preview = a.preview_family_backup(&f.token, &archive, PASS)?;
        a.restore_family(
            &f.token,
            &archive,
            PASS,
            "Restored synthetic profiles",
            "Different restored password!",
            &preview.digest,
        )?;
        let nf = a.authenticate(
            "Restored synthetic profiles",
            "Different restored password!",
            false,
        )?;
        assert!(a.p4_list_ai_profiles(&nf.token)?.is_empty());
        assert!(a
            .save_profile_key_with(&nf.token, &p.id, 1, 1, secret(), &mut os)
            .is_err());
        let f = a.authenticate("Synthetic profiles", PASS, false)?;
        let revoked = a.revoke_profile_key_with(&f.token, &p.id, 1, 1, &mut os)?;
        assert!(!revoked.has_key);
        assert!(os.0.is_empty());
        let p2 = a.p4_save_ai_profile(&f.token, Some(p.id.clone()), 1, q)?;
        assert_eq!(p2.endpoint_revision, 2);
        assert!(matches!(
            a.save_profile_key_with(&f.token, &p.id, 1, revoked.key_revision, secret(), &mut os),
            Err(ec::RECORD_REVISION_CONFLICT)
        ));
        assert!(os.0.is_empty());
        let p3 = a.p4_save_ai_profile(&f.token, Some(p.id.clone()), 2, draft())?;
        assert_eq!(p3.endpoint_revision, 3);
        assert!(!p3.has_key);
        a.p4_delete_ai_profile(&f.token, &p.id, 3)?;
        let n = a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        assert_ne!(n.id, p.id);
        Ok(())
    }
    #[test]
    fn explicit_presets_workspace_custom_and_closed_dto() -> Result<()> {
        let (_t, mut a, f) = fixture()?;
        let mut raw = serde_json::to_value(draft()).unwrap();
        raw["destination"]["key"] = "SYNTHETIC".into();
        assert!(serde_json::from_value::<AiProfileDraft>(raw).is_err());
        let mut d = draft();
        d.model_id.clear();
        assert!(a.p4_save_ai_profile(&f.token, None, 0, d).is_err());
        let mut q = draft();
        q.preset_id = "dashscope".into();
        q.protocol = "chatCompletions".into();
        assert!(a.p4_save_ai_profile(&f.token, None, 0, q.clone()).is_err());
        q.destination = Destination::Workspace {
            region: "tokyo".into(),
            workspace: "ws-example".into(),
        };
        let row = a.p4_save_ai_profile(&f.token, None, 0, q)?;
        assert_eq!(
            row.origin,
            "https://ws-example.ap-northeast-1.maas.aliyuncs.com"
        );
        let mut custom = draft();
        custom.preset_id = "custom".into();
        custom.auth_kind = "noKey".into();
        custom.destination = Destination::Custom {
            origin: "http://127.0.0.1:4321".into(),
            prefix: "/api/v1".into(),
            network_class: "loopbackHttp".into(),
        };
        let local = a.p4_save_ai_profile(&f.token, None, 0, custom)?;
        assert_eq!(local.path_prefix, "/api/v1");
        assert!(a
            .p4_save_ai_key(&f.token, &local.id, 1, 0, Zeroizing::new(vec![42]))
            .is_err());
        for _ in 2..MAX_PROFILES {
            a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        }
        assert_eq!(a.p4_list_ai_profiles(&f.token)?.len(), MAX_PROFILES);
        assert!(a.p4_save_ai_profile(&f.token, None, 0, draft()).is_err());
        let auth = a.capture_account(&f.token)?;
        a.with_network_account(&auth, |db, _, _| {
            db.execute_batch("CREATE INDEX unexpected_p4_profile ON p4_ai_profiles(draft)")
                .storage()
        })?;
        assert!(matches!(
            a.p4_list_ai_profiles(&f.token),
            Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED)
        ));
        Ok(())
    }
    #[test]
    fn unbound_historical_slot_requires_explicit_revoke_before_replacement() -> Result<()> {
        let (_t, mut a, f) = fixture()?;
        let mut os = Store::default();
        let row = a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        let auth = a.capture_account(&f.token)?;
        let legacy = CredentialTarget::new(&row.origin, ProbeProtocol::Responses)?;
        a.with_credential_scope(&auth, service(&row.id)?, true, |db, s, g| {
            credentials::save(
                db,
                &s.unwrap(),
                &legacy,
                0,
                Zeroizing::new(b"synthetic-old".to_vec()),
                &mut os,
                || g.check(),
            )
        })?;
        let v = a.p4_list_ai_profiles(&f.token)?.pop().unwrap();
        assert!(v.needs_revoke && !v.has_key && !v.cleanup_pending && v.key_revision == 1);
        assert!(matches!(
            a.save_profile_key_with(
                &f.token,
                &v.id,
                v.revision,
                1,
                Zeroizing::new(b"synthetic-new".to_vec()),
                &mut os
            ),
            Err(ec::OPERATION_CONFLICT)
        ));
        assert_eq!(os.0.values().next().unwrap().as_slice(), b"synthetic-old");
        let r = a.revoke_profile_key_with(&f.token, &v.id, v.revision, 1, &mut os)?;
        assert!(!r.needs_revoke && !r.has_key && os.0.is_empty());
        Ok(())
    }
    #[test]
    fn two_sqlcipher_connections_change_after_intent_before_os_write() -> Result<()> {
        use std::cell::{Cell, RefCell};
        let (dir, mut a, f) = fixture()?;
        let mut store = Store::default();
        let row = a.p4_save_ai_profile(&f.token, None, 0, draft())?;
        let mut other = Accounts::new(dir.0.clone())?;
        let other_family = other.authenticate("Synthetic profiles", PASS, false)?;
        let other = RefCell::new(other);
        let changed = Cell::new(false);
        let (auth, account, stored) = a.key_subject(&f.token, &row.id, 1)?;
        let target = stored.credential_target()?.unwrap();
        let retired = a.with_credential_scope(&auth, service(&row.id)?, true, |db, s, g| {
            let s = s.unwrap();
            credentials::save_checked(
                db,
                &s,
                &target,
                0,
                Zeroizing::new(b"synthetic-race".to_vec()),
                &mut store,
                || {
                    g.check()?;
                    if !changed.get() {
                        let mut b = other.borrow_mut();
                        if b.p4_list_ai_profiles(&other_family.token)?[0].cleanup_pending {
                            let mut m = draft();
                            m.model_id = "changed-at-gap".into();
                            b.p4_save_ai_profile(&other_family.token, Some(row.id.clone()), 1, m)?;
                            changed.set(true);
                        }
                    }
                    Ok(())
                },
                |tx| key_fence(tx, &account, &row.id, 1, &s, &target),
            )
        });
        assert!(changed.get());
        assert!(matches!(retired, Err(ec::RECORD_REVISION_CONFLICT)));
        assert!(store.0.is_empty());
        let v = a.p4_list_ai_profiles(&f.token)?.pop().unwrap();
        assert_eq!(v.revision, 2);
        assert!(v.cleanup_pending && !v.has_key);
        let cleaned =
            a.revoke_profile_key_with(&f.token, &v.id, v.revision, v.key_revision, &mut store)?;
        assert!(!cleaned.cleanup_pending && !cleaned.has_key);
        Ok(())
    }
}
