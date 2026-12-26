//! Account SQLCipher stores scoped binding metadata and a recovery journal, never the secret.
//! All mutation/recovery is guarded by the authenticated account owner. The sole payload
//! read is private to a native, exact-recipient, single-use probe, confirmed member analysis or independent weather send boundary.
use super::{
    endpoint::NetworkClass,
    grants::{Authority, Payload, Purpose, RequestStamp, Target},
};
use crate::{
    error_codes as ec,
    p4_ai_registry::{AuthKind, ServiceTarget},
    Result,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use zeroize::Zeroizing;

pub(crate) trait SecretsProvider {
    fn write(&mut self, handle: &str, secret: &[u8]) -> Result<()>;
    /// Idempotent: not found is already deleted.
    fn delete(&mut self, handle: &str) -> Result<()>;
    fn contains(&mut self, handle: &str) -> Result<bool>;
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Protocol {
    ChatCompletions,
    Responses,
    Messages,
}
impl Protocol {
    fn id(self) -> &'static str {
        match self {
            Self::ChatCompletions => "chat",
            Self::Responses => "responses",
            Self::Messages => "messages",
        }
    }
}
pub(crate) struct CredentialScope {
    installation: String,
    account: String,
    service: String,
}
impl CredentialScope {
    pub(crate) fn new(installation: u128, account: u128, service: u128) -> Result<Self> {
        if [installation, account, service].contains(&0) {
            return Err(ec::INPUT_INVALID);
        }
        Ok(Self {
            installation: format!("{installation:032x}"),
            account: format!("{account:032x}"),
            service: format!("{service:032x}"),
        })
    }
    fn params(&self) -> [&str; 3] {
        [&self.account, &self.installation, &self.service]
    }
}
#[derive(PartialEq, Eq)]
pub(crate) struct CredentialTarget {
    origin: String,
    // V1 stores the bare protocol id (local administration only). V2 stores a tagged
    // recipient tuple in the same TEXT column. No old handle gains send permission.
    protocol_tag: String,
    send_bound: bool,
}
impl CredentialTarget {
    /// Native target identity from a trusted profile. This validates canonical spelling only;
    /// network/DNS/peer/path-prefix allowlists belong to the separate transport gate.
    pub(crate) fn new(origin: &str, protocol: Protocol) -> Result<Self> {
        if origin.len() > 512 {
            return Err(ec::INPUT_INVALID);
        }
        let url = url::Url::parse(origin).map_err(|_| ec::INPUT_INVALID)?;
        let host = url.host_str().ok_or(ec::INPUT_INVALID)?;
        let loopback = host == "localhost"
            || host
                .trim_matches(['[', ']'])
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        if !(url.scheme() == "https" || (url.scheme() == "http" && loopback))
            || url.origin().ascii_serialization() != origin
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || url.path() != "/"
        {
            return Err(ec::INPUT_INVALID);
        }
        Ok(Self {
            origin: origin.into(),
            protocol_tag: protocol.id().into(),
            send_bound: false,
        })
    }
    /// Create only from the validated native catalog, never an untrusted URL or request header.
    /// Weather credential administration is distinct from all AI send capabilities.
    /// No existing AI read route may redeem it. Weather uses its own separately
    /// sealed dispatch and active-slot validation, not the AI send-bound flag.
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-credentials-candidate"
        )
    ))]
    pub(crate) fn for_weather(
        provider: crate::p4_weather_credentials::WeatherCredentialProvider,
        host: &str,
        endpoint_revision: u64,
    ) -> Result<Self> {
        provider.validate_host(host)?;
        if endpoint_revision == 0 || endpoint_revision > 9_007_199_254_740_991 {
            return Err(ec::INPUT_INVALID);
        }
        Ok(Self {
            origin: format!("https://{host}"),
            protocol_tag: serde_json::to_string(&(
                "weather-config-v1",
                provider.id(),
                endpoint_revision,
            ))
            .map_err(|_| ec::INTERNAL_UNAVAILABLE)?,
            send_bound: false,
        })
    }
    pub(crate) fn for_service(service: &ServiceTarget, endpoint_revision: u64) -> Result<Self> {
        if endpoint_revision == 0 || service.auth_kind() == AuthKind::NoKey {
            return Err(ec::INPUT_INVALID);
        }
        let auth = match service.auth_kind() {
            AuthKind::Bearer => "bearer",
            AuthKind::AnthropicKey => "anthropic",
            AuthKind::NoKey => return Err(ec::INPUT_INVALID),
        };
        let class = match service.network_class() {
            NetworkClass::PublicHttps => "https-public",
            NetworkClass::LoopbackHttp => "http-loopback",
            NetworkClass::LoopbackHttps => "https-loopback",
        };
        let mut target = Self::new(service.origin(), service.protocol())?;
        // Length/unicode/separators cannot collide in this typed JSON tuple. origin (including
        // a catalog-derived tenant) is independently matched in the SQL origin column.
        target.protocol_tag = serde_json::to_string(&(
            "probe-v2",
            service.catalog_version(),
            service.preset().id,
            service.protocol().id(),
            auth,
            class,
            service.path_prefix(),
            endpoint_revision,
        ))
        .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        target.send_bound = true;
        Ok(target)
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Status {
    pub(crate) revision: u64,
    pub(crate) has_key: bool,
    pub(crate) cleanup_pending: bool,
}
const SLOTS:&str="CREATE TABLE p4_credential_slots(account TEXT NOT NULL,installation TEXT NOT NULL,service TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision>0),origin TEXT,protocol TEXT,handle TEXT UNIQUE,CHECK((handle IS NULL AND origin IS NULL AND protocol IS NULL) OR (handle IS NOT NULL AND origin IS NOT NULL AND protocol IS NOT NULL)),PRIMARY KEY(account,installation,service)) STRICT";
const GC:&str="CREATE TABLE p4_credential_gc(handle TEXT PRIMARY KEY NOT NULL,account TEXT NOT NULL,installation TEXT NOT NULL,service TEXT NOT NULL,intent INTEGER NOT NULL CHECK(intent IN (0,1))) STRICT";
fn sql<T>(v: rusqlite::Result<T>) -> Result<T> {
    v.map_err(|_| ec::STORAGE_FAILED)
}
fn schema(db: &Connection, create: bool) -> Result<bool> {
    let mut present = 0;
    for (name, ddl) in [("p4_credential_slots", SLOTS), ("p4_credential_gc", GC)] {
        let stored: Option<String> = sql(db
            .query_row(
                "SELECT sql FROM main.sqlite_schema WHERE name=?1 COLLATE NOCASE",
                [name],
                |r| r.get(0),
            )
            .optional())?;
        match stored {
            None => {}
            Some(v) if v == ddl => present += 1,
            _ => return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED),
        }
        let extras:bool=sql(db.query_row("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE tbl_name=?1 AND (type='trigger' OR (type='index' AND sql IS NOT NULL))) OR EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE name=?1 COLLATE NOCASE OR tbl_name=?1 COLLATE NOCASE)",[name],|r|r.get(0)))?;
        if extras {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
    }
    match present {
        0 if create => {
            sql(db.execute_batch(SLOTS))?;
            sql(db.execute_batch(GC))?;
            Ok(true)
        }
        0 => Ok(false),
        2 => Ok(true),
        _ => Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED),
    }
}
pub(crate) fn has_metadata(db: &Connection) -> Result<bool> {
    if !schema(db, false)? {
        return Ok(false);
    }
    sql(db.query_row("SELECT EXISTS(SELECT 1 FROM main.p4_credential_slots) OR EXISTS(SELECT 1 FROM main.p4_credential_gc)",[],|r|r.get(0)))
}
/// Metadata only; never reads an OS credential. `occupied` also includes legacy/unbound
/// handles. Call inside the caller's read snapshot or its IMMEDIATE mutation transaction.
pub(crate) fn profile_slot(
    db: &Connection,
    scope: &CredentialScope,
    target: Option<&CredentialTarget>,
) -> Result<(Status, bool, bool)> {
    owner(db, scope)?;
    if !schema(db, false)? {
        return Ok((Status::default(), false, false));
    }
    validate_install(db, scope)?;
    let row = slot(db, scope)?;
    let cleanup = pending(db, scope)?;
    let bound = row.handle.is_some()
        && target.is_some_and(|t| {
            row.origin.as_ref() == Some(&t.origin) && row.protocol.as_ref() == Some(&t.protocol_tag)
        });
    Ok((
        Status {
            revision: row.revision,
            has_key: bound && !cleanup,
            cleanup_pending: cleanup,
        },
        row.handle.is_some() || cleanup,
        row.handle.is_some() && !bound,
    ))
}
fn owner(db: &Connection, s: &CredentialScope) -> Result<()> {
    let id: String = sql(db.query_row(
        "SELECT account_id FROM main.account_meta WHERE singleton=1",
        [],
        |r| r.get(0),
    ))?;
    if id != s.account {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    Ok(())
}
/// Null handle is a durable tombstone. Absence of a row is revision zero.
#[derive(Default)]
struct Slot {
    revision: u64,
    origin: Option<String>,
    protocol: Option<String>,
    handle: Option<String>,
}
fn valid_handle(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && s.bytes().any(|b| b != b'0')
}
fn fresh_handle() -> Result<String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
    let n = u128::from_be_bytes(b);
    if n == 0 {
        return Err(ec::INTERNAL_UNAVAILABLE);
    }
    Ok(format!("{n:032x}"))
}
fn slot(db: &Connection, s: &CredentialScope) -> Result<Slot> {
    let row=sql(db.query_row("SELECT revision,origin,protocol,handle FROM main.p4_credential_slots WHERE account=?1 AND installation=?2 AND service=?3",s.params(),|r|Ok(Slot{revision:r.get(0)?,origin:r.get(1)?,protocol:r.get(2)?,handle:r.get(3)?})).optional())?;
    if row
        .as_ref()
        .is_some_and(|r| r.revision == 0 || r.handle.as_ref().is_some_and(|h| !valid_handle(h)))
    {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(row.unwrap_or_default())
}
fn pending(db: &Connection, s: &CredentialScope) -> Result<bool> {
    sql(db.query_row("SELECT EXISTS(SELECT 1 FROM main.p4_credential_gc WHERE account=?1 AND installation=?2 AND service=?3)",s.params(),|r|r.get(0)))
}
fn validate_install(db: &Connection, s: &CredentialScope) -> Result<()> {
    let foreign:bool=sql(db.query_row("SELECT EXISTS(SELECT 1 FROM main.p4_credential_slots WHERE account!=?1 OR installation!=?2) OR EXISTS(SELECT 1 FROM main.p4_credential_gc WHERE account!=?1 OR installation!=?2)",[s.account.as_str(),s.installation.as_str()],|r|r.get(0)))?;
    if foreign {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    Ok(())
}
fn same_revision(r: &Slot, expected: u64) -> Result<()> {
    if r.revision != expected {
        Err(ec::RECORD_REVISION_CONFLICT)
    } else {
        Ok(())
    }
}
fn next_revision(v: u64) -> Result<u64> {
    v.checked_add(1)
        .filter(|v| *v <= i64::MAX as u64)
        .ok_or(ec::RECORD_REVISION_CONFLICT)
}
fn enqueue(db: &Connection, s: &CredentialScope, h: &str, intent: bool) -> Result<()> {
    if !valid_handle(h) {
        return Err(ec::STORAGE_FAILED);
    }
    sql(db.execute("INSERT INTO main.p4_credential_gc(handle,account,installation,service,intent) VALUES(?4,?1,?2,?3,?5)",params![s.account,s.installation,s.service,h,intent]))?;
    Ok(())
}
fn in_use(db: &Connection, h: &str) -> Result<bool> {
    sql(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.p4_credential_slots WHERE handle=?1)",
        [h],
        |r| r.get(0),
    ))
}
/// Called only with a SQLite IMMEDIATE write lock. Never remove a referenced key, even if
/// the journal itself is inconsistent. Journal rows are removed only after OS confirmation.
fn drain(
    db: &Connection,
    s: &CredentialScope,
    p: &mut impl SecretsProvider,
    g: &impl Fn() -> Result<()>,
) -> Result<()> {
    crate::weather_access::require_legacy_credential_scope(&s.service)?;
    let mut q=sql(db.prepare("SELECT handle FROM main.p4_credential_gc WHERE account=?1 AND installation=?2 AND service=?3 ORDER BY handle LIMIT 5"))?;
    let handles = sql(sql(q.query_map(s.params(), |r| r.get::<_, String>(0)))?
        .collect::<rusqlite::Result<Vec<_>>>())?;
    // An operation only creates one intent while its scope is otherwise quiescent. Also
    // tolerate an interrupted revoke; a large journal is corrupt, never bulk-delete.
    if handles.len() > 4 {
        return Err(ec::STORAGE_FAILED);
    }
    for h in handles {
        g()?;
        if !valid_handle(&h) || in_use(db, &h)? {
            return Err(ec::STORAGE_FAILED);
        }
        p.delete(&h)?;
        g()?;
        sql(db.execute("DELETE FROM main.p4_credential_gc WHERE handle=?4 AND account=?1 AND installation=?2 AND service=?3",params![s.account,s.installation,s.service,h]))?;
    }
    Ok(())
}
pub(crate) fn recover(
    db: &mut Connection,
    s: &CredentialScope,
    p: &mut impl SecretsProvider,
    g: impl Fn() -> Result<()>,
) -> Result<()> {
    crate::weather_access::require_legacy_credential_scope(&s.service)?;
    g()?;
    let tx = sql(db.transaction_with_behavior(TransactionBehavior::Immediate))?;
    owner(&tx, s)?;
    if schema(&tx, false)? {
        validate_install(&tx, s)?;
        drain(&tx, s, p, &g)?
    }
    g()?;
    sql(tx.commit())?;
    g()
}
/// A handle is disclosed to the OS implementation only after native scope and active slot
/// checks. The type cannot be constructed by a sibling, IPC, or a raw string caller.
pub(super) struct ReadPermit<'a>(&'a str);
impl ReadPermit<'_> {
    pub(super) fn handle(&self) -> &str {
        self.0
    }
}
pub(super) trait SendSecretsProvider {
    fn read_authorized(&mut self, permit: &ReadPermit<'_>) -> Result<Zeroizing<Vec<u8>>>;
}

/// Never Debug, Clone, Serialize, or a command return type. Consuming it compares the
/// complete confirmed stamp and exact credential recipient again before producing bytes.
pub(crate) struct SendSecret {
    stamp: RequestStamp,
    target: CredentialTarget,
    bytes: Zeroizing<Vec<u8>>,
}
impl SendSecret {
    pub(super) fn consume_for(
        self,
        stamp: &RequestStamp,
        recipient: &ServiceTarget,
    ) -> Result<Zeroizing<Vec<u8>>> {
        if self.stamp != *stamp
            || stamp.expires_at <= std::time::Instant::now()
            || self.target
                != CredentialTarget::for_service(recipient, stamp.binding.endpoint_revision)?
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(self.bytes)
    }
}

fn header_token(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.len() <= 2560 && bytes.iter().all(|b| (0x21..=0x7e).contains(b))
}

/// Evaluated from fresh autocommit state BOTH before and after a vault read. Do not hold a
/// SQL writer transaction (or perform network I/O) while waiting for the OS credential store.
#[derive(Clone, Copy)]
enum SendUse {
    AccountProbe,
    MemberAnalysis,
}

fn validate_send_scope(
    use_case: SendUse,
    scope: &CredentialScope,
    origin: &str,
    stamp: &RequestStamp,
) -> Result<()> {
    let b = &stamp.binding;
    let account = match (use_case, &b.actor, b.purpose, stamp.payload) {
        (
            SendUse::AccountProbe,
            Authority::Account { account, .. },
            Purpose::AiModelTest,
            Payload::SyntheticProbe,
        ) => *account,
        (
            SendUse::MemberAnalysis,
            Authority::Member { account, .. },
            Purpose::AiAnalysis,
            Payload::ConfirmedFacts,
        ) => *account,
        _ => return Err(ec::AI_PERMISSION_DENIED),
    };
    if stamp.task_id == 0
        || stamp.request_digest == [0; 32]
        || stamp.expires_at <= std::time::Instant::now()
        || b.consent_revision == 0
        || b.endpoint_revision == 0
        || scope.account != format!("{account:032x}")
        || scope.installation != format!("{:032x}", b.installation)
        || scope.service != format!("{:032x}", b.service)
        || !matches!(&b.target, Target::Service(o) if o == origin)
    {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    Ok(())
}

fn active_send_handle(
    db: &mut Connection,
    scope: &CredentialScope,
    target: &CredentialTarget,
    stamp: &RequestStamp,
    use_case: SendUse,
) -> Result<String> {
    crate::weather_access::require_legacy_credential_scope(&scope.service)?;
    let b = &stamp.binding;
    validate_send_scope(use_case, scope, &target.origin, stamp)?;
    if !target.send_bound || b.secret_revision == 0 {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let tx = sql(db.transaction())?;
    owner(&tx, scope)?;
    if !schema(&tx, false)? {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    validate_install(&tx, scope)?;
    let row = slot(&tx, scope)?;
    if row.revision != b.secret_revision
        || row.origin.as_ref() != Some(&target.origin)
        || row.protocol.as_ref() != Some(&target.protocol_tag)
        || pending(&tx, scope)?
    {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let handle = row.handle.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
    sql(tx.commit())?;
    Ok(handle)
}

pub(super) fn verify_probe_slot(
    db: &mut Connection,
    scope: &CredentialScope,
    recipient: &ServiceTarget,
    stamp: &RequestStamp,
) -> Result<()> {
    let target = CredentialTarget::for_service(recipient, stamp.binding.endpoint_revision)?;
    active_send_handle(db, scope, &target, stamp, SendUse::AccountProbe).map(|_| ())
}

/// NoKey still checks an exact, unoccupied slot revision, including revoke tombstones.
/// Metadata only: this path has no OS-reader argument and does not create a schema or slot.
pub(super) fn verify_analysis_slot(
    db: &mut Connection,
    scope: &CredentialScope,
    recipient: &ServiceTarget,
    actor: &super::account_credentials::AnalysisActor<'_>,
    slot_revision: u64,
) -> Result<()> {
    let stamp = actor.stamp();
    if recipient.auth_kind() == AuthKind::NoKey {
        validate_send_scope(SendUse::MemberAnalysis, scope, recipient.origin(), stamp)?;
        if stamp.binding.secret_revision != 0 {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let tx = sql(db.transaction())?;
        let (status, occupied, _) = profile_slot(&tx, scope, None)?;
        if occupied || status.revision != slot_revision {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        return sql(tx.commit());
    }
    if slot_revision != stamp.binding.secret_revision {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let target = CredentialTarget::for_service(recipient, stamp.binding.endpoint_revision)?;
    active_send_handle(db, scope, &target, stamp, SendUse::MemberAnalysis).map(|_| ())
}

pub(super) fn for_probe(
    db: &mut Connection,
    scope: &CredentialScope,
    recipient: &ServiceTarget,
    stamp: &RequestStamp,
    provider: &mut impl SendSecretsProvider,
    gate: impl Fn() -> Result<()>,
) -> Result<SendSecret> {
    for_authorized_send(
        db,
        scope,
        recipient,
        stamp,
        provider,
        gate,
        SendUse::AccountProbe,
    )
}

pub(super) fn for_analysis(
    db: &mut Connection,
    scope: &CredentialScope,
    recipient: &ServiceTarget,
    actor: &super::account_credentials::AnalysisActor<'_>,
    provider: &mut impl SendSecretsProvider,
    gate: impl Fn() -> Result<()>,
) -> Result<SendSecret> {
    for_authorized_send(
        db,
        scope,
        recipient,
        actor.stamp(),
        provider,
        gate,
        SendUse::MemberAnalysis,
    )
}

fn for_authorized_send(
    db: &mut Connection,
    scope: &CredentialScope,
    recipient: &ServiceTarget,
    stamp: &RequestStamp,
    provider: &mut impl SendSecretsProvider,
    gate: impl Fn() -> Result<()>,
    use_case: SendUse,
) -> Result<SendSecret> {
    crate::weather_access::require_legacy_credential_scope(&scope.service)?;
    gate()?;
    let target = CredentialTarget::for_service(recipient, stamp.binding.endpoint_revision)?;
    let handle = active_send_handle(db, scope, &target, stamp, use_case)?;
    gate()?;
    let value = provider.read_authorized(&ReadPermit(&handle));
    gate()?; // even an OS error must not report for a different/past authority
    let bytes = value?;
    if !header_token(&bytes) {
        return Err(ec::INPUT_INVALID);
    }
    if active_send_handle(db, scope, &target, stamp, use_case)? != handle {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    gate()?;
    Ok(SendSecret {
        bytes,
        target,
        stamp: stamp.clone(),
    })
}

#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        feature = "p4-weather-credentials-candidate"
    )
))]
mod weather_access {
    use super::*;
    use crate::network_policy::jobs::WeatherKeyPermit;
    use crate::p4_weather_credentials::WeatherCredentialProvider;
    /// Independent sealed OS-handle permit, issued only by the weather read route.
    /// Existing AI SendSecretsProvider and its permit constructors remain unchanged.
    pub(crate) struct WeatherVaultReadPermit<'a>(&'a str);
    impl WeatherVaultReadPermit<'_> {
        #[cfg(test)]
        pub(crate) fn handle(&self) -> &str {
            self.0
        }
    }
    pub(crate) trait WeatherSecretsProvider {
        fn read_weather_authorized(
            &mut self,
            permit: &WeatherVaultReadPermit<'_>,
        ) -> Result<Zeroizing<Vec<u8>>>;
    }
    impl WeatherSecretsProvider for crate::network_policy::windows_credentials::WindowsCredentials {
        fn read_weather_authorized(
            &mut self,
            permit: &WeatherVaultReadPermit<'_>,
        ) -> Result<Zeroizing<Vec<u8>>> {
            crate::require_legacy_weather_access()?;
            // The low-level OS vault bridge receives only the already authorized opaque
            // handle. A weather permit is minted by a different route; no AI scope
            // predicate, ReadPermit constructor or SendSecret contract is broadened.
            self.read_authorized(&ReadPermit(permit.0))
        }
    }

    fn valid_weather_key(bytes: &[u8]) -> bool {
        !bytes.is_empty() && bytes.len() <= 128 && bytes.iter().all(u8::is_ascii_alphanumeric)
    }
    fn weather_target(
        provider: WeatherCredentialProvider,
        host: &str,
        stamp: &RequestStamp,
    ) -> Result<CredentialTarget> {
        crate::require_legacy_weather_access()?;
        let b = &stamp.binding;
        provider.validate_host(host)?;
        if b.purpose != Purpose::WeatherCredentialedQuery
            || stamp.payload != Payload::PublicCity
            || stamp.task_id == 0
            || stamp.request_digest == [0; 32]
            || b.service != provider.service()
            || b.installation == 0
            || b.secret_revision == 0
            || b.endpoint_revision == 0
            || b.consent_revision == 0
            || !matches!(&b.actor,Authority::Account{account,principal,policy_revision,..}
            if *account!=0 && *principal!=0 && *policy_revision==b.consent_revision)
            || !matches!(&b.target,Target::Service(origin) if origin==&format!("https://{host}"))
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if Instant::now() >= stamp.expires_at {
            return Err(ec::AI_TIMEOUT);
        }
        CredentialTarget::for_weather(provider, host, b.endpoint_revision)
    }
    use std::time::Instant;

    fn weather_handle(
        db: &mut Connection,
        scope: &CredentialScope,
        provider: WeatherCredentialProvider,
        host: &str,
        stamp: &RequestStamp,
    ) -> Result<String> {
        crate::require_legacy_weather_access()?;
        let b = &stamp.binding;
        let target = weather_target(provider, host, stamp)?;
        let Authority::Account { account, .. } = b.actor else {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        if scope.account != format!("{account:032x}")
            || scope.installation != format!("{:032x}", b.installation)
            || scope.service != format!("{:032x}", b.service)
            || target.send_bound
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let tx = sql(db.transaction())?;
        owner(&tx, scope)?;
        if !schema(&tx, false)? {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        validate_install(&tx, scope)?;
        let row = slot(&tx, scope)?;
        if row.revision != b.secret_revision
            || row.origin.as_ref() != Some(&target.origin)
            || row.protocol.as_ref() != Some(&target.protocol_tag)
            || pending(&tx, scope)?
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let handle = row.handle.ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        sql(tx.commit())?;
        Ok(handle)
    }
    /// Holds only single-use weather bytes, exact approved stamp, recipient and fixed
    /// deadline. Neither cloneable, logged nor serializable. Sender must re-check its
    /// current native transport policy and quota immediately before using these bytes.
    pub(crate) struct WeatherSendSecret {
        stamp: RequestStamp,
        target: CredentialTarget,
        deadline: Instant,
        bytes: Zeroizing<Vec<u8>>,
    }
    impl WeatherSendSecret {
        pub(in crate::network_policy) fn consume_for(
            self,
            stamp: &RequestStamp,
            provider: WeatherCredentialProvider,
            host: &str,
        ) -> Result<Zeroizing<Vec<u8>>> {
            crate::require_legacy_weather_access()?;
            if self.stamp != *stamp || self.target != weather_target(provider, host, stamp)? {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            if Instant::now() >= self.deadline {
                return Err(ec::AI_TIMEOUT);
            }
            Ok(self.bytes)
        }
        #[cfg(test)]
        pub(crate) fn test_consume_for(
            self,
            stamp: &RequestStamp,
            provider: WeatherCredentialProvider,
            host: &str,
        ) -> Result<Zeroizing<Vec<u8>>> {
            self.consume_for(stamp, provider, host)
        }
        #[cfg(test)]
        pub(crate) fn synthetic_for_test(
            permit: WeatherKeyPermit,
            stamp: &RequestStamp,
            provider: WeatherCredentialProvider,
            host: &str,
            bytes: Zeroizing<Vec<u8>>,
        ) -> Result<Self> {
            let deadline = permit.consume_for(stamp)?;
            let target = weather_target(provider, host, stamp)?;
            if !valid_weather_key(&bytes) {
                return Err(ec::INPUT_INVALID);
            }
            Ok(Self {
                stamp: stamp.clone(),
                target,
                deadline,
                bytes,
            })
        }
    }

    /// Weather-only active slot read. No long SQLite transaction held across the
    /// OS operation. Re-read exact same handle and native profile/policy after the
    /// read (including errors); cancellation and revocation suppress delivery.
    pub(crate) fn read_weather_secret(
        db: &mut Connection,
        scope: &CredentialScope,
        provider: WeatherCredentialProvider,
        host: &str,
        stamp: &RequestStamp,
        permit: WeatherKeyPermit,
        reader: &mut impl WeatherSecretsProvider,
        gate: impl Fn() -> Result<()>,
        profile: impl Fn(&Connection) -> Result<()>,
    ) -> Result<WeatherSendSecret> {
        crate::require_legacy_weather_access()?;
        let deadline = permit.consume_for(stamp)?;
        let check = || {
            gate()?;
            if Instant::now() >= deadline {
                return Err(ec::AI_TIMEOUT);
            }
            Ok(())
        };
        check()?;
        let target = weather_target(provider, host, stamp)?;
        profile(db)?;
        let handle = weather_handle(db, scope, provider, host, stamp)?;
        check()?;
        let value = reader.read_weather_authorized(&WeatherVaultReadPermit(&handle));
        check()?;
        profile(db)?;
        if weather_handle(db, scope, provider, host, stamp)? != handle {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        check()?;
        let bytes = value?;
        if !valid_weather_key(&bytes) {
            return Err(ec::INPUT_INVALID);
        }
        Ok(WeatherSendSecret {
            stamp: stamp.clone(),
            target,
            deadline,
            bytes,
        })
    }
}
#[cfg(test)]
pub(crate) use weather_access::WeatherVaultReadPermit;
#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        feature = "p4-weather-credentials-candidate"
    )
))]
pub(crate) use weather_access::{read_weather_secret, WeatherSecretsProvider, WeatherSendSecret};

pub(crate) fn status(
    db: &mut Connection,
    s: &CredentialScope,
    t: &CredentialTarget,
    p: &mut impl SecretsProvider,
    g: impl Fn() -> Result<()>,
) -> Result<Status> {
    crate::weather_access::require_legacy_credential_scope(&s.service)?;
    g()?;
    let tx = sql(db.transaction())?;
    owner(&tx, s)?;
    let mut out = Status::default();
    if schema(&tx, false)? {
        validate_install(&tx, s)?;
        let r = slot(&tx, s)?;
        out.revision = r.revision;
        out.cleanup_pending = pending(&tx, s)?;
        if !out.cleanup_pending
            && r.origin.as_deref() == Some(&t.origin)
            && r.protocol.as_deref() == Some(t.protocol_tag.as_str())
        {
            let h = r.handle.as_deref().ok_or(ec::STORAGE_FAILED)?;
            g()?;
            if !p.contains(h)? {
                return Err(ec::STORAGE_FAILED);
            }
            out.has_key = true;
        }
    }
    sql(tx.commit())?;
    g()?;
    Ok(out)
}

pub(crate) fn save(
    db: &mut Connection,
    s: &CredentialScope,
    t: &CredentialTarget,
    expected: u64,
    secret: Zeroizing<Vec<u8>>,
    p: &mut impl SecretsProvider,
    g: impl Fn() -> Result<()>,
) -> Result<Status> {
    save_checked(db, s, t, expected, secret, p, g, |_| Ok(()))
}

pub(crate) fn save_checked(
    db: &mut Connection,
    s: &CredentialScope,
    t: &CredentialTarget,
    expected: u64,
    secret: Zeroizing<Vec<u8>>,
    p: &mut impl SecretsProvider,
    g: impl Fn() -> Result<()>,
    profile: impl Fn(&Connection) -> Result<()>,
) -> Result<Status> {
    crate::weather_access::require_legacy_credential_scope(&s.service)?;
    g()?;
    if secret.is_empty() || secret.len() > 2560 || (t.send_bound && !header_token(&secret)) {
        return Err(ec::INPUT_INVALID);
    }
    let next = next_revision(expected)?;
    let h = fresh_handle()?;
    // Persist an unreferenced intent before any OS write. A second real SQLite connection
    // can reap it in the gap; the writer *must* regain the DB lease and verify its intent.
    {
        let tx = sql(db.transaction_with_behavior(TransactionBehavior::Immediate))?;
        owner(&tx, s)?;
        profile(&tx)?;
        schema(&tx, true)?;
        validate_install(&tx, s)?;
        same_revision(&slot(&tx, s)?, expected)?;
        drain(&tx, s, p, &g)?;
        g()?;
        if in_use(&tx, &h)? || p.contains(&h)? {
            return Err(ec::OPERATION_CONFLICT);
        }
        enqueue(&tx, s, &h, true)?;
        g()?;
        sql(tx.commit())?;
    }
    g()?;
    let tx = sql(db.transaction_with_behavior(TransactionBehavior::Immediate))?;
    owner(&tx, s)?;
    profile(&tx)?;
    if !schema(&tx, false)? {
        return Err(ec::STORAGE_FAILED);
    }
    validate_install(&tx, s)?;
    let previous = slot(&tx, s)?;
    same_revision(&previous, expected)?;
    let owns:bool=sql(tx.query_row("SELECT EXISTS(SELECT 1 FROM main.p4_credential_gc WHERE handle=?4 AND account=?1 AND installation=?2 AND service=?3 AND intent=1)",params![s.account,s.installation,s.service,h],|r|r.get(0)))?;
    if !owns {
        return Err(ec::OPERATION_CONFLICT);
    }
    if in_use(&tx, &h)? {
        return Err(ec::STORAGE_FAILED);
    }
    if p.contains(&h)? {
        // Never overwrite/delete an existing OS item if this writer hasn't created it.
        forget(&tx, s, &h)?;
        sql(tx.commit())?;
        g()?;
        return Err(ec::OPERATION_CONFLICT);
    }
    g()?;
    // OS writes may succeed while reporting an error. Leave the intent durable if cleanup
    // is not confirmed. Never eagerly delete a new item after an ambiguous database commit.
    let wrote = p.write(&h, &secret);
    drop(secret);
    if wrote == Err(ec::OPERATION_CONFLICT) {
        // Provider observed a pre-existing target and did NOT write: do not delete it.
        forget(&tx, s, &h)?;
        sql(tx.commit())?;
        g()?;
        return Err(ec::OPERATION_CONFLICT);
    }
    let publication = (|| {
        wrote?;
        g()?;
        if !p.contains(&h)? {
            return Err(ec::STORAGE_FAILED);
        }
        let changed=sql(tx.execute("INSERT INTO main.p4_credential_slots(account,installation,service,revision,origin,protocol,handle)
            VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(account,installation,service) DO UPDATE SET revision=excluded.revision,origin=excluded.origin,protocol=excluded.protocol,handle=excluded.handle WHERE revision=?8",
            params![s.account,s.installation,s.service,next,t.origin,t.protocol_tag.as_str(),h,expected]))?;
        if changed != 1 {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if let Some(old) = previous.handle.as_deref() {
            enqueue(&tx, s, old, false)?
        }
        forget(&tx, s, &h)?;
        g()
    })();
    if let Err(e) = publication {
        // An explicit successful rollback proves that publication didn't happen.
        if tx.rollback().is_ok() {
            let _ = recover(db, s, p, &g);
        }
        return Err(e);
    }
    sql(tx.commit())?;
    finish(db, s, Some(t), next, p, &g)
}
fn forget(db: &Connection, s: &CredentialScope, h: &str) -> Result<()> {
    let n=sql(db.execute("DELETE FROM main.p4_credential_gc WHERE account=?1 AND installation=?2 AND service=?3 AND handle=?4",params![s.account,s.installation,s.service,h]))?;
    if n != 1 {
        return Err(ec::OPERATION_CONFLICT);
    }
    Ok(())
}
/// Revoke is not conditional on OS deletion succeeding. First commit the tombstone and
/// its cleanup marker atomically; rejected or unavailable OS deletion cannot resurrect it.
pub(crate) fn revoke(
    db: &mut Connection,
    s: &CredentialScope,
    expected: u64,
    p: &mut impl SecretsProvider,
    g: impl Fn() -> Result<()>,
) -> Result<Status> {
    revoke_checked(db, s, expected, p, g, |_| Ok(()))
}
pub(crate) fn revoke_checked(
    db: &mut Connection,
    s: &CredentialScope,
    expected: u64,
    p: &mut impl SecretsProvider,
    g: impl Fn() -> Result<()>,
    profile: impl Fn(&Connection) -> Result<()>,
) -> Result<Status> {
    crate::weather_access::require_legacy_credential_scope(&s.service)?;
    g()?;
    let tx = sql(db.transaction_with_behavior(TransactionBehavior::Immediate))?;
    owner(&tx, s)?;
    profile(&tx)?;
    let mut rev = expected;
    if schema(&tx, false)? {
        validate_install(&tx, s)?;
        let r = slot(&tx, s)?;
        same_revision(&r, expected)?;
        // Cancel a live, not-yet-published save atomically with the revision change.
        // Recovery after this commit may fail, but that writer can no longer activate it.
        let intents=sql(tx.execute("UPDATE main.p4_credential_gc SET intent=0 WHERE account=?1 AND installation=?2 AND service=?3 AND intent=1", s.params()))?;
        if r.handle.is_some() || intents > 0 {
            rev = next_revision(expected)?;
            let n=sql(tx.execute("INSERT INTO main.p4_credential_slots(account,installation,service,revision) VALUES(?1,?2,?3,?4)
               ON CONFLICT(account,installation,service) DO UPDATE SET revision=excluded.revision,origin=NULL,protocol=NULL,handle=NULL WHERE revision=?5",params![s.account,s.installation,s.service,rev,expected]))?;
            if n != 1 {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            if let Some(h) = r.handle {
                enqueue(&tx, s, &h, false)?
            }
        }
    } else if expected != 0 {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    g()?;
    sql(tx.commit())?;
    finish(db, s, None, rev, p, &g)
}
fn finish(
    db: &mut Connection,
    s: &CredentialScope,
    t: Option<&CredentialTarget>,
    rev: u64,
    p: &mut impl SecretsProvider,
    g: &impl Fn() -> Result<()>,
) -> Result<Status> {
    crate::weather_access::require_legacy_credential_scope(&s.service)?;
    g()?;
    // Committed metadata is not rolled back when OS cleanup fails. Report the pending
    // state, never a key ready for use; a failed guard is always surfaced on delivery.
    let cleanup = recover(db, s, p, g);
    g()?;
    let out = if let Some(t) = t {
        status(db, s, t, p, g)?
    } else {
        let tx = sql(db.transaction())?;
        owner(&tx, s)?;
        let out = if schema(&tx, false)? {
            validate_install(&tx, s)?;
            Status {
                revision: slot(&tx, s)?.revision,
                cleanup_pending: pending(&tx, s)?,
                has_key: false,
            }
        } else {
            Status::default()
        };
        sql(tx.commit())?;
        out
    };
    if out.revision != rev {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    if !out.cleanup_pending {
        cleanup?
    }
    g()?;
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, collections::BTreeMap, rc::Rc};

    #[derive(Default)]
    struct Fake {
        values: BTreeMap<String, Vec<u8>>,
        writes: Rc<Cell<usize>>,
        fail_delete: bool,
        fail_write_after_store: bool,
    }
    impl SecretsProvider for Fake {
        fn write(&mut self, h: &str, v: &[u8]) -> Result<()> {
            assert!(valid_handle(h) && !self.values.contains_key(h));
            self.values.insert(h.to_string(), v.to_vec());
            self.writes.set(self.writes.get() + 1);
            if self.fail_write_after_store {
                Err(ec::STORAGE_FAILED)
            } else {
                Ok(())
            }
        }
        fn delete(&mut self, h: &str) -> Result<()> {
            if self.fail_delete {
                return Err(ec::STORAGE_FAILED);
            }
            self.values.remove(h);
            Ok(())
        }
        fn contains(&mut self, h: &str) -> Result<bool> {
            Ok(self.values.contains_key(h))
        }
    }
    fn sql_fixture(db: &Connection) {
        db.execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER'; CREATE TABLE account_meta(singleton INTEGER PRIMARY KEY, account_id TEXT NOT NULL); INSERT INTO account_meta VALUES (1,'00000000000000000000000000000002');").unwrap();
        assert!(!db
            .query_row("PRAGMA cipher_version", [], |r| r.get::<_, String>(0))
            .unwrap()
            .is_empty());
    }
    fn fixture() -> (Connection, CredentialScope, CredentialTarget, Fake) {
        let db = Connection::open_in_memory().unwrap();
        sql_fixture(&db);
        (
            db,
            CredentialScope::new(1, 2, 3).unwrap(),
            tar("https://one.example"),
            Fake::default(),
        )
    }
    fn tar(s: &str) -> CredentialTarget {
        CredentialTarget::new(s, Protocol::Responses).unwrap()
    }
    fn guard() -> Result<()> {
        Ok(())
    }
    fn key() -> Zeroizing<Vec<u8>> {
        Zeroizing::new(b"SYNTHETIC-API-SENTINEL".to_vec())
    }

    #[test]
    fn shared_mode_preserves_both_legacy_scopes_and_pending_gc_while_ordinary_ai_works() -> Result<()> {
        use crate::p4_weather_credentials::WeatherCredentialProvider::{Qweather,Weatherapi};
        let (mut d, ai, ai_target, mut p)=fixture();
        let q=CredentialScope::new(1,2,Qweather.service())?;
        let w=CredentialScope::new(1,2,Weatherapi.service())?;
        let qt=CredentialTarget::for_weather(Qweather,"example.qweatherapi.com",1)?;
        let wt=CredentialTarget::for_weather(Weatherapi,"api.weatherapi.com",1)?;
        {
            let _fixture=crate::weather_access::legacy_fixture_scope();
            save(&mut d,&q,&qt,0,key(),&mut p,guard)?;
            save(&mut d,&w,&wt,0,key(),&mut p,guard)?;
            p.fail_delete=true;
            assert!(revoke(&mut d,&w,1,&mut p,guard)?.cleanup_pending);
            p.fail_delete=false;
        }
        let protected=p.values.clone();
        let before=p.writes.get();
        for (scope,target,revision) in [(&q,&qt,1),(&w,&wt,2)] {
            assert_eq!(save(&mut d,scope,target,revision,key(),&mut p,guard),Err(ec::INTERNAL_UNAVAILABLE));
            assert_eq!(revoke(&mut d,scope,revision,&mut p,guard),Err(ec::INTERNAL_UNAVAILABLE));
            assert_eq!(status(&mut d,scope,target,&mut p,guard),Err(ec::INTERNAL_UNAVAILABLE));
            assert_eq!(recover(&mut d,scope,&mut p,guard),Err(ec::INTERNAL_UNAVAILABLE));
        }
        assert_eq!(p.writes.get(),before);
        assert_eq!(p.values,protected);
        assert!(profile_slot(&d,&q,Some(&qt))?.0.has_key);
        assert!(profile_slot(&d,&w,Some(&wt))?.0.cleanup_pending);
        assert!(save(&mut d,&ai,&ai_target,0,key(),&mut p,guard)?.has_key);
        recover(&mut d,&ai,&mut p,guard)?;
        for (handle,bytes) in &protected {
            assert_eq!(p.values.get(handle),Some(bytes));
        }
        Ok(())
    }

    #[test]
    fn status_does_not_create_schema_and_checks_account() {
        let (mut d, s, t, mut p) = fixture();
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status::default()
        );
        let count: i64 = d
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name LIKE 'p4_credential_%'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
        let other = CredentialScope::new(1, 9, 3).unwrap();
        assert!(save(&mut d, &other, &t, 0, key(), &mut p, guard).is_err());
        assert_eq!(p.writes.get(), 0);
    }
    #[test]
    fn immutable_handle_and_target_change_use_revision_cas() {
        let (mut d, s, t, mut p) = fixture();
        assert_eq!(
            save(&mut d, &s, &t, 0, key(), &mut p, guard)
                .unwrap()
                .revision,
            1
        );
        let old = p.values.keys().next().unwrap().clone();
        let b = tar("https://two.example");
        assert!(!status(&mut d, &s, &b, &mut p, guard).unwrap().has_key);
        assert!(save(&mut d, &s, &b, 0, key(), &mut p, guard).is_err());
        assert_eq!(p.writes.get(), 1);
        let replaced = save(&mut d, &s, &b, 1, key(), &mut p, guard).unwrap();
        assert!(replaced.has_key && !replaced.cleanup_pending && replaced.revision == 2);
        assert_eq!(p.values.len(), 1);
        assert!(!p.values.contains_key(&old));
        assert!(!status(&mut d, &s, &t, &mut p, guard).unwrap().has_key);
        let same_origin = CredentialTarget::new("https://two.example", Protocol::Messages).unwrap();
        assert!(
            !status(&mut d, &s, &same_origin, &mut p, guard)
                .unwrap()
                .has_key
        );
        let other_install = CredentialScope::new(9, 2, 3).unwrap();
        assert_eq!(
            status(&mut d, &other_install, &b, &mut p, guard),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(
            recover(&mut d, &other_install, &mut p, guard),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        let other_service = CredentialScope::new(1, 2, 5).unwrap();
        assert!(
            !status(&mut d, &other_service, &b, &mut p, guard)
                .unwrap()
                .has_key
        );
    }
    #[test]
    fn delete_failure_stays_revoked_even_after_restart() {
        let (mut d, s, t, mut p) = fixture();
        save(&mut d, &s, &t, 0, key(), &mut p, guard).unwrap();
        p.fail_delete = true;
        let out = revoke(&mut d, &s, 1, &mut p, guard).unwrap();
        assert_eq!(
            out,
            Status {
                revision: 2,
                has_key: false,
                cleanup_pending: true
            }
        );
        assert!(!status(&mut d, &s, &t, &mut p, guard).unwrap().has_key);
        assert!(save(&mut d, &s, &t, 1, key(), &mut p, guard).is_err());
        assert!(recover(&mut d, &s, &mut p, guard).is_err());
        p.fail_delete = false;
        recover(&mut d, &s, &mut p, guard).unwrap();
        assert!(p.values.is_empty());
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status {
                revision: 2,
                ..Status::default()
            }
        );
        assert!(save(&mut d, &s, &t, 0, key(), &mut p, guard).is_err());
    }
    #[test]
    fn failed_provider_write_is_recovered_and_previous_revision_unmodified() {
        let (mut d, s, t, mut p) = fixture();
        save(&mut d, &s, &t, 0, key(), &mut p, guard).unwrap();
        p.fail_write_after_store = true;
        p.fail_delete = true;
        assert!(save(&mut d, &s, &t, 1, key(), &mut p, guard).is_err());
        let state = status(&mut d, &s, &t, &mut p, guard).unwrap();
        assert_eq!(
            state,
            Status {
                revision: 1,
                has_key: false,
                cleanup_pending: true
            }
        );
        assert_eq!(p.values.len(), 2);
        p.fail_delete = false;
        recover(&mut d, &s, &mut p, guard).unwrap();
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status {
                revision: 1,
                has_key: true,
                cleanup_pending: false
            }
        );
        assert_eq!(p.values.len(), 1);
    }
    #[test]
    fn revoke_during_write_prevents_publication_and_recovery_is_scoped() {
        let (mut d, s, t, mut p) = fixture();
        let n = p.writes.clone();
        assert!(save(&mut d, &s, &t, 0, key(), &mut p, || if n.get() == 0 {
            Ok(())
        } else {
            Err(ec::SESSION_LOCKED)
        })
        .is_err());
        let other = CredentialScope::new(1, 2, 4).unwrap();
        let num = p.values.len();
        recover(&mut d, &other, &mut p, guard).unwrap();
        assert_eq!(p.values.len(), num);
        recover(&mut d, &s, &mut p, guard).unwrap();
        assert!(p.values.is_empty());
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status::default()
        );
    }
    #[test]
    fn schema_drift_and_noncanonical_targets_fail_closed() {
        let (mut d, s, t, mut p) = fixture();
        d.execute_batch("CREATE TABLE p4_credential_slots(dummy TEXT)")
            .unwrap();
        assert!(save(&mut d, &s, &t, 0, key(), &mut p, guard).is_err());
        assert_eq!(p.writes.get(), 0);
        for wrong in [
            "https://name:secret@one.example",
            "https://one.example/v1",
            "https://ONE.example",
            "https://one.example:443",
            "https://one.example?q=1",
            "http://lan.example",
            "file:///a",
            "https://one.example/",
        ] {
            assert!(CredentialTarget::new(wrong, Protocol::Responses).is_err());
        }
        assert!(CredentialTarget::new("http://127.0.0.1:1234", Protocol::ChatCompletions).is_ok());
    }

    #[test]
    fn encrypted_file_reopens_with_tombstone_and_never_stores_secret_in_metadata() {
        let id = fresh_handle().unwrap();
        let file = std::env::temp_dir().join(format!("healthdesk-e1b-fixture-{id}.db"));
        let mut d = Connection::open(&file).unwrap();
        sql_fixture(&d);
        let s = CredentialScope::new(1, 2, 3).unwrap();
        let t = tar("https://one.example");
        let mut p = Fake::default();
        save(&mut d, &s, &t, 0, key(), &mut p, guard).unwrap();
        let rows:String=d.query_row("SELECT account||installation||service||revision||origin||protocol||handle FROM p4_credential_slots",[],|r|r.get(0)).unwrap();
        assert!(!rows.contains("SYNTHETIC-API-SENTINEL"));
        p.fail_delete = true;
        revoke(&mut d, &s, 1, &mut p, guard).unwrap();
        drop(d);
        let bytes = std::fs::read(&file).unwrap();
        assert!(!bytes.starts_with(b"SQLite format 3"));
        let mut reopened = Connection::open(&file).unwrap();
        reopened
            .execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER'")
            .unwrap();
        assert_eq!(
            status(&mut reopened, &s, &t, &mut p, guard).unwrap(),
            Status {
                revision: 2,
                has_key: false,
                cleanup_pending: true
            }
        );
        p.fail_delete = false;
        recover(&mut reopened, &s, &mut p, guard).unwrap();
        assert!(p.values.is_empty());
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn collisions_leave_preexisting_provider_target_intact() {
        let (mut d, s, t, _) = fixture();
        #[derive(Default)]
        struct Collision {
            existing: Option<String>,
            deleted: usize,
        }
        impl SecretsProvider for Collision {
            fn contains(&mut self, h: &str) -> Result<bool> {
                Ok(self.existing.as_deref() == Some(h))
            }
            fn write(&mut self, h: &str, _: &[u8]) -> Result<()> {
                self.existing = Some(h.to_owned());
                Err(ec::OPERATION_CONFLICT)
            }
            fn delete(&mut self, _: &str) -> Result<()> {
                self.deleted += 1;
                Ok(())
            }
        }
        let mut p = Collision::default();
        assert_eq!(
            save(&mut d, &s, &t, 0, key(), &mut p, guard),
            Err(ec::OPERATION_CONFLICT)
        );
        assert_eq!(p.deleted, 0);
        assert!(p.existing.is_some());
        recover(&mut d, &s, &mut p, guard).unwrap();
        assert_eq!(p.deleted, 0);
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status::default()
        );
    }
    #[test]
    fn recovery_never_deletes_any_active_handle_or_another_services_pending_handle() {
        let (mut d, s, t, mut p) = fixture();
        save(&mut d, &s, &t, 0, key(), &mut p, guard).unwrap();
        let h = p.values.keys().next().unwrap().clone();
        let other = CredentialScope::new(1, 2, 8).unwrap();
        // Synthetic inconsistency: cannot convert another service's active handle to a delete target.
        enqueue(&d, &other, &h, false).unwrap();
        assert_eq!(
            recover(&mut d, &other, &mut p, guard),
            Err(ec::STORAGE_FAILED)
        );
        assert!(p.values.contains_key(&h));
        let orphan = fresh_handle().unwrap();
        p.write(&orphan, b"SYNTHETIC-ORPHAN").unwrap();
        enqueue(&d, &other, &orphan, true).unwrap();
        recover(&mut d, &s, &mut p, guard).unwrap();
        assert!(p.values.contains_key(&orphan));
    }
    #[test]
    fn crashed_initial_write_revoked_before_publish_advances_a_tombstone() {
        let (mut d, s, t, mut p) = fixture();
        assert!(!has_metadata(&d).unwrap());
        // Persist the same two durable crash cut points as save: intent, then provider write.
        let h = fresh_handle().unwrap();
        {
            let tx = d.transaction().unwrap();
            schema(&tx, true).unwrap();
            enqueue(&tx, &s, &h, true).unwrap();
            tx.commit().unwrap();
        }
        assert!(has_metadata(&d).unwrap());
        p.write(&h, &key()).unwrap();
        let out = revoke(&mut d, &s, 0, &mut p, guard).unwrap();
        assert_eq!(
            out,
            Status {
                revision: 1,
                has_key: false,
                cleanup_pending: false
            }
        );
        assert!(p.values.is_empty());
        assert_eq!(
            save(&mut d, &s, &t, 0, key(), &mut p, guard),
            Err(ec::RECORD_REVISION_CONFLICT)
        );
        assert!(has_metadata(&d).unwrap());
    }
    #[test]
    fn live_writer_cannot_write_if_second_connection_reaped_its_durable_intent() {
        let id = fresh_handle().unwrap();
        let file = std::env::temp_dir().join(format!("healthdesk-e1b-race-{id}.db"));
        let mut d = Connection::open(&file).unwrap();
        sql_fixture(&d);
        let peer = std::cell::RefCell::new(Connection::open(&file).unwrap());
        peer.borrow()
            .execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER'")
            .unwrap();
        peer.borrow()
            .busy_timeout(std::time::Duration::ZERO)
            .unwrap();
        let reaped = Cell::new(false);
        let s = CredentialScope::new(1, 2, 3).unwrap();
        let t = tar("https://one.example");
        let mut p = Fake::default();
        let res = save(&mut d, &s, &t, 0, key(), &mut p, || {
            if !reaped.get() && pending(&peer.borrow(), &s).unwrap_or(false) {
                recover(&mut peer.borrow_mut(), &s, &mut Fake::default(), guard).unwrap();
                reaped.set(true);
            }
            Ok(())
        });
        assert!(reaped.get());
        assert_eq!(res, Err(ec::OPERATION_CONFLICT));
        assert_eq!(p.writes.get(), 0);
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status::default()
        );
        drop(peer);
        drop(d);
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn second_connection_cannot_reap_during_provider_write_and_postcommit_lock_withholds_receipt() {
        let id = fresh_handle().unwrap();
        let file = std::env::temp_dir().join(format!("healthdesk-e1b-guard-{id}.db"));
        let mut d = Connection::open(&file).unwrap();
        sql_fixture(&d);
        let peer = std::cell::RefCell::new(Connection::open(&file).unwrap());
        peer.borrow()
            .execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER'")
            .unwrap();
        peer.borrow()
            .busy_timeout(std::time::Duration::ZERO)
            .unwrap();
        let s = CredentialScope::new(1, 2, 3).unwrap();
        let t = tar("https://one.example");
        let mut p = Fake::default();
        let n = p.writes.clone();
        let contended = Cell::new(false);
        let res = save(&mut d, &s, &t, 0, key(), &mut p, || {
            if n.get() > 0 && slot(&peer.borrow(), &s).is_ok_and(|r| r.revision == 1) {
                return Err(ec::SESSION_LOCKED);
            }
            if n.get() > 0 && !contended.get() {
                let got = recover(&mut peer.borrow_mut(), &s, &mut Fake::default(), guard);
                assert_eq!(got, Err(ec::STORAGE_FAILED));
                contended.set(true);
            }
            Ok(())
        });
        assert!(contended.get());
        assert_eq!(res, Err(ec::SESSION_LOCKED));
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard).unwrap(),
            Status {
                revision: 1,
                has_key: true,
                cleanup_pending: false
            }
        );
        assert_eq!(p.values.len(), 1);
        drop(peer);
        drop(d);
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn second_connection_revokes_staged_first_save_before_publication() {
        let file = std::env::temp_dir().join(format!(
            "healthdesk-e1b-revoke-{}.db",
            fresh_handle().unwrap()
        ));
        let mut d = Connection::open(&file).unwrap();
        sql_fixture(&d);
        let peer = std::cell::RefCell::new(Connection::open(&file).unwrap());
        peer.borrow()
            .execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER'")
            .unwrap();
        peer.borrow()
            .busy_timeout(std::time::Duration::ZERO)
            .unwrap();
        let revoked = Cell::new(false);
        let s = CredentialScope::new(1, 2, 3).unwrap();
        let t = tar("https://one.example");
        let mut p = Fake::default();
        let res = save(&mut d, &s, &t, 0, key(), &mut p, || {
            if !revoked.get() && pending(&peer.borrow(), &s).unwrap_or(false) {
                let mut unavailable = Fake {
                    fail_delete: true,
                    ..Fake::default()
                };
                let out = revoke(&mut peer.borrow_mut(), &s, 0, &mut unavailable, guard).unwrap();
                assert!(out.revision == 1 && out.cleanup_pending && !out.has_key);
                revoked.set(true);
            }
            Ok(())
        });
        assert!(revoked.get());
        assert_eq!(res, Err(ec::RECORD_REVISION_CONFLICT));
        assert_eq!(p.writes.get(), 0);
        let out = revoke(&mut d, &s, 1, &mut p, guard).unwrap();
        assert_eq!(out.revision, 1);
        assert!(!out.cleanup_pending);
        drop(peer);
        drop(d);
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn precondition_and_missing_physical_key_never_masquerade_as_saved() {
        let (mut d, s, t, mut p) = fixture();
        assert_eq!(
            save(&mut d, &s, &t, 0, key(), &mut p, || Err(ec::SESSION_LOCKED)),
            Err(ec::SESSION_LOCKED)
        );
        assert!(!has_metadata(&d).unwrap());
        assert_eq!(p.writes.get(), 0);
        for n in [0, 2561] {
            assert_eq!(
                save(&mut d, &s, &t, 0, Zeroizing::new(vec![1; n]), &mut p, guard),
                Err(ec::INPUT_INVALID)
            );
        }
        save(&mut d, &s, &t, 0, key(), &mut p, guard).unwrap();
        p.values.clear();
        assert_eq!(
            status(&mut d, &s, &t, &mut p, guard),
            Err(ec::STORAGE_FAILED)
        );
    }

    #[test]
    fn second_preflight_collision_retires_the_intent_even_if_grant_expires() {
        let (mut d, s, t, _) = fixture();
        struct Race {
            checks: Rc<Cell<u8>>,
            deleted: usize,
        }
        impl SecretsProvider for Race {
            fn contains(&mut self, _: &str) -> Result<bool> {
                self.checks.set(self.checks.get() + 1);
                Ok(self.checks.get() > 1)
            }
            fn write(&mut self, _: &str, _: &[u8]) -> Result<()> {
                unreachable!()
            }
            fn delete(&mut self, _: &str) -> Result<()> {
                self.deleted += 1;
                Ok(())
            }
        }
        let n = Rc::new(Cell::new(0));
        let mut p = Race {
            checks: n.clone(),
            deleted: 0,
        };
        assert!(save(&mut d, &s, &t, 0, key(), &mut p, || if n.get() > 1 {
            Err(ec::SESSION_LOCKED)
        } else {
            Ok(())
        })
        .is_err());
        recover(&mut d, &s, &mut p, guard).unwrap();
        assert_eq!(p.deleted, 0);
    }

    impl SendSecretsProvider for Fake {
        fn read_authorized(&mut self, permit: &ReadPermit<'_>) -> Result<Zeroizing<Vec<u8>>> {
            self.values
                .get(permit.handle())
                .cloned()
                .map(Zeroizing::new)
                .ok_or(ec::STORAGE_FAILED)
        }
    }
    fn profile(prefix: &str) -> ServiceTarget {
        use crate::p4_ai_registry::{configure_target, EndpointInput, CATALOG_VERSION};
        configure_target(
            CATALOG_VERSION,
            "custom",
            Protocol::Responses,
            AuthKind::Bearer,
            EndpointInput::Custom {
                origin: "https://one.example",
                prefix,
                class: NetworkClass::PublicHttps,
            },
        )
        .unwrap()
    }
    fn synthetic_stamp(p: &ServiceTarget) -> RequestStamp {
        let (_, mut stamp) = super::super::grants::test_request(Purpose::AiModelTest);
        stamp.binding.actor = Authority::Account {
            account: 2,
            principal: 3,
            generation: 4,
            policy_revision: 5,
        };
        stamp.binding.installation = 1;
        stamp.binding.service = 3;
        stamp.binding.secret_revision = 1;
        stamp.binding.endpoint_revision = 7;
        stamp.binding.target = Target::Service(p.origin().into());
        stamp.request_digest = p.synthetic_probe("fixture").unwrap().digest();
        stamp
    }
    #[test]
    fn send_scope_matches_every_recipient_component_and_frozen_request() {
        let (mut db, s, _, mut p) = fixture();
        let recipient = profile("/tenant/a");
        let stamp = synthetic_stamp(&recipient);
        let t = CredentialTarget::for_service(&recipient, 7).unwrap();
        save(&mut db, &s, &t, 0, key(), &mut p, guard).unwrap();
        let other = profile("/tenant/b");
        assert!(for_probe(&mut db, &s, &other, &stamp, &mut p, guard).is_err());
        let mut changed = stamp.clone();
        changed.binding.endpoint_revision += 1;
        assert!(for_probe(&mut db, &s, &recipient, &changed, &mut p, guard).is_err());
        changed = stamp.clone();
        changed.binding.service += 1;
        assert!(for_probe(&mut db, &s, &recipient, &changed, &mut p, guard).is_err());
        changed = stamp.clone();
        changed.binding.secret_revision += 1;
        assert!(for_probe(&mut db, &s, &recipient, &changed, &mut p, guard).is_err());
        changed = stamp.clone();
        changed.request_digest[0] ^= 1;
        let secret = for_probe(&mut db, &s, &recipient, &stamp, &mut p, guard).unwrap();
        assert!(secret.consume_for(&changed, &recipient).is_err());
        let secret = for_probe(&mut db, &s, &recipient, &stamp, &mut p, guard).unwrap();
        assert!(secret.consume_for(&stamp, &other).is_err());
        let secret = for_probe(&mut db, &s, &recipient, &stamp, &mut p, guard).unwrap();
        assert!(secret.consume_for(&stamp, &recipient).unwrap().as_slice() == key().as_slice());
    }

    #[test]
    fn legacy_or_revoked_pending_or_unsafe_key_cannot_be_used_by_a_probe() {
        let (mut db, s, legacy, mut p) = fixture();
        let recipient = profile("/v1");
        let mut stamp = synthetic_stamp(&recipient);
        save(&mut db, &s, &legacy, 0, key(), &mut p, guard).unwrap();
        assert!(for_probe(&mut db, &s, &recipient, &stamp, &mut p, guard).is_err());
        let t = CredentialTarget::for_service(&recipient, 7).unwrap();
        assert!(save(
            &mut db,
            &s,
            &t,
            1,
            Zeroizing::new(b"X\r\nOther: foo".to_vec()),
            &mut p,
            guard
        )
        .is_err());
        save(&mut db, &s, &t, 1, key(), &mut p, guard).unwrap();
        stamp.binding.secret_revision = 2;
        let h = fresh_handle().unwrap();
        enqueue(&db, &s, &h, true).unwrap();
        assert!(for_probe(&mut db, &s, &recipient, &stamp, &mut p, guard).is_err());
        forget(&db, &s, &h).unwrap();
        revoke(&mut db, &s, 2, &mut p, guard).unwrap();
        stamp.binding.secret_revision = 3;
        assert!(for_probe(&mut db, &s, &recipient, &stamp, &mut p, guard).is_err());
    }
    struct ProbeReader<F: FnMut() -> Result<Zeroizing<Vec<u8>>>>(F);
    impl<F: FnMut() -> Result<Zeroizing<Vec<u8>>>> SendSecretsProvider for ProbeReader<F> {
        fn read_authorized(&mut self, _: &ReadPermit<'_>) -> Result<Zeroizing<Vec<u8>>> {
            (self.0)()
        }
    }

    #[test]
    fn expiry_or_policy_change_at_os_read_withholds_bytes_and_never_echoes_upstream_data() {
        let (mut db, s, _, mut store) = fixture();
        let r = profile("/v1");
        let stamp = synthetic_stamp(&r);
        save(
            &mut db,
            &s,
            &CredentialTarget::for_service(&r, 7).unwrap(),
            0,
            key(),
            &mut store,
            guard,
        )
        .unwrap();
        let allowed = Cell::new(true);
        let count = Cell::new(0);
        let mut reader = ProbeReader(|| {
            count.set(count.get() + 1);
            allowed.set(false);
            Ok(key())
        });
        let gate = || {
            if allowed.get() {
                Ok(())
            } else {
                Err(ec::AI_AUTHORIZATION_CHANGED)
            }
        };
        assert!(matches!(
            for_probe(&mut db, &s, &r, &stamp, &mut reader, gate),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        assert!(for_probe(&mut db, &s, &r, &stamp, &mut reader, gate).is_err());
        allowed.set(true);
        for mutation in 0..5 {
            let mut stale = stamp.clone();
            match mutation {
                0 => stale.expires_at = std::time::Instant::now(),
                1 => stale.binding.installation += 1,
                2 => stale.binding.actor = Authority::Device,
                3 => stale.payload = Payload::ConfirmedFacts,
                _ => stale.binding.target = Target::Service("https://other.example".into()),
            }
            assert!(for_probe(&mut db, &s, &r, &stale, &mut reader, gate).is_err());
        }
        assert_eq!(count.get(), 1);
        let mut invalid = ProbeReader(|| Ok(Zeroizing::new(b"x\0y".to_vec())));
        assert!(matches!(
            for_probe(&mut db, &s, &r, &stamp, &mut invalid, gate),
            Err(ec::INPUT_INVALID)
        ));
        let mut missing = ProbeReader(|| Err(ec::STORAGE_FAILED));
        assert!(matches!(
            for_probe(&mut db, &s, &r, &stamp, &mut missing, gate),
            Err(ec::STORAGE_FAILED)
        ));
    }

    #[test]
    fn second_sqlcipher_connection_revokes_during_os_read_and_suppresses_result() {
        let file = std::env::temp_dir().join(format!("p4-e3a2-{}.sqlite", fresh_handle().unwrap()));
        let mut db = Connection::open(&file).unwrap();
        sql_fixture(&db);
        let scope = CredentialScope::new(1, 2, 3).unwrap();
        let recipient = profile("/v1");
        let stamp = synthetic_stamp(&recipient);
        let target = CredentialTarget::for_service(&recipient, 7).unwrap();
        let mut provider = Fake::default();
        save(&mut db, &scope, &target, 0, key(), &mut provider, guard).unwrap();
        let mut writer = Connection::open(&file).unwrap();
        writer
            .execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER';")
            .unwrap();
        let mut reader = ProbeReader(|| {
            revoke(&mut writer, &scope, 1, &mut provider, guard)?;
            Ok(key())
        });
        assert!(matches!(
            for_probe(&mut db, &scope, &recipient, &stamp, &mut reader, guard),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        drop(writer);
        drop(db);
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn second_sqlcipher_connection_revokes_weather_slot_during_os_read() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        use crate::network_policy::{
            grants::{decide, test_request_for},
            jobs::JobIssuer,
        };
        use crate::p4_weather_credentials::WeatherCredentialProvider::Qweather;
        let file =
            std::env::temp_dir().join(format!("hd-weather-read-race-{}.sqlite", fresh_handle()?));
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let temp = Temp(file);
        let mut db = Connection::open(&temp.0).unwrap();
        sql_fixture(&db);
        let mut job = JobIssuer::new()?
            .create(Purpose::WeatherCredentialedQuery, std::time::Instant::now())?;
        let (mut current, mut stamp) =
            test_request_for(Purpose::WeatherCredentialedQuery, job.id());
        stamp.binding.actor = Authority::Account {
            account: 2,
            principal: 4,
            generation: 6,
            policy_revision: 14,
        };
        stamp.binding.installation = 1;
        stamp.binding.service = Qweather.service();
        stamp.binding.endpoint_revision = 1;
        stamp.binding.secret_revision = 1;
        stamp.binding.target = Target::Service("https://example.qweatherapi.com".into());
        current.binding = Some(stamp.binding.clone());
        current.confirmed = Some(stamp.clone());
        job.authorize(decide(&current, &stamp)?, &current)?;
        let (_, permit) = job
            .dispatch(&current, &stamp)?
            .test_weather_permit(&stamp)?;
        let scope = CredentialScope::new(1, 2, Qweather.service())?;
        let target = CredentialTarget::for_weather(Qweather, "example.qweatherapi.com", 1)?;
        let mut provider = Fake::default();
        save(
            &mut db,
            &scope,
            &target,
            0,
            Zeroizing::new(b"SyntheticWeather123".to_vec()),
            &mut provider,
            guard,
        )?;
        let mut writer = Connection::open(&temp.0).unwrap();
        writer
            .execute_batch("PRAGMA key='SYNTHETIC-TEST-CONTAINER';")
            .unwrap();
        struct WeatherReader<F: FnMut() -> Result<Zeroizing<Vec<u8>>>>(F);
        impl<F: FnMut() -> Result<Zeroizing<Vec<u8>>>> WeatherSecretsProvider for WeatherReader<F> {
            fn read_weather_authorized(
                &mut self,
                _: &WeatherVaultReadPermit<'_>,
            ) -> Result<Zeroizing<Vec<u8>>> {
                (self.0)()
            }
        }
        let read = Cell::new(0);
        let mut reader = WeatherReader(|| {
            read.set(read.get() + 1);
            revoke(&mut writer, &scope, 1, &mut provider, guard)?;
            Ok(Zeroizing::new(b"SyntheticWeather123".to_vec()))
        });
        assert!(matches!(
            read_weather_secret(
                &mut db,
                &scope,
                Qweather,
                "example.qweatherapi.com",
                &stamp,
                permit,
                &mut reader,
                guard,
                |_| Ok(())
            ),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        ));
        assert_eq!(read.get(), 1);
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn weather_administration_target_is_revision_bound_and_not_ai_send_bound() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    use crate::p4_weather_credentials::WeatherCredentialProvider::{Qweather, Weatherapi};
    let a = CredentialTarget::for_weather(Qweather, "example.qweatherapi.com", 1)?;
    let b = CredentialTarget::for_weather(Qweather, "example.qweatherapi.com", 2)?;
    let c = CredentialTarget::for_weather(Weatherapi, "api.weatherapi.com", 1)?;
    assert!(!a.send_bound && !b.send_bound && !c.send_bound);
    assert!(a != b && a != c);
    assert!(
        a != CredentialTarget::new("https://example.qweatherapi.com", Protocol::ChatCompletions)?
    );
    assert!(CredentialTarget::for_weather(Weatherapi, "other.example", 1).is_err());
    assert!(CredentialTarget::for_weather(Qweather, "example.qweatherapi.com", 0).is_err());
    Ok(())
}
