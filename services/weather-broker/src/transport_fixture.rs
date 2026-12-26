//! Test-only HTTP semantic and sender-constrained authorization boundary.
//! No socket, real route registration, secrets, app/health identity, TLS,
//! provider sender or production constructor. Internal Admission is never
//! serialized or exposed as HTTP; S4a final send/delivery gates are separate.
use super::*;
use ring::{
    rand::{SecureRandom, SystemRandom},
    signature::{UnparsedPublicKey, ED25519},
};
use sha2::{Digest, Sha256};

const QUERY: &str = "/v1/weather/query";
const CANCEL: &str = "/v1/weather/cancel";
const CAPS: &str = "/v1/weather/capabilities";
const TTL: i64 = 30;
const PROFILE: &str = "healthdesk.weather.transport.v1.fixture";
const AUDIENCE: &str = "https://weather.healthdesk.invalid";
const DDL: &str = r#"
CREATE TABLE fixture_transport_meta(singleton INTEGER PRIMARY KEY CHECK(singleton=1),epoch TEXT NOT NULL);
CREATE TABLE fixture_transport_install(identity TEXT PRIMARY KEY,public_key BLOB NOT NULL CHECK(length(public_key)=32),generation INTEGER NOT NULL CHECK(generation>0),revoked INTEGER NOT NULL DEFAULT 0 CHECK(revoked IN (0,1)));
CREATE TABLE fixture_transport_grant(
 nonce TEXT PRIMARY KEY, identity TEXT NOT NULL REFERENCES fixture_transport_install(identity), key_gen INTEGER NOT NULL,
 provider TEXT NOT NULL, policy_revision TEXT NOT NULL, policy_gen INTEGER NOT NULL, request_id TEXT NOT NULL,
 raw_digest BLOB NOT NULL CHECK(length(raw_digest)=32),typed_digest BLOB NOT NULL CHECK(length(typed_digest)=32),
 issued_at INTEGER NOT NULL, expires_at INTEGER NOT NULL CHECK(expires_at>issued_at),
 spent INTEGER NOT NULL DEFAULT 0 CHECK(spent IN (0,1)),cancelled INTEGER NOT NULL DEFAULT 0 CHECK(cancelled IN (0,1)));
CREATE INDEX fixture_transport_recent ON fixture_transport_grant(identity,issued_at);
"#;
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn lower_hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn proof(s: &str) -> Option<Vec<u8>> {
    if !lower_hex(s, 128) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}
fn hash(b: &[u8]) -> Vec<u8> {
    Sha256::digest(b).to_vec()
}
fn random_id() -> Result<String> {
    let mut b = [0u8; 16];
    SystemRandom::new()
        .fill(&mut b)
        .map_err(|_| ErrorCode::SourceUnavailable)?;
    Ok(hex(&b))
}
#[derive(Clone, Debug)]
struct Challenge {
    epoch: String,
    nonce: String,
    identity: String,
    key_gen: i64,
    key_digest: Vec<u8>,
    provider: String,
    policy_revision: String,
    policy_gen: i64,
    request_id: String,
    raw_digest: Vec<u8>,
    typed_digest: Vec<u8>,
    issued_at: i64,
    expires_at: i64,
}
impl Challenge {
    fn bytes(&self, cancel: bool) -> Vec<u8> {
        // Fixed, length-prefixed domain-separated bytes; the authorized request
        // body is never reconstructed from a parsed JSON object for PoP.
        let mut out = Vec::new();
        let mut add = |x: &[u8]| {
            out.extend_from_slice(&(x.len() as u32).to_be_bytes());
            out.extend_from_slice(x)
        };
        for x in [
            PROFILE,
            AUDIENCE,
            &self.epoch,
            "POST",
            if cancel { CANCEL } else { QUERY },
            "application/json",
            &self.identity,
            &self.provider,
            &self.policy_revision,
            &self.request_id,
            &self.nonce,
        ] {
            add(x.as_bytes())
        }
        for x in [&self.raw_digest, &self.typed_digest, &self.key_digest] {
            add(x)
        }
        for x in [
            self.key_gen,
            self.policy_gen,
            self.issued_at,
            self.expires_at,
        ] {
            add(&x.to_be_bytes())
        }
        out
    }
}
struct Stored {
    challenge: Challenge,
    key: Vec<u8>,
    install_revoked: bool,
    spent: bool,
    cancelled: bool,
}
fn epoch(db: &Connection) -> Result<String> {
    let value: String = db.query_row(
        "SELECT epoch FROM fixture_transport_meta WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    if !lower_hex(&value, 32) {
        return Err(ErrorCode::SourceUnavailable);
    }
    Ok(value)
}
fn stored(db: &Connection, nonce: &str) -> Result<Stored> {
    let e = epoch(db)?;
    let row=db.query_row(
  "SELECT g.identity,g.key_gen,g.provider,g.policy_revision,g.policy_gen,g.request_id,g.raw_digest,g.typed_digest,g.issued_at,g.expires_at,g.spent,g.cancelled,i.public_key,i.generation,i.revoked FROM fixture_transport_grant g JOIN fixture_transport_install i ON i.identity=g.identity WHERE g.nonce=?1",
  [nonce],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,i64>(4)?,r.get::<_,String>(5)?,r.get::<_,Vec<u8>>(6)?,r.get::<_,Vec<u8>>(7)?,r.get::<_,i64>(8)?,r.get::<_,i64>(9)?,r.get::<_,bool>(10)?,r.get::<_,bool>(11)?,r.get::<_,Vec<u8>>(12)?,r.get::<_,i64>(13)?,r.get::<_,bool>(14)?)))
  .optional()?.ok_or(ErrorCode::PermissionRevoked)?;
    let (
        identity,
        key_gen,
        provider,
        policy_revision,
        policy_gen,
        request_id,
        raw_digest,
        typed_digest,
        issued_at,
        expires_at,
        spent,
        cancelled,
        key,
        live_gen,
        install_revoked,
    ) = row;
    if key_gen != live_gen
        || key.len() != 32
        || raw_digest.len() != 32
        || typed_digest.len() != 32
        || !contract::fixture_identity(&identity)
        || !contract::identifier(&request_id)
        || !contract::identifier(&policy_revision)
        || issued_at >= expires_at
        || expires_at
            > issued_at
                .checked_add(TTL)
                .ok_or(ErrorCode::SourceUnavailable)?
    {
        return Err(ErrorCode::PermissionRevoked);
    }
    let challenge = Challenge {
        epoch: e,
        nonce: nonce.into(),
        identity,
        key_gen,
        key_digest: hash(&key),
        provider,
        policy_revision,
        policy_gen,
        request_id,
        raw_digest,
        typed_digest,
        issued_at,
        expires_at,
    };
    Ok(Stored {
        challenge,
        key,
        install_revoked,
        spent,
        cancelled,
    })
}
fn verify_packet(
    s: &Stored,
    q: &Query,
    raw: &[u8],
    sig: &[u8],
    cancel: bool,
    expected_epoch: &str,
) -> Result<()> {
    let c = &s.challenge;
    if c.epoch != expected_epoch
        || c.raw_digest != hash(raw)
        || c.typed_digest != q.digest()?
        || c.request_id != q.request_id()
        || c.provider != q.provider().id()
        || c.policy_revision != q.revision()
        || UnparsedPublicKey::new(&ED25519, &s.key)
            .verify(&c.bytes(cancel), sig)
            .is_err()
    {
        return Err(ErrorCode::PermissionRevoked);
    }
    Ok(())
}
#[derive(Clone)]
struct TransportFixture {
    broker: Broker,
    epoch: String,
}
enum Outcome {
    // Test-internal, never a real HTTP response. A later fixture must exercise
    // provider send, normalization, and final response delivery fence separately.
    Admitted(Admission),
    Reply { status: u16, body: Vec<u8> },
}
fn reply(status: u16) -> Outcome {
    Outcome::Reply {
        status,
        body: Vec::new(),
    }
}
fn error(e: ErrorCode, request_id: Option<&str>) -> Outcome {
    let status = match e {
        ErrorCode::ContractInvalid => 400,
        ErrorCode::PermissionRevoked => 403,
        ErrorCode::Expired => 410,
        ErrorCode::RateLimited | ErrorCode::QuotaExhausted => 429,
        _ => 503,
    };
    // Before successful proof/authorization no caller-supplied requestId is
    // echoed. Native unbound error semantics remain separate from a real result.
    let body = if request_id.is_some() || status == 400 {
        serde_json::to_vec(&crate::ErrorEnvelope::new(request_id, e)).unwrap_or_default()
    } else {
        Vec::new()
    };
    Outcome::Reply { status, body }
}
fn headers(h: &[(String, String)]) -> Result<(&str, Vec<u8>)> {
    if h.len() != 3
        || h.iter()
            .any(|(k, v)| k.len() > 64 || v.len() > 128 || v.contains(['\r', '\n']))
    {
        return Err(ErrorCode::ContractInvalid);
    }
    let value = |name: &str| -> Result<&str> {
        let mut iter = h.iter().filter(|(k, _)| k == name).map(|(_, v)| v.as_str());
        let v = iter.next().ok_or(ErrorCode::ContractInvalid)?;
        if iter.next().is_some() {
            return Err(ErrorCode::ContractInvalid);
        }
        Ok(v)
    };
    if value("content-type")? != "application/json" {
        return Err(ErrorCode::ContractInvalid);
    }
    let nonce = value("x-hd-fixture-nonce")?;
    if !lower_hex(nonce, 32) {
        return Err(ErrorCode::ContractInvalid);
    }
    let sig = proof(value("x-hd-fixture-proof")?).ok_or(ErrorCode::ContractInvalid)?;
    Ok((nonce, sig))
}
impl TransportFixture {
    fn initialize(broker: Broker) -> Result<Self> {
        let id = random_id()?;
        broker.transaction(|db, _| {
            db.execute_batch(DDL)?;
            delivery::init_delivery(db)?;
            db.execute("INSERT INTO fixture_transport_meta VALUES(1,?1)", [&id])?;
            Ok(())
        })?;
        Ok(Self { broker, epoch: id })
    }
    fn open(broker: Broker) -> Result<Self> {
        let id = broker.transaction(|db, _| {
            let e = epoch(db)?;
            let _ = count(db, "fixture_transport_grant")?;
            let _ = count(db, "fixture_transport_install")?;
            delivery::check_delivery_schema(db)?;
            Ok(e)
        })?;
        Ok(Self { broker, epoch: id })
    }
    // Test harness only, not a route or client-controlled enrollment.
    fn register(&self, identity: &str, key: &[u8]) -> Result<()> {
        if !contract::fixture_identity(identity) || key.len() != 32 {
            return Err(ErrorCode::ContractInvalid);
        }
        self.broker.transaction(|db,_|{
   if epoch(db)?!=self.epoch||count(db,"fixture_transport_install")?>=MAX_RECORDS{return Err(ErrorCode::SourceUnavailable)}
   db.execute("INSERT INTO fixture_transport_install(identity,public_key,generation) VALUES(?1,?2,1)",params![identity,key])?;Ok(())
  })
    }
    // The trusted fixture issuer freezes the exact query; the client does not
    // choose generation, authority time, nonce, key, or authorized scope.
    fn issue(&self, identity: &str, raw: &[u8]) -> Result<Challenge> {
        let q = Query::parse(raw)?;
        let nonce = random_id()?;
        self.broker.transaction(|db,now|{
   if epoch(db)?!=self.epoch{return Err(ErrorCode::PermissionRevoked)}
   let (key,key_gen,revoked)=db.query_row("SELECT public_key,generation,revoked FROM fixture_transport_install WHERE identity=?1",[identity],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,i64>(1)?,r.get::<_,bool>(2)?)))
    .optional()?.ok_or(ErrorCode::PermissionRevoked)?;
   if revoked||key.len()!=32{return Err(ErrorCode::PermissionRevoked)}
   let (g,p)=policy(db,q.provider())?.ok_or(ErrorCode::LicensePending)?;p.admit(&q,now)?;
   if count(db,"fixture_transport_grant")?>=MAX_RECORDS{return Err(ErrorCode::RateLimited)}
   let recent:i64=db.query_row("SELECT count(*) FROM fixture_transport_grant WHERE identity=?1 AND issued_at>?2",params![identity,now-60],|r|r.get(0))?;
   if recent>=MAX_GRANTS_PER_MINUTE{return Err(ErrorCode::RateLimited)}
   let expires_at=p.expires_at.min(now.checked_add(TTL).ok_or(ErrorCode::Expired)?);
   let c=Challenge{epoch:self.epoch.clone(),nonce:nonce.clone(),identity:identity.into(),key_gen,key_digest:hash(&key),provider:q.provider().id().into(),policy_revision:q.revision().into(),policy_gen:g,request_id:q.request_id().into(),raw_digest:hash(raw),typed_digest:q.digest()?,issued_at:now,expires_at};
   db.execute("INSERT INTO fixture_transport_grant(nonce,identity,key_gen,provider,policy_revision,policy_gen,request_id,raw_digest,typed_digest,issued_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",params![c.nonce,c.identity,c.key_gen,c.provider,c.policy_revision,c.policy_gen,c.request_id,c.raw_digest,c.typed_digest,c.issued_at,c.expires_at])?;
   Ok(c)
  })
    }
    fn authorize(&self, nonce: &str, q: &Query, raw: &[u8], sig: &[u8]) -> Result<String> {
        self.broker.transaction(|db,now|{
   let s=stored(db,nonce)?;let c=&s.challenge;
   verify_packet(&s,q,raw,sig,false,&self.epoch)?;
   if s.install_revoked||s.spent||s.cancelled{return Err(ErrorCode::PermissionRevoked)}
   if now<c.issued_at||now>=c.expires_at{return Err(ErrorCode::Expired)}
   let(g,p)=policy(db,q.provider())?.ok_or(ErrorCode::LicensePending)?;
   if g!=c.policy_gen{return Err(ErrorCode::PermissionRevoked)}p.admit(q,now)?;
   if db.execute("UPDATE fixture_transport_grant SET spent=1 WHERE nonce=?1 AND spent=0 AND cancelled=0",[nonce])?!=1{return Err(ErrorCode::PermissionRevoked)}
   // Same broker SQLite savepoint/IMMEDIATE transaction: spending the
   // transport nonce and establishing existing typed grant cannot split.
   authorize_nonce(db,&c.identity,q,now,c.expires_at)?;
   Ok(c.identity.clone())
  })
    }
    fn cancel(&self, nonce: &str, q: &Query, raw: &[u8], sig: &[u8]) -> Result<()> {
        // Exact original query bytes+nonce in the fixture cancel signature's
        // different domain/path. No live clock or positive grant required for
        // downward-only changes, no arbitrary cancellation identity accepted.
        self.broker.negative_transaction(|db|{
   let s=stored(db,nonce)?;let c=&s.challenge;
   verify_packet(&s,q,raw,sig,true,&self.epoch)?;
   db.execute("UPDATE fixture_transport_grant SET cancelled=1 WHERE nonce=?1",[nonce])?;
   if s.spent {
     db.execute("UPDATE authorized_nonce SET cancelled=1 WHERE identity=?1 AND nonce=?2 AND digest=?3 AND generation=?4 AND NOT EXISTS(SELECT 1 FROM fixture_transport_grant WHERE identity=?1 AND request_id=?2 AND typed_digest=?3 AND policy_gen=?4 AND spent=1 AND cancelled=0)",params![c.identity,c.request_id,c.typed_digest,c.policy_gen])?;
   }
   Ok(())
  })
    }
    fn revoke_install(&self, identity: &str) -> Result<()> {
        self.broker.negative_transaction(|db| {
            if epoch(db)? != self.epoch {
                return Err(ErrorCode::PermissionRevoked);
            }
            if db.execute(
                "UPDATE fixture_transport_install SET revoked=1 WHERE identity=?1",
                [identity],
            )? != 1
            {
                return Err(ErrorCode::PermissionRevoked);
            }
            db.execute(
                "UPDATE fixture_transport_grant SET cancelled=1 WHERE identity=?1",
                [identity],
            )?;
            db.execute(
                "UPDATE authorized_nonce SET cancelled=1 WHERE identity=?1",
                [identity],
            )?;
            Ok(())
        })
    }
    fn handle(&self, method: &str, path: &str, h: &[(String, String)], body: &[u8]) -> Outcome {
        if method == "GET" && path == CAPS {
            if !h.is_empty() || !body.is_empty() {
                return error(ErrorCode::ContractInvalid, None);
            }
            return Outcome::Reply{status:200,body:br#"{"schemaVersion":1,"synthetic":true,"mode":"disabled","runtimeAvailable":false,"actualAuthorization":false,"products":[]}"#.to_vec()};
        }
        if method != "POST" || ![QUERY, CANCEL].contains(&path) {
            return reply(404);
        }
        if body.len() > contract::MAX_QUERY_BYTES {
            return reply(413);
        }
        let (nonce, sig) = match headers(h) {
            Ok(v) => v,
            Err(e) => return error(e, None),
        };
        let q = match Query::parse(body) {
            Ok(v) => v,
            Err(e) => return error(e, None),
        };
        if path == CANCEL {
            return match self.cancel(nonce, &q, body, &sig) {
                Ok(()) => reply(204),
                Err(e) => error(e, None),
            };
        }
        let identity = match self.authorize(nonce, &q, body, &sig) {
            Ok(v) => v,
            Err(e) => return error(e, None),
        };
        // Still no production provider send or delivery. This test-internal
        // result exercises the existing broker's admission/atomic budgets only.
        self.admit_bound(&identity, body, nonce, &q)
    }

    fn admit_bound(&self, identity: &str, body: &[u8], nonce: &str, q: &Query) -> Outcome {
        match self.broker.admit(identity, body) {
            Ok(Admission::Flight(mut f)) => {
                f.transport_nonce = Some(nonce.into());
                Outcome::Admitted(Admission::Flight(f))
            }
            Ok(v) => Outcome::Admitted(v),
            Err(e) => error(e, Some(q.request_id())),
        }
    }
}

#[path = "transport_fixture_tests.rs"]
mod tests;

#[path = "transport_delivery_tests.rs"]
mod delivery_tests;

#[path = "transport_delivery.rs"]
mod delivery;

#[path = "transport_tls.rs"]
mod tls;
