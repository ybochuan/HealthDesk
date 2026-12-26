//! Test-only final send authorization and one-use delivery fence.
//! Durable order is not a guarantee of atomic physical network writes. The
//! injected sender is an offline fixture, never a provider or socket.
use super::*;

const DELIVERY_DDL: &str = r#"
CREATE TABLE fixture_send_control(
 dispatch_id INTEGER PRIMARY KEY REFERENCES provider_dispatch(id),epoch TEXT NOT NULL,
 producer_nonce TEXT NOT NULL UNIQUE REFERENCES fixture_transport_grant(nonce),
 identity TEXT NOT NULL,request_id TEXT NOT NULL,generation INTEGER NOT NULL,scope_key TEXT NOT NULL,
 cost INTEGER NOT NULL,day_start INTEGER NOT NULL,month_start INTEGER NOT NULL,
 binding BLOB NOT NULL CHECK(length(binding)=32),state TEXT NOT NULL CHECK(state IN ('authorized','completed','unknown')),
 result_digest BLOB CHECK(result_digest IS NULL OR length(result_digest)=32),expires_at INTEGER,
 CHECK((state='completed' AND result_digest IS NOT NULL AND expires_at IS NOT NULL) OR
 (state!='completed' AND result_digest IS NULL AND expires_at IS NULL)));
CREATE TABLE fixture_delivery_control(
 identity TEXT NOT NULL,request_id TEXT NOT NULL,nonce TEXT NOT NULL UNIQUE REFERENCES fixture_transport_grant(nonce),
 dispatch_id INTEGER NOT NULL REFERENCES fixture_send_control(dispatch_id),
 epoch TEXT NOT NULL,generation INTEGER NOT NULL,binding BLOB NOT NULL CHECK(length(binding)=32),
 response_digest BLOB NOT NULL CHECK(length(response_digest)=32),prepared_at INTEGER NOT NULL,published_at INTEGER,
 state TEXT NOT NULL CHECK(state IN ('prepared','published','unknown')),
 CHECK((state='published' AND published_at IS NOT NULL) OR (state!='published' AND published_at IS NULL)),
 PRIMARY KEY(identity,request_id));
"#;
pub(super) fn init_delivery(db: &Connection) -> Result<()> {
    db.execute_batch(DELIVERY_DDL)?;
    Ok(())
}
pub(super) fn check_delivery_schema(db: &Connection) -> Result<()> {
    let _ = count(db, "fixture_send_control")?;
    let _ = count(db, "fixture_delivery_control")?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SendBinding {
    dispatch_id: i64,
    epoch: String,
    nonce: String,
    identity: String,
    request_id: String,
    generation: i64,
    scope_key: String,
    cost: i64,
    day: i64,
    month: i64,
    binding: Vec<u8>,
}
struct Control {
    binding: SendBinding,
    state: String,
    result_digest: Option<Vec<u8>>,
    expires_at: Option<i64>,
}
pub(super) struct PreparedDelivery {
    nonce: String,
    identity: String,
    q: Query,
    dispatch_id: i64,
    binding: Vec<u8>,
    success: Success,
    cached: bool,
}
pub(super) struct DeliveryStatus {
    pub(super) dispatch_state: String,
    pub(super) send_state: Option<String>,
    pub(super) published: bool,
    pub(super) delivery_state: Option<String>,
}

fn control(db: &Connection, id: i64) -> Result<Control> {
    db.query_row("SELECT epoch,producer_nonce,identity,request_id,generation,scope_key,cost,day_start,month_start,binding,state,result_digest,expires_at FROM fixture_send_control WHERE dispatch_id=?1",[id],|r|
  Ok(Control{binding:SendBinding{dispatch_id:id,epoch:r.get(0)?,nonce:r.get(1)?,identity:r.get(2)?,request_id:r.get(3)?,generation:r.get(4)?,scope_key:r.get(5)?,cost:r.get(6)?,day:r.get(7)?,month:r.get(8)?,binding:r.get(9)?},state:r.get(10)?,result_digest:r.get(11)?,expires_at:r.get(12)?}))
  .optional()?.ok_or(ErrorCode::SourceUnavailable)
}
fn binding_digest(s: &Stored) -> Vec<u8> {
    hash(&s.challenge.bytes(false))
}
fn match_log(db: &Connection, log: &Control, d: &Dispatch, epoch_id: &str) -> Result<()> {
    let l = &log.binding;
    let sender = stored(db, &l.nonce)?;
    let c = &sender.challenge;
    if l.epoch != epoch_id
        || c.epoch != epoch_id
        || l.generation != d.generation
        || l.scope_key != d.scope_key
        || l.cost != d.cost
        || l.day != d.day
        || l.month != d.month
        || l.identity != c.identity
        || l.request_id != c.request_id
        || l.generation != c.policy_gen
        || l.binding != binding_digest(&sender)
        || !sender.spent
        || c.provider != d.provider
    {
        return Err(ErrorCode::SourceUnavailable);
    }
    let matches:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM authorized_nonce WHERE identity=?1 AND nonce=?2 AND digest=?3 AND generation=?4 AND dispatch_id=?5)",
 params![l.identity,l.request_id,c.typed_digest,l.generation,l.dispatch_id],|r|r.get(0))?;
    if !matches {
        return Err(ErrorCode::SourceUnavailable);
    }
    Ok(())
}
fn active(
    db: &Connection,
    epoch_id: &str,
    nonce: &str,
    q: &Query,
    identity: &str,
    dispatch_id: i64,
    now: i64,
) -> Result<(Stored, Grant, FixturePolicy, Dispatch)> {
    let s = stored(db, nonce)?;
    let c = &s.challenge;
    if c.epoch != epoch_id
        || c.identity != identity
        || c.request_id != q.request_id()
        || c.typed_digest != q.digest()?
        || !s.spent
        || s.cancelled
        || s.install_revoked
        || c.provider != q.provider().id()
        || c.policy_revision != q.revision()
    {
        return Err(ErrorCode::PermissionRevoked);
    }
    if now < c.issued_at || now >= c.expires_at {
        return Err(ErrorCode::Expired);
    }
    let a = verify_grant(db, identity, q, now)?;
    let (g, p) = verify_scope(db, q, &a, now)?;
    if a.dispatch_id != Some(dispatch_id) || g != c.policy_gen {
        return Err(ErrorCode::PermissionRevoked);
    }
    let d = dispatch(db, dispatch_id)?;
    verify_dispatch_binding(&d, q, g)?;
    Ok((s, a, p, d))
}
fn budget_is_consumed(
    db: &Connection,
    p: &FixturePolicy,
    q: &Query,
    d: &Dispatch,
    now: i64,
) -> Result<()> {
    let w = Windows::at(now)?;
    if w.day != d.day || w.month != d.month || d.cost != p.worst_cost || now >= d.deadline {
        return Err(ErrorCode::Expired);
    }
    // The authoritative consumed dispatch was committed together with all four
    // reservations by begin_send. Recheck scope, windows, unit and bounds; no new
    // debit and no refund. Aggregate rows do not assert an external charge.
    for (scope, kind, start, end, cap) in [
        ("account", "daily", w.day, w.day_end, p.daily_cap),
        ("account", "monthly", w.month, w.month_end, p.monthly_cap),
        (
            q.product().id(),
            "daily",
            w.day,
            w.day_end,
            p.product_daily_cap,
        ),
        (
            q.product().id(),
            "monthly",
            w.month,
            w.month_end,
            p.product_monthly_cap,
        ),
    ] {
        let(r,c,u,e)=db.query_row("SELECT reserved,consumed,unit,end_at FROM provider_budget_window WHERE provider=?1 AND scope=?2 AND kind=?3 AND start_at=?4",params![q.provider().id(),scope,kind,start],|x|Ok((x.get::<_,i64>(0)?,x.get::<_,i64>(1)?,x.get::<_,String>(2)?,x.get::<_,i64>(3)?)))?;
        if r < 0
            || c < d.cost
            || u != p.cost_unit.id()
            || e != end
            || r.checked_add(c).is_none_or(|n| n > cap)
        {
            return Err(ErrorCode::SourceUnavailable);
        }
    }
    Ok(())
}
fn authorized_waiter(db: &Connection, d: &Dispatch, id: i64, now: i64) -> Result<bool> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM authorized_nonce a JOIN fixture_transport_grant t ON a.identity=t.identity AND a.nonce=t.request_id AND a.digest=t.typed_digest AND a.generation=t.policy_gen JOIN fixture_transport_install i ON t.identity=i.identity AND t.key_gen=i.generation WHERE a.dispatch_id=?1 AND a.generation=?2 AND a.cancelled=0 AND a.expires_at>?3 AND t.spent=1 AND t.cancelled=0 AND t.expires_at>?3 AND t.issued_at<=?3 AND t.provider=?4 AND i.revoked=0)",params![id,d.generation,now,d.provider],|r|r.get(0))?)
}
fn normalized_digest(n: &Normalized) -> Result<Vec<u8>> {
    Ok(hash(&serde_json::to_vec(n)?))
}
fn delivery_state(db: &Connection, s: &Stored) -> Result<Option<String>> {
    let c = &s.challenge;
    // Dispatch state may be shared by waiters; publication status belongs only
    // to the exact authenticated transport attempt, not another nonce alias.
    Ok(db.query_row("SELECT state FROM fixture_delivery_control WHERE identity=?1 AND request_id=?2 AND nonce=?3 AND epoch=?4 AND generation=?5 AND binding=?6",params![c.identity,c.request_id,c.nonce,c.epoch,c.policy_gen,binding_digest(s)],|r|r.get(0)).optional()?)
}
impl TransportFixture {
    fn final_send_gate(&self, nonce: &str, ticket: &SendTicket) -> Result<SendBinding> {
        let f = &ticket.flight;
        if f.path != self.broker.path || f.transport_nonce.as_deref() != Some(nonce) {
            return Err(ErrorCode::PermissionRevoked);
        }
        self.broker.transaction(|db,now|{
   let(s,_,p,d)=active(db,&self.epoch,nonce,&f.query,&f.identity,f.id,now)?;
   if d.state!="consumed"||f.generation!=d.generation{return Err(ErrorCode::PermissionRevoked)}
   operator::ensure_spend_known(db, f.query.provider(), now)?;
   budget_is_consumed(db,&p,&f.query,&d,now)?;
   if count(db,"fixture_send_control")?>=MAX_RECORDS{return Err(ErrorCode::RateLimited)}
   let l=SendBinding{dispatch_id:f.id,epoch:self.epoch.clone(),nonce:nonce.into(),identity:f.identity.clone(),request_id:f.query.request_id().into(),generation:d.generation,scope_key:d.scope_key,cost:d.cost,day:d.day,month:d.month,binding:binding_digest(&s)};
   if db.execute("INSERT INTO fixture_send_control(dispatch_id,epoch,producer_nonce,identity,request_id,generation,scope_key,cost,day_start,month_start,binding,state) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,'authorized') ON CONFLICT DO NOTHING",
    params![l.dispatch_id,l.epoch,l.nonce,l.identity,l.request_id,l.generation,l.scope_key,l.cost,l.day,l.month,l.binding])?!=1{return Err(ErrorCode::SourceUnavailable)}
   Ok(l)
  })
    }
    fn lose_control(&self, l: &SendBinding) -> Result<()> {
        // Unknown is a downward-only reconciliation. It runs even if clock is
        // unavailable. A known completed publication is never undone.
        self.broker.negative_transaction(|db|{
   let log=control(db,l.dispatch_id)?;let d=dispatch(db,l.dispatch_id)?;
   if log.binding!=*l{return Err(ErrorCode::PermissionRevoked)}match_log(db,&log,&d,&self.epoch)?;
   if log.state=="unknown"&&d.state=="unknown"{return Ok(())}
   if log.state!="authorized"||d.state!="consumed"{return Err(ErrorCode::SourceUnavailable)}
   set_unknown(db,l.dispatch_id)?;
   if db.execute("UPDATE fixture_send_control SET state='unknown' WHERE dispatch_id=?1 AND state='authorized'",[l.dispatch_id])?!=1{return Err(ErrorCode::SourceUnavailable)}Ok(())
  })
    }
    pub(super) fn send_fake(
        &self,
        nonce: &str,
        flight: Flight,
        before_gate: impl FnOnce(),
        after_gate: impl FnOnce(),
        sender: impl FnOnce() -> Result<FixtureObservation>,
    ) -> Result<Option<PreparedDelivery>> {
        if flight.path != self.broker.path || flight.transport_nonce.as_deref() != Some(nonce) {
            return Err(ErrorCode::PermissionRevoked);
        }
        // Avoid reserving another send for a mismatched transport authorization;
        // this precheck is not the final shared fence.
        self.broker.transaction(|db, now| {
            let _ = active(
                db,
                &self.epoch,
                nonce,
                &flight.query,
                &flight.identity,
                flight.id,
                now,
            )?;
            Ok(())
        })?;
        let ticket = self
            .broker
            .begin_send(&flight)?
            .ok_or(ErrorCode::SourceUnavailable)?;
        before_gate(); // simulate cancellation/revocation after consumption
        let l = match self.final_send_gate(nonce, &ticket) {
            Ok(v) => v,
            Err(e) => {
                self.broker.mark_unknown(ticket)?;
                return Err(e);
            }
        };
        // The committed gate is the authorization linearization point. From here
        // an effect is in-flight; later revocation cannot promise recall.
        after_gate();
        let obs = match sender() {
            Ok(v) => v,
            Err(e) => {
                self.lose_control(&l)?;
                return Err(e);
            }
        };
        let result=self.broker.complete_with(ticket,obs,|db,f,d,n,expiry,now|{
   let log=control(db,f.id)?;match_log(db,&log,d,&self.epoch)?;
   if log.binding!=l||log.state!="authorized"||!authorized_waiter(db,d,f.id,now)?{return Err(ErrorCode::PermissionRevoked)}
   if db.execute("UPDATE fixture_send_control SET state='completed',result_digest=?2,expires_at=?3 WHERE dispatch_id=?1 AND state='authorized'",params![f.id,normalized_digest(n)?,expiry])?!=1{return Err(ErrorCode::SourceUnavailable)}
   Ok(())
  },|db,f|{
   if db.execute("UPDATE fixture_send_control SET state='unknown' WHERE dispatch_id=?1 AND state='authorized'",[f.id])?!=1{return Err(ErrorCode::SourceUnavailable)}Ok(())
  });
        match result {
            Ok(Some(success)) => {
                let p = PreparedDelivery {
                    nonce: nonce.into(),
                    identity: flight.identity,
                    q: flight.query,
                    dispatch_id: flight.id,
                    binding: l.binding,
                    success,
                    cached: false,
                };
                self.broker
                    .transaction(|db, now| self.reserve_delivery(db, &p, now))?;
                Ok(Some(p))
            }
            Ok(None) => Ok(None),
            Err(e) => {
                self.lose_control(&l)?;
                Err(e)
            }
        }
    }
    fn validate_result(
        &self,
        db: &Connection,
        nonce: &str,
        identity: &str,
        q: &Query,
        id: i64,
        success: &Success,
        cached: bool,
        now: i64,
    ) -> Result<Vec<u8>> {
        let (s, a, p, d) = active(db, &self.epoch, nonce, q, identity, id, now)?;
        if d.state != "done" {
            return Err(ErrorCode::SourceUnavailable);
        }
        let log = control(db, id)?;
        match_log(db, &log, &d, &self.epoch)?;
        if log.state != "completed" || log.expires_at.is_none_or(|e| now >= e) {
            return Err(ErrorCode::Expired);
        }
        let n = success.fixture_normalized(q, a.hit)?;
        let expiry = chrono::DateTime::parse_from_rfc3339(&n.source.expires_at)
            .map_err(|_| ErrorCode::SourceUnavailable)?
            .timestamp();
        if Some(expiry) != log.expires_at || Some(normalized_digest(&n)?) != log.result_digest {
            return Err(ErrorCode::SourceUnavailable);
        }
        if cached {
            // The original producer result is not recreated from status or cache
            // after an unconfirmed response. Other still-authorized waiters/new
            // request ids may read the genuine lawful cache.
            if log.binding.identity == identity && log.binding.request_id == q.request_id() {
                return Err(ErrorCode::PermissionRevoked);
            }
            if payload(db, id, &d, q, &p, now)? != Some(n) {
                return Err(ErrorCode::SourceUnavailable);
            }
        } else {
            if log.binding.identity != identity
                || log.binding.request_id != q.request_id()
                || log.binding.nonce != nonce
                || a.hit
            {
                return Err(ErrorCode::PermissionRevoked);
            }
            if d.had_cache && payload(db, id, &d, q, &p, now)? != Some(n) {
                return Err(ErrorCode::SourceUnavailable);
            }
        }
        Ok(binding_digest(&s))
    }
    pub(super) fn prepare_cached(
        &self,
        nonce: &str,
        raw: &[u8],
        success: Success,
    ) -> Result<PreparedDelivery> {
        let q = Query::parse(raw)?;
        self.broker.transaction(|db, now| {
            let s = stored(db, nonce)?;
            let c = &s.challenge;
            if c.raw_digest != hash(raw) || c.typed_digest != q.digest()? {
                return Err(ErrorCode::PermissionRevoked);
            }
            let a = verify_grant(db, &c.identity, &q, now)?;
            let id = a.dispatch_id.ok_or(ErrorCode::PermissionRevoked)?;
            let binding =
                self.validate_result(db, nonce, &c.identity, &q, id, &success, true, now)?;
            let p = PreparedDelivery {
                nonce: nonce.into(),
                identity: c.identity.clone(),
                q,
                dispatch_id: id,
                binding,
                success,
                cached: true,
            };
            self.reserve_delivery(db, &p, now)?;
            Ok(p)
        })
    }
    fn reserve_delivery(&self, db: &Connection, p: &PreparedDelivery, now: i64) -> Result<()> {
        let binding = self.validate_result(
            db,
            &p.nonce,
            &p.identity,
            &p.q,
            p.dispatch_id,
            &p.success,
            p.cached,
            now,
        )?;
        if binding != p.binding {
            return Err(ErrorCode::PermissionRevoked);
        }
        let body = serde_json::to_vec(&p.success)?;
        if body.len() > 65536 || count(db, "fixture_delivery_control")? >= MAX_RECORDS {
            return Err(ErrorCode::SourceUnavailable);
        }
        let d = dispatch(db, p.dispatch_id)?;
        // This unique durable reservation is not publication. It binds the sole
        // attempt to exact body/grant. A dropped handle or uncertain failure never
        // allows a new cached preparation for the same business request.
        if db.execute("INSERT INTO fixture_delivery_control(identity,request_id,nonce,dispatch_id,epoch,generation,binding,response_digest,prepared_at,state) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,'prepared') ON CONFLICT DO NOTHING",params![p.identity,p.q.request_id(),p.nonce,p.dispatch_id,self.epoch,d.generation,binding,hash(&body),now])?!=1{return Err(ErrorCode::PermissionRevoked)}
        Ok(())
    }
    fn abandon_delivery(&self, p: &PreparedDelivery, response_digest: &[u8]) -> Result<()> {
        // Downward only even without clock. A confirmed published row is never
        // revoked/erased, and a prepared row remains a durable veto if DB fails.
        self.broker.negative_transaction(|db|{
   if epoch(db)?!=self.epoch{return Err(ErrorCode::PermissionRevoked)}
   db.execute("UPDATE fixture_delivery_control SET state='unknown' WHERE identity=?1 AND request_id=?2 AND nonce=?3 AND dispatch_id=?4 AND epoch=?5 AND binding=?6 AND response_digest=?7 AND state='prepared'",params![p.identity,p.q.request_id(),p.nonce,p.dispatch_id,self.epoch,p.binding,response_digest])?;
   Ok(())
  })
    }
    pub(super) fn publish(&self, result: PreparedDelivery) -> Result<Vec<u8>> {
        let p = &result;
        let body = serde_json::to_vec(&p.success)?;
        let response_digest = hash(&body);
        let outcome=self.broker.transaction(|db,now|{
   let binding=self.validate_result(db,&p.nonce,&p.identity,&p.q,p.dispatch_id,&p.success,p.cached,now)?;
   if binding!=p.binding||body.len()>65536{return Err(ErrorCode::PermissionRevoked)}
   let d=dispatch(db,p.dispatch_id)?;
   if db.execute("UPDATE fixture_delivery_control SET state='published',published_at=?9 WHERE identity=?1 AND request_id=?2 AND nonce=?3 AND dispatch_id=?4 AND epoch=?5 AND generation=?6 AND binding=?7 AND response_digest=?8 AND state='prepared'",params![p.identity,p.q.request_id(),p.nonce,p.dispatch_id,self.epoch,d.generation,binding,response_digest,now])?!=1{return Err(ErrorCode::PermissionRevoked)}
   // A body leaves this fixture only after the authority transaction commits.
   Ok(body)
  });
        if outcome.is_err() {
            self.abandon_delivery(p, &response_digest)?
        }
        outcome
    }
    // Trusted fixture operator reads durable state only, not a cache or service
    // grant, no API route. No positive clock is needed to inspect/reconcile.
    pub(super) fn delivery_status(&self, nonce: &str) -> Result<DeliveryStatus> {
        self.broker.negative_transaction(|db|{
   let s=stored(db,nonce)?;let c=&s.challenge;
   if c.epoch!=self.epoch{return Err(ErrorCode::PermissionRevoked)}
   let id: i64=db.query_row("SELECT dispatch_id FROM authorized_nonce WHERE identity=?1 AND nonce=?2 AND digest=?3 AND generation=?4",params![c.identity,c.request_id,c.typed_digest,c.policy_gen],|r|r.get(0))?;
   let d=dispatch(db,id)?;
   let state:Option<String>=db.query_row("SELECT state FROM fixture_send_control WHERE dispatch_id=?1",[id],|r|r.get(0)).optional()?;
   let delivery=delivery_state(db,&s)?;
   Ok(DeliveryStatus{dispatch_state:d.state,send_state:state,published:delivery.as_deref()==Some("published"),delivery_state:delivery})
  })
    }
    pub(super) fn recover_unknown(&self, nonce: &str) -> Result<()> {
        // Identify exact orphaned producer control record. Never create a new
        // flight, send ticket or authorization, even after restart.
        let l = self.broker.negative_transaction(|db| {
            let s = stored(db, nonce)?;
            let c = &s.challenge;
            if c.epoch != self.epoch {
                return Err(ErrorCode::PermissionRevoked);
            }
            let id: i64 = db.query_row(
                "SELECT dispatch_id FROM fixture_send_control WHERE producer_nonce=?1",
                [nonce],
                |r| r.get(0),
            )?;
            let l = control(db, id)?.binding;
            if l.binding != binding_digest(&s) {
                return Err(ErrorCode::PermissionRevoked);
            }
            Ok(l)
        })?;
        self.lose_control(&l)
    }
}
