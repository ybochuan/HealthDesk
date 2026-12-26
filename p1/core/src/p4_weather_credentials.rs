//! Account-local commercial weather credential configuration only. No HTTP,
//! device selection, consent, actual key retrieval, supplier acceptance or billing.
//! Native targets are fixed providers; Key bytes use the existing OS vault protocol.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        credentials::{self, CredentialScope, CredentialTarget, SecretsProvider, Status},
        grants::{Authority, Payload, Purpose, RequestStamp, Target},
        installation,
        jobs::WeatherKeyPermit,
        windows_credentials::WindowsCredentials,
    },
    p4_device_settings::City,
    p4_weather::qweather_wire::DedicatedHost,
    Accounts, Result, Storage,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Instant};
use zeroize::Zeroizing;

const MAX_REVISION: u64 = (1 << 53) - 1;
const WEATHERAPI_HOST: &str = "api.weatherapi.com";
const DDL:&str="CREATE TABLE p4_weather_credentials(provider TEXT PRIMARY KEY NOT NULL CHECK(provider IN ('qweather','weatherapi')),account TEXT NOT NULL,installation TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 9007199254740991),host TEXT NOT NULL CHECK(length(host) BETWEEN 1 AND 253)) STRICT";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeatherCredentialProvider {
    Qweather,
    Weatherapi,
}
impl WeatherCredentialProvider {
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Qweather => "qweather",
            Self::Weatherapi => "weatherapi",
        }
    }
    pub(crate) fn service(self) -> u128 {
        match self {
            Self::Qweather => u128::from_be_bytes(*b"weather-qw-v1   "),
            Self::Weatherapi => u128::from_be_bytes(*b"weather-api-v1  "),
        }
    }
    pub(crate) fn validate_host(self, host: &str) -> Result<()> {
        match self {
            Self::Qweather => DedicatedHost::parse(host)
                .map(|_| ())
                .map_err(|_| ec::INPUT_INVALID),
            Self::Weatherapi if host == WEATHERAPI_HOST => Ok(()),
            Self::Weatherapi => Err(ec::INPUT_INVALID),
        }
    }
    fn default_host(self) -> Option<String> {
        match self {
            Self::Qweather => None,
            Self::Weatherapi => Some(WEATHERAPI_HOST.into()),
        }
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherCredentialProfile {
    provider: WeatherCredentialProvider,
    revision: u64,
    host: Option<String>,
    key_revision: u64,
    has_key: bool,
    cleanup_pending: bool,
    needs_revoke: bool,
    runtime_available: bool,
}
impl WeatherCredentialProfile {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}
fn numeric(s: &str) -> Result<u128> {
    if !crate::is_id(s) {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    u128::from_str_radix(s, 16)
        .ok()
        .filter(|id| *id != 0)
        .ok_or(ec::ACCOUNT_SCHEMA_UNSUPPORTED)
}
fn next(rev: u64) -> Result<u64> {
    if rev < MAX_REVISION {
        Ok(rev + 1)
    } else {
        Err(ec::RECORD_REVISION_CONFLICT)
    }
}

/// Strict independent account schema. Do not allow a weather action to revoke a
/// colliding AI profile's metadata (IDs are normally native-random and disjoint).
fn schema(db: &Connection, root: &Path, account: &str, create: bool) -> Result<bool> {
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
    let ai_table: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE lower(name)='p4_ai_profiles')",
            [],
            |r| r.get(0),
        )
        .storage()?;
    if ai_table {
        let a = format!("{:032x}", WeatherCredentialProvider::Qweather.service());
        let b = format!("{:032x}", WeatherCredentialProvider::Weatherapi.service());
        let collision: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM main.p4_ai_profiles WHERE id IN (?1,?2))",
                params![a, b],
                |r| r.get(0),
            )
            .storage()?;
        if collision {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
    }
    let stored: Option<String> = db
        .query_row(
            "SELECT sql FROM main.sqlite_schema WHERE name='p4_weather_credentials' COLLATE NOCASE",
            [],
            |r| r.get(0),
        )
        .optional()
        .storage()?;
    let extras:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE tbl_name='p4_weather_credentials' COLLATE NOCASE AND (type='trigger' OR (type='index' AND sql IS NOT NULL))) OR EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE name='p4_weather_credentials' COLLATE NOCASE OR tbl_name='p4_weather_credentials' COLLATE NOCASE)",[],|r|r.get(0)).storage()?;
    if extras {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    match stored.as_deref() {
        Some(DDL) => {}
        None if create => db.execute_batch(DDL).storage()?,
        None => return Ok(false),
        Some(_) => return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED),
    }
    let mut q=db.prepare("SELECT provider,account,installation,revision,host FROM main.p4_weather_credentials LIMIT 3").storage()?;
    let rows = q
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, u64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .storage()?
        .collect::<rusqlite::Result<Vec<_>>>()
        .storage()?;
    if rows.len() > 2 {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    if !rows.is_empty() {
        let install = installation::read(root)?.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        for (id, owner, stored, revision, host) in rows {
            let provider = match id.as_str() {
                "qweather" => WeatherCredentialProvider::Qweather,
                "weatherapi" => WeatherCredentialProvider::Weatherapi,
                _ => return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED),
            };
            if owner != account
                || !(1..=MAX_REVISION).contains(&revision)
                || provider.validate_host(&host).is_err()
            {
                return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
            }
            if numeric(&stored)? != install {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
        }
    }
    Ok(true)
}
#[derive(Clone)]
struct Stored {
    provider: WeatherCredentialProvider,
    revision: u64,
    host: Option<String>,
    install: Option<u128>,
}
impl Stored {
    fn empty(provider: WeatherCredentialProvider) -> Self {
        Self {
            provider,
            revision: 0,
            host: provider.default_host(),
            install: None,
        }
    }
    fn target(&self) -> Result<Option<CredentialTarget>> {
        if self.revision == 0 {
            return Ok(None);
        }
        Ok(Some(CredentialTarget::for_weather(
            self.provider,
            self.host.as_deref().ok_or(ec::ACCOUNT_SCHEMA_UNSUPPORTED)?,
            self.revision,
        )?))
    }
    fn view(&self, key: Status, needs_revoke: bool) -> Result<WeatherCredentialProfile> {
        if key.revision > MAX_REVISION {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
        Ok(WeatherCredentialProfile {
            provider: self.provider,
            revision: self.revision,
            host: self.host.clone(),
            key_revision: key.revision,
            has_key: key.has_key,
            cleanup_pending: key.cleanup_pending,
            needs_revoke,
            runtime_available: false,
        })
    }
}
fn get(
    db: &Connection,
    root: &Path,
    account: &str,
    provider: WeatherCredentialProvider,
) -> Result<Stored> {
    if !schema(db, root, account, false)? {
        return Ok(Stored::empty(provider));
    }
    let row:Option<(u64,String,String)>=db.query_row("SELECT revision,host,installation FROM main.p4_weather_credentials WHERE account=?1 AND provider=?2",params![account,provider.id()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().storage()?;
    Ok(match row {
        Some((revision, host, install)) => Stored {
            provider,
            revision,
            host: Some(host),
            install: Some(numeric(&install)?),
        },
        None => Stored::empty(provider),
    })
}
fn expected(
    db: &Connection,
    root: &Path,
    account: &str,
    provider: WeatherCredentialProvider,
    revision: u64,
) -> Result<Stored> {
    let row = get(db, root, account, provider)?;
    if row.revision != revision {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    Ok(row)
}
fn slot(
    db: &Connection,
    root: &Path,
    account: &str,
    row: &Stored,
    target: Option<&CredentialTarget>,
) -> Result<(Status, bool, bool)> {
    if !credentials::has_metadata(db)? {
        return Ok((Status::default(), false, false));
    }
    let install = installation::read(root)?.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
    if row.install.is_some_and(|n| n != install) {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let scope = CredentialScope::new(install, numeric(account)?, row.provider.service())?;
    let result = credentials::profile_slot(db, &scope, target)?;
    // A credential without its reviewed provider row is not a new blank profile,
    // and must not silently acquire a new host or be reallocated.
    if row.revision == 0 && (result.1 || result.0.revision != 0) {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    Ok(result)
}
fn view(
    db: &Connection,
    root: &Path,
    account: &str,
    row: Stored,
) -> Result<WeatherCredentialProfile> {
    let (key, _, mismatch) = slot(db, root, account, &row, row.target()?.as_ref())?;
    row.view(key, mismatch)
}
fn key_fence(
    db: &Connection,
    root: &Path,
    account: &str,
    provider: WeatherCredentialProvider,
    revision: u64,
    scope: &CredentialScope,
    target: &CredentialTarget,
) -> Result<()> {
    crate::require_legacy_weather_access()?;
    let live = expected(db, root, account, provider, revision)?;
    if live.target()?.as_ref() != Some(target) {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    if credentials::profile_slot(db, scope, Some(target))?.2 {
        return Err(ec::OPERATION_CONFLICT);
    }
    Ok(())
}

/// Native authoritative profile/device validation. All reads use fixed local
/// storage and account-owned SQLCipher; no credentials nor HTTP during this check.
fn weather_fence(
    db: &Connection,
    root: &Path,
    account: &str,
    provider: WeatherCredentialProvider,
    city: City,
    stamp: &RequestStamp,
    gate: impl Fn() -> Result<()>,
) -> Result<Stored> {
    crate::require_legacy_weather_access()?;
    gate()?;
    let b = &stamp.binding;
    if b.purpose != Purpose::WeatherCredentialedQuery
        || stamp.payload != Payload::PublicCity
        || stamp.task_id == 0
        || stamp.request_digest == [0; 32]
        || b.service != provider.service()
        || b.installation == 0
        || b.endpoint_revision == 0
        || b.secret_revision == 0
        || b.consent_revision == 0
        || !matches!(b.actor,Authority::Account{account:id,policy_revision,..}
            if id==numeric(account)? && policy_revision==b.consent_revision)
    {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    if Instant::now() >= stamp.expires_at {
        return Err(ec::AI_TIMEOUT);
    }
    // All selection edits, same-source resaves and toggling back retire old grants.
    let reg = crate::p4_weather_providers::commercial_policy(root, &gate);
    let device = crate::p4_device_settings::commercial_weather_policy(root, &gate);
    fn changed(e: &'static str) -> &'static str {
        if e == ec::AI_PERMISSION_DENIED {
            ec::AI_AUTHORIZATION_CHANGED
        } else {
            e
        }
    }
    if reg.map_err(changed)? != (provider, b.consent_revision)
        || device.map_err(changed)? != (city, b.device_epoch)
    {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let row = expected(db, root, account, provider, b.endpoint_revision).map_err(|e| {
        if e == ec::RECORD_REVISION_CONFLICT {
            ec::AI_AUTHORIZATION_CHANGED
        } else {
            e
        }
    })?;
    let host = row.host.as_deref().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
    if row.install != Some(b.installation)
        || !matches!(&b.target,Target::Service(origin) if origin==&format!("https://{host}"))
    {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let target = row.target()?.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
    let (key, _, mismatch) = slot(db, root, account, &row, Some(&target))?;
    if key.revision != b.secret_revision || !key.has_key || key.cleanup_pending || mismatch {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    gate()?;
    Ok(row)
}

/// Native-only capture for the future separate weather dispatch review. Contains
/// metadata, no Key. Cannot be deserialized or used as an existing AI ReadPermit.
/// Later owner must separately verify selected provider + device revision/pause,
/// confirmed exact request, account lease, target, install, key revision and lifecycle.
#[allow(dead_code)]
pub(crate) struct SavedWeatherCredential {
    pub(crate) provider: WeatherCredentialProvider,
    pub(crate) host: String,
    pub(crate) origin: String,
    pub(crate) revision: u64,
    pub(crate) service: u128,
    pub(crate) installation: u128,
    pub(crate) key: Status,
    pub(crate) needs_revoke: bool,
    pub(crate) target: CredentialTarget,
}
impl Accounts {
    #[allow(dead_code)]
    pub(crate) fn saved_weather_credential(
        &mut self,
        auth: &AccountNetworkAuthority,
        provider: WeatherCredentialProvider,
        expected_revision: u64,
    ) -> Result<SavedWeatherCredential> {
        crate::require_legacy_weather_access()?;
        let root = self.network_root().to_owned();
        self.with_network_account(auth, |db, account, _| {
            let tx = db.transaction().storage()?;
            let row = expected(&tx, &root, account, provider, expected_revision)?;
            let target = row.target()?.ok_or(ec::AI_PERMISSION_DENIED)?;
            let (key, _, needs_revoke) = slot(&tx, &root, account, &row, Some(&target))?;
            if !key.has_key || key.cleanup_pending || needs_revoke {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            let host = row.host.ok_or(ec::ACCOUNT_SCHEMA_UNSUPPORTED)?;
            let install = row.install.ok_or(ec::ACCOUNT_SCHEMA_UNSUPPORTED)?;
            tx.commit().storage()?;
            Ok(SavedWeatherCredential {
                provider,
                origin: format!("https://{host}"),
                host,
                service: provider.service(),
                installation: install,
                revision: row.revision,
                key,
                needs_revoke,
                target,
            })
        })
    }
    /// Called by the native transport gate; no OS Key inspection. The gate
    /// caller must not reacquire Accounts, which remains held only briefly.
    pub(crate) fn weather_credential_current(
        &mut self,
        auth: &AccountNetworkAuthority,
        provider: WeatherCredentialProvider,
        city: City,
        stamp: &RequestStamp,
        gate: impl Fn() -> Result<()>,
    ) -> Result<Instant> {
        crate::require_legacy_weather_access()?;
        gate()?;
        let (actual, deadline) =
            self.network_account_binding(auth, stamp.binding.consent_revision)?;
        if actual != stamp.binding.actor {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let cap = deadline.min(stamp.expires_at);
        let check = || {
            gate()?;
            if Instant::now() >= cap {
                return Err(ec::AI_TIMEOUT);
            }
            Ok(())
        };
        let root = self.network_root().to_owned();
        self.with_network_account(auth, |db, account, g| {
            let tx = db.transaction().storage()?;
            weather_fence(&tx, &root, account, provider, city, stamp, || {
                g.check()?;
                check()
            })?;
            tx.commit().storage()?;
            Ok(())
        })?;
        // Neither polling nor a longer future lease may renew this attempt.
        let (actual, latest) =
            self.network_account_binding(auth, stamp.binding.consent_revision)?;
        if actual != stamp.binding.actor {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        check()?;
        let until = cap.min(latest);
        if Instant::now() >= until {
            return Err(ec::AI_TIMEOUT);
        }
        Ok(until)
    }
    fn resolve_weather_with(
        &mut self,
        auth: &AccountNetworkAuthority,
        provider: WeatherCredentialProvider,
        city: City,
        stamp: &RequestStamp,
        permit: WeatherKeyPermit,
        reader: &mut impl credentials::WeatherSecretsProvider,
        gate: impl Fn() -> Result<()>,
    ) -> Result<credentials::WeatherSendSecret> {
        crate::require_legacy_weather_access()?;
        let cap = self.weather_credential_current(auth, provider, city, stamp, &gate)?;
        let root = self.network_root().to_owned();
        let check = || {
            gate()?;
            if Instant::now() >= cap {
                return Err(ec::AI_TIMEOUT);
            }
            Ok(())
        };
        let secret =
            self.with_credential_scope(auth, provider.service(), false, |db, scope, g| {
                let scope = scope.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
                let (row, account) = {
                    let account: String = db
                        .query_row(
                            "SELECT account_id FROM main.account_meta WHERE singleton=1",
                            [],
                            |r| r.get(0),
                        )
                        .storage()?;
                    let row = weather_fence(db, &root, &account, provider, city, stamp, || {
                        g.check()?;
                        check()
                    })?;
                    (row, account)
                };
                let host = row.host.as_deref().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
                credentials::read_weather_secret(
                    db,
                    &scope,
                    provider,
                    host,
                    stamp,
                    permit,
                    reader,
                    || {
                        g.check()?;
                        check()
                    },
                    |db| {
                        weather_fence(db, &root, &account, provider, city, stamp, || {
                            g.check()?;
                            check()
                        })
                        .map(|_| ())
                    },
                )
            })?;
        self.weather_credential_current(auth, provider, city, stamp, &gate)?;
        check()?;
        Ok(secret)
    }
    /// Only a post-connect one-use dispatch permit may lead to this weather-only
    /// Windows vault read. No credentialed weather command is exposed here.
    pub(crate) fn resolve_weather_credential(
        &mut self,
        auth: &AccountNetworkAuthority,
        provider: WeatherCredentialProvider,
        city: City,
        stamp: &RequestStamp,
        permit: WeatherKeyPermit,
        gate: impl Fn() -> Result<()>,
    ) -> Result<credentials::WeatherSendSecret> {
        crate::require_legacy_weather_access()?;
        if !cfg!(all(
            windows,
            debug_assertions,
            any(feature = "p4-weather-commercial-live-candidate", feature = "p4-weatherapi-live-candidate")
        )) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        self.resolve_weather_with(
            auth,
            provider,
            city,
            stamp,
            permit,
            &mut WindowsCredentials,
            gate,
        )
    }
    /// Synthetic owner tests may bind metadata without invoking the real OS vault.
    #[cfg(test)]
    pub(crate) fn test_bind_weather_key(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        expected_revision: u64,
        expected_key_revision: u64,
    ) -> Result<WeatherCredentialProfile> {
        #[derive(Default)]
        struct Fake(std::collections::BTreeSet<String>);
        impl SecretsProvider for Fake {
            fn write(&mut self, h: &str, _: &[u8]) -> Result<()> {
                if self.0.insert(h.into()) {
                    Ok(())
                } else {
                    Err(ec::OPERATION_CONFLICT)
                }
            }
            fn delete(&mut self, h: &str) -> Result<()> {
                self.0.remove(h);
                Ok(())
            }
            fn contains(&mut self, h: &str) -> Result<bool> {
                Ok(self.0.contains(h))
            }
        }
        self.save_weather_key_with(
            token,
            provider,
            expected_revision,
            expected_key_revision,
            Zeroizing::new(b"SyntheticWeatherUnitTestOnly".to_vec()),
            &mut Fake::default(),
        )
    }
    /// Status-only projection of precisely the two historical weather providers.
    /// Do not return Host, key revision, credential handle, account or install.
    /// BoundMetadata describes DB metadata only, never a WinCred presence read.
    pub(crate) fn weather_legacy_metadata(
        &mut self, auth:&AccountNetworkAuthority,
    )->Result<crate::p4_weather::service_legacy::LegacyStatus>{
        use crate::p4_weather::service_legacy::{LegacyState,LegacyStatus};
        let root=self.network_root().to_owned();
        self.with_network_account(auth,|db,account,g|{
            let tx=db.transaction().storage()?;
            let state=|provider|{
                let found=(|| -> Result<LegacyState>{
                    let row=get(&tx,&root,account,provider)?;
                    let target=row.target()?;
                    let (key,occupied,mismatch)=slot(&tx,&root,account,&row,target.as_ref())?;
                    Ok(if mismatch || key.revision>MAX_REVISION {LegacyState::Unknown}
                        else if key.cleanup_pending{LegacyState::CleanupPending}
                        else if key.has_key{LegacyState::BoundMetadata}
                        else if row.revision==0&&!occupied{LegacyState::Absent}
                        else if row.revision>0{LegacyState::Configured}
                        else{LegacyState::Unknown})
                })();
                found.unwrap_or(LegacyState::Unknown)
            };
            let q=state(WeatherCredentialProvider::Qweather);
            let w=state(WeatherCredentialProvider::Weatherapi);
            g.check()?; tx.commit().storage()?;
            g.check()?; Ok(LegacyStatus::from_states(q,w))
        })
    }


    pub fn p4_weather_credential(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
    ) -> Result<WeatherCredentialProfile> {
        crate::require_legacy_weather_access()?;
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth, |db, account, _| {
            let tx = db.transaction().storage()?;
            let out = view(&tx, &root, account, get(&tx, &root, account, provider)?)?;
            tx.commit().storage()?;
            Ok(out)
        })
    }
    pub fn p4_save_weather_credential_host(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        expected_revision: u64,
        host: &str,
    ) -> Result<WeatherCredentialProfile> {
        crate::require_legacy_weather_access()?;
        provider.validate_host(host)?;
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth,|db,account,g|{
            let tx=db.transaction_with_behavior(TransactionBehavior::Immediate).storage()?;
            let old=expected(&tx,&root,account,provider,expected_revision)?;
            if old.revision>0&&old.host.as_deref()==Some(host){
                let out=view(&tx,&root,account,old)?;g.check()?;tx.commit().storage()?;return Ok(out);
            }
            let revision=next(old.revision)?;
            let (_,occupied,_)=slot(&tx,&root,account,&old,None)?;
            if occupied{return Err(ec::OPERATION_CONFLICT);}
            let install=match installation::read(&root)?{
                Some(i)=>i,
                None=>{
                    if credentials::has_metadata(&tx)?{return Err(ec::AI_AUTHORIZATION_CHANGED);}
                    g.check()?;
                    installation::initialize(&root)?
                }
            };
            g.check()?;
            schema(&tx,&root,account,true)?;
            let n=tx.execute("INSERT INTO main.p4_weather_credentials(provider,account,installation,revision,host) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(provider) DO UPDATE SET revision=excluded.revision,host=excluded.host WHERE account=?2 AND installation=?3 AND revision=?6",
                params![provider.id(),account,format!("{install:032x}"),revision,host,expected_revision]).storage()?;
            if n!=1{return Err(ec::RECORD_REVISION_CONFLICT);}
            let out=view(&tx,&root,account,get(&tx,&root,account,provider)?)?;
            g.check()?;tx.commit().storage()?;Ok(out)
        })
    }
    fn key_subject_weather(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        revision: u64,
    ) -> Result<(AccountNetworkAuthority, String, Stored)> {
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        let (account, row) = self.with_network_account(&auth, |db, account, _| {
            let row = expected(db, &root, account, provider, revision)?;
            if row.revision == 0 {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            Ok((account.to_owned(), row))
        })?;
        Ok((auth, account, row))
    }
    fn key_result_weather(
        &mut self,
        auth: &AccountNetworkAuthority,
        provider: WeatherCredentialProvider,
        revision: u64,
        committed: Status,
    ) -> Result<WeatherCredentialProfile> {
        let root = self.network_root().to_owned();
        self.with_network_account(auth, |db, account, _| {
            let tx = db.transaction().storage()?;
            let row = expected(&tx, &root, account, provider, revision)?;
            let (current, _, needs_revoke) =
                slot(&tx, &root, account, &row, row.target()?.as_ref())?;
            if current != committed {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            let out = row.view(current, needs_revoke)?;
            tx.commit().storage()?;
            Ok(out)
        })
    }
    fn save_weather_key_with(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        revision: u64,
        key_revision: u64,
        key: Zeroizing<Vec<u8>>,
        os: &mut impl SecretsProvider,
    ) -> Result<WeatherCredentialProfile> {
        crate::require_legacy_weather_access()?;
        if key.is_empty() || key.len() > 128 || !key.iter().all(u8::is_ascii_alphanumeric) {
            return Err(ec::INPUT_INVALID);
        }
        next(key_revision)?;
        let (auth, account, row) = self.key_subject_weather(token, provider, revision)?;
        let target = row.target()?.ok_or(ec::AI_PERMISSION_DENIED)?;
        let root = self.network_root().to_owned();
        let result =
            self.with_credential_scope(&auth, provider.service(), true, |db, scope, g| {
                let scope = scope.ok_or(ec::INTERNAL_UNAVAILABLE)?;
                credentials::save_checked(
                    db,
                    &scope,
                    &target,
                    key_revision,
                    key,
                    os,
                    || g.check(),
                    |tx| key_fence(tx, &root, &account, provider, revision, &scope, &target),
                )
            })?;
        self.key_result_weather(&auth, provider, revision, result)
    }
    pub fn p4_save_weather_credential_key(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        expected_revision: u64,
        expected_key_revision: u64,
        key: Zeroizing<Vec<u8>>,
    ) -> Result<WeatherCredentialProfile> {
        crate::require_legacy_weather_access()?;
        if !cfg!(windows) {
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        self.save_weather_key_with(
            token,
            provider,
            expected_revision,
            expected_key_revision,
            key,
            &mut WindowsCredentials,
        )
    }
    fn revoke_weather_key_with(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        revision: u64,
        key_revision: u64,
        os: &mut impl SecretsProvider,
    ) -> Result<WeatherCredentialProfile> {
        crate::require_legacy_weather_access()?;
        next(key_revision)?;
        let (auth, account, _) = self.key_subject_weather(token, provider, revision)?;
        let root = self.network_root().to_owned();
        let committed = self.with_credential_scope(
            &auth,
            provider.service(),
            false,
            |db, scope, g| match scope {
                Some(scope) => credentials::revoke_checked(
                    db,
                    &scope,
                    key_revision,
                    os,
                    || g.check(),
                    |tx| expected(tx, &root, &account, provider, revision).map(|_| ()),
                ),
                None if key_revision == 0 => Ok(Status::default()),
                None => Err(ec::RECORD_REVISION_CONFLICT),
            },
        )?;
        self.key_result_weather(&auth, provider, revision, committed)
    }
    pub fn p4_revoke_weather_credential_key(
        &mut self,
        token: &str,
        provider: WeatherCredentialProvider,
        expected_revision: u64,
        expected_key_revision: u64,
    ) -> Result<WeatherCredentialProfile> {
        crate::require_legacy_weather_access()?;
        if !cfg!(windows) {
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        self.revoke_weather_key_with(
            token,
            provider,
            expected_revision,
            expected_key_revision,
            &mut WindowsCredentials,
        )
    }
}
#[cfg(test)]
mod tests;
