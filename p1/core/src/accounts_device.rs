//! R3 account-local trust only. Invoked by the explicitly enabled native receiver; never expose phone methods as WebView commands.
use super::*;
use crate::device_transport::VerifiedPeer;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const DENIED: &str = ec::DEVICE_BINDING_DENIED;
const EXPIRED: &str = ec::DEVICE_PAIR_EXPIRED;
const BAD: &str = ec::ACCOUNT_SCHEMA_UNSUPPORTED;
const WINDOW: Duration = Duration::from_secs(900);
const CHALLENGE: Duration = Duration::from_secs(300);
const MAX_BINDINGS: i64 = 512;
const COMPLETE_RETRY: Duration = Duration::from_secs(60);
// Explicit opt-in changes the version so an older v2 application will not write to this trust-enabled account.
const META:&str="CREATE TABLE r3_receiver(singleton INTEGER PRIMARY KEY CHECK(singleton=1),account TEXT NOT NULL,domain TEXT NOT NULL)";
const BIND:&str="CREATE TABLE r3_bindings(id TEXT PRIMARY KEY NOT NULL,device TEXT NOT NULL,verifier TEXT NOT NULL,slot TEXT NOT NULL,member TEXT NOT NULL,member_epoch INTEGER NOT NULL,scope_json TEXT NOT NULL,valid_from INTEGER NOT NULL,valid_until INTEGER NOT NULL,generation INTEGER NOT NULL CHECK(generation>0),status TEXT NOT NULL CHECK(status IN ('active','paused','withdrawn')),principal TEXT NOT NULL)";
fn hex_id(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn now() -> i64 {
    chrono::Utc::now().timestamp()
}
fn utc(v: i64) -> Result<String> {
    Ok(chrono::DateTime::from_timestamp(v, 0)
        .ok_or(BAD)?
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
}
fn timestamp(s: &str) -> Result<i64> {
    let d = chrono::DateTime::parse_from_rfc3339(s)
        .map_err(|_| ec::INPUT_INVALID)?
        .to_utc();
    if d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true) != s {
        return Err(ec::INPUT_INVALID);
    }
    Ok(d.timestamp_millis())
}
pub(super) fn valid_source(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-' | b':'))
}
pub(super) fn schema(db: &Connection, v: i64) -> Result<()> {
    let mut q=db.prepare("SELECT name,tbl_name,type,sql FROM sqlite_schema WHERE lower(name) GLOB 'r3_*' OR lower(tbl_name) GLOB 'r3_*' ORDER BY name").storage()?;
    let rows = q
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })
        .storage()?
        .collect::<rusqlite::Result<Vec<_>>>()
        .storage()?;
    if v == 2 {
        return if rows.is_empty() { Ok(()) } else { Err(BAD) };
    }
    if !matches!(v, 3 | 4) || rows.len() != 3 {
        return Err(BAD);
    }
    for (name, t, kind, sql) in rows {
        match (name.as_str(), t.as_str(), kind.as_str(), sql.as_deref()) {
            ("r3_receiver", "r3_receiver", "table", Some(x)) if x == META => {}
            ("r3_bindings", "r3_bindings", "table", Some(x)) if x == BIND => {}
            ("sqlite_autoindex_r3_bindings_1", "r3_bindings", "index", None) => {}
            _ => return Err(BAD),
        }
    }
    let (count,ok):(i64,i64)=db.query_row("SELECT count(*),count(CASE WHEN r.singleton=1 AND r.account=a.account_id AND length(domain)=32 AND domain NOT GLOB '*[^a-f0-9]*' THEN 1 END) FROM r3_receiver r JOIN account_meta a ON a.singleton=1",[],|r|Ok((r.get(0)?,r.get(1)?))).storage()?;
    let manual: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM r3_bindings WHERE json_extract(scope_json,'$.sourceNamespace')=?1)",
        [crate::ingest_contract::MANUAL_WEIGHT], |r| r.get(0)
    ).storage()?;
    if (count, ok) != (1, 1) || manual != (v == 4) {
        return Err(BAD);
    }
    Ok(())
}
fn domain(db: &Connection) -> Result<String> {
    db.query_row(
        "SELECT domain FROM r3_receiver WHERE singleton=1",
        [],
        |r| r.get(0),
    )
    .storage()
}
fn version(db: &Connection) -> Result<i64> {
    db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()
}
fn enable(db: &Connection, account: &str, g: &OperationGuard) -> Result<()> {
    let tx = immediate(db)?;
    let v = version(&tx)?;
    schema(&tx, v)?;
    if v == 2 {
        tx.execute_batch(META).storage()?;
        tx.execute_batch(BIND).storage()?;
        tx.execute(
            "INSERT INTO r3_receiver VALUES(1,?,?)",
            params![account, id()?],
        )
        .storage()?;
        tx.pragma_update(None, "user_version", 3).storage()?;
        schema(&tx, 3)?;
    }
    g.check()?;
    tx.commit().storage()?;
    g.check()
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceScopeInput {
    pub member_id: String,
    pub expected_revision: u32,
    pub mode: String,
    pub capture: String,
    pub source_namespace: String,
    pub source_instance: String,
    pub metrics: Vec<String>,
    pub from_utc: String,
    pub to_utc: String,
    pub one_time: bool,
    pub valid_days: u32,
    pub consent_confirmed: bool,
}
impl DeviceScopeInput {
    fn validate(&self) -> Result<()> {
        let allowed = match self.source_namespace.as_str() {
            crate::ingest_contract::MANUAL_WEIGHT if self.capture == "manual" => "weight",
            "fixture.scale" => "weight",
            "fixture.pedometer" => "steps",
            "fixture.sleep" => "sleep",
            _ => return Err(ec::INPUT_INVALID),
        };
        if !hex_id(&self.member_id, 32)
            || self.expected_revision == 0
            || !self.consent_confirmed
            || !valid_source(&self.source_instance)
            || self.metrics.len() != 1
            || self.metrics[0] != allowed
            || timestamp(&self.from_utc)? > timestamp(&self.to_utc)?
            || !matches!(self.mode.as_str(), "self" | "delegate")
            || !matches!(self.capture.as_str(), "system" | "manual" | "file")
            || self.mode == "delegate" && self.capture == "system"
            || !(1..=90).contains(&self.valid_days)
            || self.one_time && self.valid_days != 1
        {
            return Err(ec::INPUT_INVALID);
        }
        Ok(())
    }
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceBindingRow {
    pub binding_id: String,
    pub device_id: String,
    pub slot_id: String,
    pub member_id: String,
    pub mode: String,
    pub capture: String,
    pub source_namespace: String,
    pub source_instance: String,
    pub metrics: Vec<String>,
    pub from_utc: String,
    pub to_utc: String,
    pub one_time: bool,
    pub valid_until: String,
    pub generation: u32,
    pub status: String,
    pub peer_fingerprint: String,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevicePending {
    pub pairing_id: String,
    pub slot_id: String,
    pub peer_fingerprint: String,
    pub device_id: String,
    pub member_id: String,
    pub scope: DeviceScopeInput,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRegistry {
    pub account_id: String,
    pub desktop_id: String,
    pub window_open: bool,
    pub bindings: Vec<DeviceBindingRow>,
    pub pending: Option<DevicePending>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairOffer {
    pub request_id: String,
    pub desktop_id: String,
    pub challenge: String,
    pub expires_in_seconds: u32,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PhonePairPending {
    pub pairing_id: String,
    pub binding_id: String,
    pub generation: u32,
    pub expires_in_seconds: u32,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PhoneCredential {
    pub binding_id: String,
    pub generation: u32,
    pub credential: String,
    pub expires_in_seconds: u32,
}
pub(crate) enum PhoneRenewal {
    Issued(PhoneCredential),
    CurrentGeneration(u32),
}
#[derive(Clone)]
pub(crate) struct DeviceGrant {
    pub binding_id: String,
    pub account_id: String,
    pub generation: u32,
    pub device_id: String,
    pub slot_id: String,
    pub member_id: String,
    pub source_namespace: String,
    pub source_instance: String,
    pub mode: String,
    pub capture: String,
    pub metrics: Vec<String>,
    pub from_utc: String,
    pub to_utc: String,
    pub once: bool,
    pub valid_until: i64,
}
// Contains only a locator, never a credential. Its original approval and member epoch
// must still validate; losing it leaves exact-generation renew as a recovery path.
struct PairReceipt {
    pairing_id: String,
    binding_id: String,
    expires: Instant,
}
struct Challenge {
    binding_id: String,
    key: [u8; 32],
    id: String,
    expires: Instant,
    failures: u8,
    scope: DeviceScopeInput,
    epoch: u32,
    pending: Option<DevicePending>,
    approved: bool,
}
struct Window {
    _lease: SessionLease,
    expires: Instant,
    gate: crate::r3_delivery::R3Window,
}
impl Drop for Window {
    fn drop(&mut self) {
        self.gate.close();
    }
}
struct Token {
    verify: [u8; 32],
    generation: u32,
    expires: Instant,
}
#[derive(Default)]
pub(super) struct DeviceRuntime {
    window: Option<Window>,
    challenge: Option<Challenge>,
    completed: Option<PairReceipt>,
    tokens: HashMap<String, Token>,
}
impl DeviceRuntime {
    pub(super) fn clear_pair(&mut self) {
        self.challenge = None;
        self.completed = None;
    }
    pub(super) fn purge(&mut self) -> bool {
        self.purge_at(Instant::now())
    }
    pub(super) fn purge_at(&mut self, n: Instant) -> bool {
        if self
            .window
            .as_ref()
            .is_some_and(|w| w.expires <= n || w.gate.check().is_err())
        {
            *self = Self::default();
            return true;
        }
        if self.challenge.as_ref().is_some_and(|c| c.expires <= n) {
            self.challenge = None;
        }
        if self.completed.as_ref().is_some_and(|r| r.expires <= n) {
            self.completed = None;
        }
        self.tokens.retain(|_, t| t.expires > n);
        false
    }
    pub(super) fn has_credential(&self, id: &str, generation: u32) -> bool {
        let n = Instant::now();
        self.window
            .as_ref()
            .is_some_and(|w| w.expires > n && w.gate.check().is_ok())
            && self
                .tokens
                .get(id)
                .is_some_and(|t| t.expires > n && t.generation == generation)
    }
    fn issue(&mut self, g: &DeviceGrant) -> Result<PhoneCredential> {
        let w = self.window.as_ref().ok_or(DENIED)?;
        let n = Instant::now();
        let remaining = g
            .valid_until
            .checked_sub(now())
            .filter(|v| *v > 0)
            .ok_or(DENIED)? as u64;
        let seconds = remaining
            .min(900)
            .min(w.expires.saturating_duration_since(n).as_secs());
        if seconds == 0 {
            return Err(EXPIRED);
        }
        let credential = format!("{}{}", id()?, id()?);
        let verify = Sha256::digest(credential.as_bytes()).into();
        self.tokens.insert(
            g.binding_id.clone(),
            Token {
                verify,
                generation: g.generation,
                expires: n + Duration::from_secs(seconds),
            },
        );
        Ok(PhoneCredential {
            binding_id: g.binding_id.clone(),
            generation: g.generation,
            credential,
            expires_in_seconds: seconds as u32,
        })
    }
}
fn rguard(s: &SignedIn) -> Result<crate::r3_delivery::R3Window> {
    s.account_guard().check()?;
    let w = s.device.window.as_ref().ok_or(EXPIRED)?;
    w.gate.check()?;
    Ok(w.gate.clone())
}
#[allow(deprecated)] // Standard constant-time equality; never compare attacker-provided secrets directly.
fn verify(expected: &[u8; 32], secret: &[u8]) -> bool {
    ring::constant_time::verify_slices_are_equal(expected, &Sha256::digest(secret)).is_ok()
}
fn require_profile(vault: &Vault, member: &str) -> Result<()> {
    if vault.profile_available(member)? {
        Ok(())
    } else {
        Err(DENIED)
    }
}
fn target(db: &Connection, vault: &Vault, scope: &DeviceScopeInput) -> Result<u32> {
    require_profile(vault, &scope.member_id)?;
    let (rev, epoch): (u32, u32) = db
        .query_row(
            "SELECT revision,access_epoch FROM members WHERE id=? AND state='active'",
            [&scope.member_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .storage()?
        .ok_or(DENIED)?;
    if rev != scope.expected_revision {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    Ok(epoch)
}
fn fp(peer: &VerifiedPeer) -> Result<&str> {
    let v = peer.fingerprint();
    if hex_id(v, 64) {
        Ok(v)
    } else {
        Err(DENIED)
    }
}
fn lookup_device(db: &Connection, verifier: &str) -> Result<String> {
    db.query_row(
        "SELECT device FROM r3_bindings WHERE verifier=? LIMIT 1",
        [verifier],
        |r| r.get(0),
    )
    .optional()
    .storage()?
    .map(Ok)
    .unwrap_or_else(id)
}
const QUERY:&str="SELECT b.id,b.device,b.verifier,b.slot,b.member,b.scope_json,b.valid_from,b.valid_until,b.generation,b.status,b.member_epoch,m.state,m.access_epoch FROM r3_bindings b LEFT JOIN members m ON m.id=b.member";
fn row(
    r: &rusqlite::Row<'_>,
) -> rusqlite::Result<(
    String,
    String,
    String,
    String,
    String,
    String,
    i64,
    i64,
    u32,
    String,
    u32,
    Option<String>,
    Option<u32>,
)> {
    Ok((
        r.get(0)?,
        r.get(1)?,
        r.get(2)?,
        r.get(3)?,
        r.get(4)?,
        r.get(5)?,
        r.get(6)?,
        r.get(7)?,
        r.get(8)?,
        r.get(9)?,
        r.get(10)?,
        r.get(11)?,
        r.get(12)?,
    ))
}
type Raw = (
    String,
    String,
    String,
    String,
    String,
    String,
    i64,
    i64,
    u32,
    String,
    u32,
    Option<String>,
    Option<u32>,
);
fn decode(x: Raw) -> Result<DeviceBindingRow> {
    let (
        id,
        d,
        cert,
        slot,
        member,
        text,
        start,
        end,
        generation,
        state,
        epoch,
        member_state,
        current_epoch,
    ) = x;
    let s: DeviceScopeInput = serde_json::from_str(&text).map_err(|_| BAD)?;
    s.validate().map_err(|_| BAD)?;
    if s.member_id != member
        || ![&id, &d, &slot].iter().all(|x| hex_id(x, 32))
        || !hex_id(&cert, 64)
        || generation == 0
        || end <= start
        || end.checked_sub(start) != Some(i64::from(s.valid_days) * 86400)
    {
        return Err(BAD);
    }
    let status = if state == "withdrawn" {
        "withdrawn"
    } else if member_state.as_deref() != Some("active") || Some(epoch) != current_epoch {
        "invalidated"
    } else if now() >= end || now() < start {
        "expired"
    } else {
        &state
    };
    Ok(DeviceBindingRow {
        binding_id: id,
        device_id: d,
        peer_fingerprint: cert,
        slot_id: slot,
        member_id: member,
        mode: s.mode,
        capture: s.capture,
        source_namespace: s.source_namespace,
        source_instance: s.source_instance,
        metrics: s.metrics,
        from_utc: s.from_utc,
        to_utc: s.to_utc,
        one_time: s.one_time,
        valid_until: utc(end)?,
        generation,
        status: status.to_string(),
    })
}
pub(super) fn live_grant(
    db: &Connection,
    account: &str,
    id: &str,
    generation: u32,
) -> Result<DeviceGrant> {
    if !hex_id(id, 32) || !hex_id(account, 32) || generation == 0 || !matches!(version(db)?, 3 | 4) {
        return Err(DENIED);
    }
    let x = db
        .query_row(
            &format!(
                "{QUERY} JOIN r3_receiver rc ON rc.singleton=1 AND rc.account=?1 WHERE b.id=?2"
            ),
            params![account, id],
            row,
        )
        .optional()
        .storage()?
        .ok_or(DENIED)?;
    let end = x.7;
    let r = decode(x)?;
    if r.status != "active" || r.generation != generation {
        return Err(DENIED);
    }
    Ok(DeviceGrant {
        binding_id: r.binding_id,
        account_id: account.into(),
        generation,
        device_id: r.device_id,
        slot_id: r.slot_id,
        member_id: r.member_id,
        mode: r.mode,
        capture: r.capture,
        source_namespace: r.source_namespace,
        source_instance: r.source_instance,
        metrics: r.metrics,
        from_utc: r.from_utc,
        to_utc: r.to_utc,
        once: r.one_time,
        valid_until: end,
    })
}
pub(super) fn authorized(
    db: &Connection,
    rt: &DeviceRuntime,
    account: &str,
    p: &VerifiedPeer,
    credential: &str,
    id: &str,
    generation: u32,
) -> Result<DeviceGrant> {
    if !hex_id(credential, 64) || !rt.has_credential(id, generation) {
        return Err(DENIED);
    }
    let token = rt.tokens.get(id).ok_or(DENIED)?;
    if !verify(&token.verify, credential.as_bytes()) {
        return Err(DENIED);
    }
    let grant = live_grant(db, account, id, generation)?;
    prove(db, id, p)?;
    Ok(grant)
}
fn prove(db: &Connection, id: &str, p: &VerifiedPeer) -> Result<()> {
    let cert = fp(p)?;
    let ok: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM r3_bindings WHERE id=? AND verifier=?)",
            params![id, cert],
            |r| r.get(0),
        )
        .storage()?;
    if ok {
        Ok(())
    } else {
        Err(DENIED)
    }
}
fn no_misroute(db: &Connection, s: &DeviceScopeInput, cert: &str, slot: &str) -> Result<()> {
    // An old slot or undeclared system data source is never reassigned to another person, even after revocation.
    let bad:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM r3_bindings WHERE member<>?1 AND
 ((verifier=?2 AND slot=?3) OR (json_extract(scope_json,'$.sourceNamespace')=?4 AND json_extract(scope_json,'$.sourceInstance')=?5)
 OR (verifier=?2 AND ?6='system' AND json_extract(scope_json,'$.capture')='system')))",
 params![s.member_id,cert,slot,s.source_namespace,s.source_instance,s.capture],|r|r.get(0)).storage()?;
    if bad {
        return Err(ec::IMPORT_TARGET_CONFLICT);
    }
    // Do not create a parallel active grant by repeating enrollment. Only an explicitly
    // retired/expired/irreversibly invalidated grant may be paired again in this scope.
    let duplicate:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM r3_bindings b JOIN members m ON m.id=b.member
 WHERE b.verifier=?1 AND b.slot=?2 AND b.member=?3 AND b.status IN ('active','paused') AND b.member_epoch=m.access_epoch
 AND b.valid_until>?4 AND json_extract(b.scope_json,'$.sourceNamespace')=?5 AND json_extract(b.scope_json,'$.sourceInstance')=?6)",
 params![cert,slot,s.member_id,now(),s.source_namespace,s.source_instance],|r|r.get(0)).storage()?;
    if duplicate {
        Err(ec::RECORD_STATE_CONFLICT)
    } else {
        Ok(())
    }
}
fn attempt(c: &mut Challenge) -> Result<()> {
    c.failures = c.failures.saturating_add(1);
    if c.failures >= 5 {
        Err(ec::DEVICE_PAIR_RATE_LIMITED)
    } else {
        Err(DENIED)
    }
}
fn pending(rt: &mut DeviceRuntime) -> Result<&mut Challenge> {
    let c = rt.challenge.as_mut().ok_or(EXPIRED)?;
    if c.expires <= Instant::now() {
        return Err(EXPIRED);
    }
    if c.failures >= 5 {
        return Err(ec::DEVICE_PAIR_RATE_LIMITED);
    }
    Ok(c)
}
impl Accounts {
    pub fn device_agent_open(&mut self, token: &str) -> Result<()> {
        let s = self.menu(token)?;
        let g = s.account_guard();
        g.check()?;
        enable(&s.db, &s.identity.account_id, &g)?;
        let expires = Instant::now() + WINDOW;
        let lease = live_session();
        let native = lease.guard(
            s.vault.barrier.clone(),
            s.generation,
            expires.min(s.last + IDLE_LIMIT),
        );
        let gate = crate::r3_delivery::R3Window::guarded(WINDOW, native)?;
        s.device = DeviceRuntime::default();
        s.r3_inbox.bind(gate.clone());
        s.device.window = Some(Window {
            _lease: lease,
            expires,
            gate,
        });
        g.check()
    }
    pub fn device_agent_close(&mut self) {
        if let Some(s) = self.signed.as_mut() {
            s.device = DeviceRuntime::default();
            s.r3_inbox.stop();
        }
    }
    pub fn r3_window_guard(&mut self) -> Result<crate::r3_delivery::R3Window> {
        rguard(self.signed()?)
    }
    pub fn device_registry(&mut self, token: &str) -> Result<DeviceRegistry> {
        let s = self.menu(token)?;
        let g = s.account_guard();
        g.check()?;
        let mut out = DeviceRegistry {
            account_id: s.identity.account_id.clone(),
            desktop_id: String::new(),
            window_open: rguard(s).is_ok(),
            bindings: vec![],
            pending: None,
        };
        if matches!(version(&s.db)?, 3 | 4) {
            out.desktop_id = domain(&s.db)?;
            let mut q =
                s.db.prepare(&format!(
                    "{QUERY} ORDER BY b.rowid LIMIT {}",
                    MAX_BINDINGS + 1
                ))
                .storage()?;
            for rowv in q.query_map([], row).storage()? {
                out.bindings.push(decode(rowv.storage()?)?);
            }
            if out.bindings.len() > MAX_BINDINGS as usize {
                return Err(BAD);
            }
            if out.window_open {
                out.pending = s
                    .device
                    .challenge
                    .as_ref()
                    .filter(|c| c.expires > Instant::now() && c.failures < 5)
                    .and_then(|c| c.pending.clone());
            }
        }
        g.check()?;
        Ok(out)
    }
    pub fn device_pair_begin(&mut self, token: &str, scope: DeviceScopeInput) -> Result<PairOffer> {
        let s = self.menu(token)?;
        let g = rguard(s)?;
        scope.validate()?;
        let epoch = target(&s.db, &s.vault, &scope)?;
        let request_id = id()?;
        let challenge = id()?;
        let desktop_id = domain(&s.db)?;
        let expires =
            (Instant::now() + CHALLENGE).min(s.device.window.as_ref().ok_or(EXPIRED)?.expires);
        let seconds = expires
            .saturating_duration_since(Instant::now())
            .as_secs()
            .max(1) as u32;
        s.device.clear_pair();
        s.device.challenge = Some(Challenge {
            binding_id: id()?,
            key: Sha256::digest(challenge.as_bytes()).into(),
            id: request_id.clone(),
            expires,
            failures: 0,
            scope,
            epoch,
            pending: None,
            approved: false,
        });
        g.check()?;
        Ok(PairOffer {
            request_id,
            desktop_id,
            challenge,
            expires_in_seconds: seconds,
        })
    }
    pub fn device_pair_cancel(&mut self, token: &str, expected_id: &str) -> Result<()> {
        let s = self.menu(token)?;
        if s.device
            .challenge
            .as_ref()
            .is_some_and(|x| x.id == expected_id)
        {
            s.device.clear_pair();
        }
        Ok(())
    }
    pub(crate) fn device_pair_start(
        &mut self,
        peer: &VerifiedPeer,
        challenge: &str,
        slot_id: &str,
    ) -> Result<PhonePairPending> {
        let s = self.signed()?;
        let g = rguard(s)?;
        if s.menu.is_none() {
            return Err(DENIED);
        }
        let fingerprint = fp(peer)?;
        let c = pending(&mut s.device)?;
        if !hex_id(challenge, 32)
            || !hex_id(slot_id, 32)
            || !verify(&c.key, challenge.as_bytes())
            || c.pending
                .as_ref()
                .is_some_and(|p| p.peer_fingerprint != fingerprint || p.slot_id != slot_id)
        {
            return attempt(c).and(Err(DENIED));
        }
        if target(&s.db, &s.vault, &c.scope)? != c.epoch {
            return Err(DENIED);
        }
        no_misroute(&s.db, &c.scope, fingerprint, slot_id)?;
        // A lost 202 may replay only the original peer/slot. Do not replace its
        // device, approval, locators, attempt count or monotonic deadline.
        if c.pending.is_none() {
            c.pending = Some(DevicePending {
                pairing_id: c.id.clone(),
                slot_id: slot_id.into(),
                peer_fingerprint: fingerprint.into(),
                device_id: lookup_device(&s.db, fingerprint)?,
                member_id: c.scope.member_id.clone(),
                scope: c.scope.clone(),
            });
        }
        if Instant::now() >= c.expires {
            return Err(EXPIRED);
        }
        g.check()?;
        Ok(PhonePairPending {
            binding_id: c.binding_id.clone(),
            generation: 1,
            pairing_id: c.id.clone(),
            expires_in_seconds: c
                .expires
                .saturating_duration_since(Instant::now())
                .as_secs() as u32,
        })
    }
    pub fn device_pair_approve(
        &mut self,
        token: &str,
        pairing_id: &str,
        peer_fingerprint: &str,
    ) -> Result<()> {
        let s = self.menu(token)?;
        let g = rguard(s)?;
        let c = pending(&mut s.device)?;
        let p = c
            .pending
            .as_ref()
            .filter(|p| p.pairing_id == pairing_id && p.peer_fingerprint == peer_fingerprint)
            .ok_or(DENIED)?;
        if target(&s.db, &s.vault, &c.scope)? != c.epoch {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        no_misroute(&s.db, &c.scope, &p.peer_fingerprint, &p.slot_id)?;
        g.check()?;
        c.approved = true;
        Ok(())
    }
    pub(crate) fn device_pair_complete(
        &mut self,
        peer: &VerifiedPeer,
        pairing_id: &str,
    ) -> Result<Option<PhoneCredential>> {
        let s = self.signed()?;
        let g = rguard(s)?;
        if s.menu.is_none() {
            return Err(DENIED);
        }
        let cert = fp(peer)?;
        if let Some(r) = s
            .device
            .completed
            .as_ref()
            .filter(|r| r.pairing_id == pairing_id && Instant::now() < r.expires)
        {
            let tx = immediate(&s.db)?;
            prove(&tx, &r.binding_id, peer)?;
            let grant = live_grant(&tx, &s.identity.account_id, &r.binding_id, 1)?;
            require_profile(&s.vault, &grant.member_id)?;
            if Instant::now() >= r.expires {
                return Err(EXPIRED);
            }
            g.check()?;
            s.device.completed = None; // at most one retry, bound to the original authenticated peer
            let result = s.device.issue(&grant)?;
            tx.commit().storage()?;
            g.check()?;
            return Ok(Some(result));
        }
        let c = pending(&mut s.device)?;
        if c.pending
            .as_ref()
            .is_none_or(|p| p.pairing_id != pairing_id || p.peer_fingerprint != cert)
        {
            return attempt(c).and(Err(DENIED));
        }
        if !c.approved {
            g.check()?;
            return Ok(None);
        }
        let c = s.device.challenge.take().ok_or(EXPIRED)?;
        let p = c.pending.ok_or(DENIED)?;
        let tx = immediate(&s.db)?;
        if target(&tx, &s.vault, &c.scope)? != c.epoch {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        no_misroute(&tx, &c.scope, cert, &p.slot_id)?;
        let count: i64 = tx
            .query_row("SELECT count(*) FROM r3_bindings", [], |r| r.get(0))
            .storage()?;
        if count >= MAX_BINDINGS {
            return Err(ec::DEVICE_PAIR_RATE_LIMITED);
        }
        // A second process may have enrolled a previously unseen certificate between start and confirmation.
        let stored: Option<String> = tx
            .query_row(
                "SELECT device FROM r3_bindings WHERE verifier=? LIMIT 1",
                [cert],
                |r| r.get(0),
            )
            .optional()
            .storage()?;
        if stored.is_some_and(|actual| actual != p.device_id) {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let id = c.binding_id;
        let start = now();
        let end = start + i64::from(c.scope.valid_days) * 86400;
        let json = serde_json::to_string(&c.scope).storage()?;
        if c.scope.source_namespace == crate::ingest_contract::MANUAL_WEIGHT {
            tx.pragma_update(None, "user_version", 4).storage()?;
        }
        tx.execute(
            "INSERT INTO r3_bindings VALUES(?,?,?,?,?,?,?,?,?,1,'active',?)",
            params![
                id,
                p.device_id,
                cert,
                p.slot_id,
                c.scope.member_id,
                c.epoch,
                json,
                start,
                end,
                s.identity.owner_principal_id
            ],
        )
        .storage()?;
        audit(
            &tx,
            "device.binding.approved",
            &s.identity.owner_principal_id,
            Some(&c.scope.member_id),
            Some(1),
        )?;
        let granted = live_grant(&tx, &s.identity.account_id, &id, 1)?;
        if Instant::now() >= c.expires {
            return Err(EXPIRED);
        }
        g.check()?;
        tx.commit().storage()?;
        s.device.completed = Some(PairReceipt {
            pairing_id: c.id,
            binding_id: id,
            expires: c.expires.min(Instant::now() + COMPLETE_RETRY),
        });
        g.check()?;
        let out = s.device.issue(&granted)?;
        g.check()?;
        Ok(Some(out))
    }
    pub fn device_binding_change(
        &mut self,
        token: &str,
        id: &str,
        expected_generation: u32,
        action: &str,
    ) -> Result<DeviceRegistry> {
        let s = self.menu(token)?;
        let guard = s.account_guard();
        guard.check()?;
        if !hex_id(id, 32)
            || expected_generation == 0
            || !matches!(action, "pause" | "resume" | "revoke")
        {
            return Err(ec::INPUT_INVALID);
        }
        let tx = immediate(&s.db)?;
        if !matches!(version(&tx)?, 3 | 4) {
            return Err(DENIED);
        }
        let x = tx
            .query_row(&format!("{QUERY} WHERE b.id=?"), [id], row)
            .optional()
            .storage()?
            .ok_or(DENIED)?;
        let v = decode(x)?;
        if expected_generation != v.generation {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let next = expected_generation.checked_add(1).ok_or(BAD)?;
        let desired = match (action, v.status.as_str()) {
            ("pause", "active") => "paused",
            ("resume", "paused") => "active",
            ("revoke", s) if s != "withdrawn" => "withdrawn",
            _ => return Err(DENIED),
        };
        if action == "resume" {
            require_profile(&s.vault, &v.member_id)?;
        }
        tx.execute(
            "UPDATE r3_bindings SET generation=?,status=? WHERE id=? AND generation=?",
            params![next, desired, id, expected_generation],
        )
        .storage()?;
        audit(
            &tx,
            match action {
                "pause" => "device.binding.paused",
                "resume" => "device.binding.resumed",
                _ => "device.binding.withdrawn",
            },
            &s.identity.owner_principal_id,
            Some(&v.member_id),
            Some(next),
        )?;
        guard.check()?;
        tx.commit().storage()?;
        if s.device
            .completed
            .as_ref()
            .is_some_and(|r| r.binding_id == id)
        {
            s.device.completed = None;
        }
        s.device.tokens.remove(id);
        s.r3_inbox.discard(id, expected_generation);
        guard.check()?;
        self.device_registry(token)
    }
    pub(crate) fn device_renew(
        &mut self,
        peer: &VerifiedPeer,
        id: &str,
        generation: u32,
    ) -> Result<PhoneRenewal> {
        let s = self.signed()?;
        let g = rguard(s)?;
        if !hex_id(id, 32) || generation == 0 {
            return Err(DENIED);
        }
        let tx = immediate(&s.db)?;
        prove(&tx, id, peer)?;
        let current: u32 = tx
            .query_row("SELECT generation FROM r3_bindings WHERE id=?", [id], |r| {
                r.get(0)
            })
            .storage()?;
        let grant = live_grant(&tx, &s.identity.account_id, id, current)?;
        require_profile(&s.vault, &grant.member_id)?;
        if s.member.as_ref().is_some_and(|m| m.id != grant.member_id) {
            return Err(DENIED);
        }
        let value = if generation == current {
            g.check()?;
            PhoneRenewal::Issued(s.device.issue(&grant)?)
        } else if generation < current && generation % 2 == 1 && current % 2 == 1 {
            // Active -> pause -> resume is the only reversible lifecycle transition.
            // Never grant on a stale generation. The peer must renew separately using the hint.
            PhoneRenewal::CurrentGeneration(current)
        } else {
            return Err(DENIED);
        };
        tx.commit().storage()?;
        g.check()?;
        Ok(value)
    }
}
