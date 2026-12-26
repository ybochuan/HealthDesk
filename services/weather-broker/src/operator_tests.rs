//! Test-first control-plane policy/authority tests: all values, accounts and evidence are synthetic.
use super::*;
use crate::{City, CostUnit, FixtureObservation, Product};
use std::sync::{
    atomic::{AtomicI64, Ordering},
    Arc, Barrier,
};
const NOW: i64 = 1767225600;
const I: &str = "fixture-install-ops-a";
const J: &str = "fixture-install-ops-b";
struct ClockAt(AtomicI64);
impl Clock for ClockAt {
    fn now(&self) -> Option<i64> {
        let v = self.0.load(Ordering::SeqCst);
        (v != 0).then_some(v)
    }
}
struct Setup {
    _dir: tempfile::TempDir,
    broker: Broker,
    op: OperatorFixture,
    clock: Arc<ClockAt>,
}
impl Setup {
    fn new() -> Self {
        let _dir = tempfile::tempdir().unwrap();
        let clock = Arc::new(ClockAt(AtomicI64::new(NOW)));
        let broker = Broker::open(&_dir.path().join("ops.sqlite"), clock.clone()).unwrap();
        let op = OperatorFixture::initialize(broker.clone()).unwrap();
        Self {
            _dir,
            broker,
            op,
            clock,
        }
    }
    fn install(&self, p: &ApprovedPolicy, expected: Option<i64>) -> Result<i64> {
        self.op.apply(expected, &serde_json::to_vec(p).unwrap())
    }
    fn current(&self, p: Provider) -> Option<Current> {
        self.op.status(p).unwrap()
    }
    fn sql<T>(&self, f: impl FnOnce(&Connection) -> T) -> T {
        let db = open_connection(&self.broker.path).unwrap();
        f(&db)
    }
}
fn right(state: Capability, c: char) -> Right {
    Right {
        state,
        evidence: (state == Capability::Allow).then(|| c.to_string().repeat(64)),
    }
}
fn make(p: Provider, revision: &str) -> ApprovedPolicy {
    let (unit, cost) = if p == Provider::VisualCrossing {
        (CostUnit::Record, 3)
    } else {
        (CostUnit::Request, 1)
    };
    ApprovedPolicy {
        provider: p,
        product: Product::Current,
        endpoint_id: format!("fixture-route-{}-current", p.id()),
        region: Region::FixtureChinaPublicCities,
        account_ref: format!("fixture-account-{}", p.id()),
        credential: CredentialBinding {
            kind: CredentialKind::ProjectKeyReference,
            generation: 1,
        },
        revision: revision.into(),
        plan: Plan::FixtureCommercialNoOverage,
        terms_revision: "fixture-terms-r1".into(),
        license_revision: format!(
            "fixture-license-{}",
            revision.trim_start_matches("fixture-")
        ),
        source_evidence: "a".repeat(64),
        expires_at: NOW + 3600,
        attribution: Attribution::FixtureProvider,
        ttl_seconds: 900,
        cities: vec![City::Shenzhen, City::Beijing],
        rights: Rights {
            display: right(Capability::Allow, 'b'),
            operational_cache: right(Capability::Allow, 'c'),
            archive_new: right(Capability::Pending, 'x'),
            retain_existing: right(Capability::Pending, 'x'),
            private_backup: right(Capability::Pending, 'x'),
            authorized_family_restore: right(Capability::Pending, 'x'),
            derived_export: right(Capability::Pending, 'x'),
            raw_redistribution: right(Capability::Deny, 'x'),
        },
        billing: Billing {
            unit,
            window: BillingWindow::FixtureUtcDayMonth,
            hard_stop_evidence: Some("d".repeat(64)),
            paid_fallback: false,
            daily_cap: 10,
            monthly_cap: 31,
            product_daily_cap: 10,
            product_monthly_cap: 31,
            worst_cost: cost,
        },
    }
}
fn raw(p: Provider, rev: &str, id: &str, city: City) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"providerId":p.id(),"product":"current","cityId":city.id(),"purpose":"public-weather-display","policyRevision":rev,"requestId":id})).unwrap()
}
fn grant(b: &Broker, identity: &str, p: &ApprovedPolicy, id: &str, city: City) -> Vec<u8> {
    let q = raw(p.provider, &p.revision, id, city);
    b.authorize_fixture(identity, &q, NOW + 120).unwrap();
    q
}
fn flight(b: &Broker, identity: &str, q: &[u8]) -> Flight {
    match b.admit(identity, q).unwrap() {
        Admission::Flight(f) => f,
        _ => panic!("expected new flight"),
    }
}
// Shared only by the in-process final-send integration test.
pub(in crate::broker) fn install_managed_delivery_fixture(b: &Broker, revision: &str) {
    let ctl = OperatorFixture::initialize(b.clone()).unwrap();
    let cfg = make(Provider::VisualCrossing, revision);
    ctl.apply(None, &serde_json::to_vec(&cfg).unwrap()).unwrap();
}
fn observe(p: Provider, city: City) -> FixtureObservation {
    FixtureObservation {
        provider: p,
        city,
        source_at: NOW - 300,
        received_at: NOW - 180,
        expires_at: NOW + 720,
        temperature_c: Some(23.),
        relative_humidity_pct: None,
    }
}
fn complete(b: &Broker, p: &ApprovedPolicy, q: &[u8], i: &str, city: City) -> Success {
    let f = flight(b, i, q);
    let t = b.begin_send(&f).unwrap().unwrap();
    b.complete(t, observe(p.provider, city)).unwrap().unwrap()
}
fn revise(p: &ApprovedPolicy, rev: &str, credential: i64) -> ApprovedPolicy {
    let mut n = p.clone();
    n.revision = rev.into();
    n.license_revision = format!("fixture-license-{}", rev.trim_start_matches("fixture-"));
    n.credential.generation = credential;
    n
}
#[test]
fn catalog_matches_exact_all_25_default_closed_pairs_and_no_old_policy_bypass() {
    let s = Setup::new();
    let registry: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/p4/weather-service/policy-v1.json"
    ))
    .unwrap();
    assert_eq!(registry["productionEnabled"], false);
    let mut pairs = 0;
    let mut proposed = 0;
    for provider in registry["providers"].as_array().unwrap() {
        let p: Provider = serde_json::from_value(provider["providerId"].clone()).unwrap();
        assert_eq!(provider["credentialStatus"], "not-configured-in-fixture");
        assert!(s.current(p).is_none());
        for entry in provider["products"].as_array().unwrap() {
            let product: Product = serde_json::from_value(entry["product"].clone()).unwrap();
            let candidate = entry["catalogStatus"] == "pending-review";
            pairs += 1;
            proposed += usize::from(candidate);
            assert_eq!(entry["productionEnabled"], false);
            assert_eq!(catalog_endpoint(p, product).is_some(), candidate);
        }
        assert!(s
            .broker
            .install_fixture_policy(FixturePolicy::allowed(p, "fixture-bypass", NOW + 3600, 10))
            .is_err());
        assert!(s
            .broker
            .authorize_fixture(
                I,
                &raw(p, "fixture-bypass", "fixture-none", City::Shenzhen),
                NOW + 60
            )
            .is_err());
    }
    assert_eq!((pairs, proposed), (25, 15));
    assert!(s.sql(|db| count(db, "fixture_policy").unwrap()) == 0);
}
#[test]
fn provider_specific_units_and_one_shared_account_budget_do_not_mix_installations() {
    let s = Setup::new();
    let mut vc = make(Provider::VisualCrossing, "fixture-vc-a");
    vc.billing.daily_cap = 5;
    vc.billing.product_daily_cap = 5;
    let qw = make(Provider::Qweather, "fixture-qw-a");
    assert_eq!(s.install(&vc, None).unwrap(), 1);
    assert_eq!(s.install(&qw, None).unwrap(), 1);
    let a = grant(&s.broker, I, &vc, "fixture-vc-1", City::Shenzhen);
    complete(&s.broker, &vc, &a, I, City::Shenzhen);
    let b = grant(&s.broker, J, &vc, "fixture-vc-2", City::Beijing);
    assert!(matches!(
        s.broker.admit(J, &b),
        Err(ErrorCode::QuotaExhausted)
    ));
    let q = grant(&s.broker, J, &qw, "fixture-qw-1", City::Beijing);
    complete(&s.broker, &qw, &q, J, City::Beijing);
    assert_eq!(s.broker.usage(vc.provider).unwrap().daily_consumed, 3);
    assert_eq!(s.broker.usage(qw.provider).unwrap().daily_consumed, 1);
    assert_eq!(
        s.sql(|db| db
            .query_row(
                "SELECT count(DISTINCT unit) FROM provider_budget_window",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap()),
        2
    );
    assert_ne!(
        s.current(vc.provider).unwrap().config.account_ref,
        s.current(qw.provider).unwrap().config.account_ref
    );
}
#[test]
fn absent_evidence_wrong_route_region_plan_cost_credential_or_redistribution_all_deny() {
    let s = Setup::new();
    let valid = make(Provider::VisualCrossing, "fixture-vc-a");
    let mut cases: Vec<ApprovedPolicy> = Vec::new();
    macro_rules! invalid {
        ($f:expr) => {{
            let mut n = valid.clone();
            ($f)(&mut n);
            cases.push(n);
        }};
    }
    invalid!(
        |n: &mut ApprovedPolicy| n.endpoint_id = "https://arbitrary.invalid/api?key=bad".into()
    );
    invalid!(|n: &mut ApprovedPolicy| n.product = Product::Forecast3);
    invalid!(|n: &mut ApprovedPolicy| n.region = Region::Unknown);
    invalid!(|n: &mut ApprovedPolicy| n.plan = Plan::HostedPersonalNonCommercial);
    invalid!(|n: &mut ApprovedPolicy| n.plan = Plan::Unknown);
    invalid!(|n: &mut ApprovedPolicy| n.source_evidence = "".into());
    invalid!(|n: &mut ApprovedPolicy| n.source_evidence = "0".repeat(64));
    invalid!(|n: &mut ApprovedPolicy| n.terms_revision = "unknown".into());
    invalid!(|n: &mut ApprovedPolicy| n.license_revision = "wrong-license".into());
    invalid!(|n: &mut ApprovedPolicy| n.expires_at = NOW);
    invalid!(|n: &mut ApprovedPolicy| n.attribution = Attribution::Unknown);
    invalid!(|n: &mut ApprovedPolicy| n.ttl_seconds = 901);
    invalid!(|n: &mut ApprovedPolicy| n.billing.paid_fallback = true);
    invalid!(|n: &mut ApprovedPolicy| n.billing.hard_stop_evidence = None);
    invalid!(|n: &mut ApprovedPolicy| n.billing.unit = CostUnit::Unknown);
    invalid!(|n: &mut ApprovedPolicy| n.billing.unit = CostUnit::Request);
    invalid!(|n: &mut ApprovedPolicy| n.billing.window = BillingWindow::Unknown);
    invalid!(|n: &mut ApprovedPolicy| n.billing.worst_cost = 0);
    invalid!(|n: &mut ApprovedPolicy| n.account_ref = "fixture-account-another".into());
    invalid!(|n: &mut ApprovedPolicy| n.credential.kind = CredentialKind::ApplicationIdentity);
    invalid!(|n: &mut ApprovedPolicy| n.credential.generation = 2);
    invalid!(|n: &mut ApprovedPolicy| n.rights.display.evidence = None);
    invalid!(|n: &mut ApprovedPolicy| n.rights.raw_redistribution = right(Capability::Allow, 'e'));
    invalid!(
        |n: &mut ApprovedPolicy| n.rights.authorized_family_restore = right(Capability::Allow, 'e')
    );
    for n in cases {
        assert!(
            s.install(&n, None).is_err(),
            "unexpected synthetic approval {n:?}"
        );
    }
    let mut value = serde_json::to_value(&valid).unwrap();
    value["key"] = serde_json::json!("not-a-key");
    assert!(s
        .op
        .apply(None, &serde_json::to_vec(&value).unwrap())
        .is_err());
    let serialized = serde_json::to_string(&valid).unwrap();
    let duplicate = format!("{{\"revision\":\"fixture-duplicate\",{}", &serialized[1..]);
    assert!(s.op.apply(None, duplicate.as_bytes()).is_err());
    assert!(s.current(valid.provider).is_none());
    assert_eq!(s.sql(|db| count(db, "fixture_policy").unwrap()), 0);
    assert_eq!(s.broker.usage(valid.provider).unwrap().daily_consumed, 0);
}
#[test]
fn display_grant_never_implies_retention_family_or_export_rights() {
    let s = Setup::new();
    let mut p = make(Provider::VisualCrossing, "fixture-vc-a");
    p.rights.operational_cache = right(Capability::Pending, 'x');
    s.install(&p, None).unwrap();
    let a = grant(&s.broker, I, &p, "fixture-vc-1", City::Shenzhen);
    complete(&s.broker, &p, &a, I, City::Shenzhen);
    assert_eq!(s.sql(|db| count(db, "normalized_result").unwrap()), 0);
    let c = s.current(p.provider).unwrap();
    assert!(!c.config.rights.private_backup.allowed());
    assert!(!c.config.rights.authorized_family_restore.allowed());
    assert!(!c.config.rights.archive_new.allowed());
    assert!(!c.config.rights.derived_export.allowed());
    let mut p2 = revise(&p, "fixture-vc-b", 1);
    p2.rights.retain_existing = right(Capability::Allow, 'e');
    p2.rights.private_backup = right(Capability::Allow, 'f');
    s.install(&p2, Some(1)).unwrap();
    let c = s.current(p.provider).unwrap();
    assert!(c.config.rights.private_backup.allowed());
    assert!(!c.config.rights.authorized_family_restore.allowed());
    let mut p3 = revise(&p2, "fixture-vc-c", 2);
    p3.rights.authorized_family_restore = right(Capability::Allow, '9');
    s.install(&p3, Some(2)).unwrap();
    assert!(s
        .current(p.provider)
        .unwrap()
        .config
        .rights
        .authorized_family_restore
        .allowed());
    // These metadata decisions are not native W12 or a public raw export permission.
    assert!(!s
        .current(p.provider)
        .unwrap()
        .config
        .rights
        .raw_redistribution
        .allowed());
}
#[test]
fn successful_rotation_retires_cache_old_nonces_and_keeps_cost_and_account() {
    let s = Setup::new();
    let p = make(Provider::Qweather, "fixture-qw-a");
    s.install(&p, None).unwrap();
    let first = grant(&s.broker, I, &p, "fixture-first", City::Shenzhen);
    complete(&s.broker, &p, &first, I, City::Shenzhen);
    assert_eq!(s.sql(|db| count(db, "normalized_result").unwrap()), 1);
    let p2 = revise(&p, "fixture-qw-b", 2);
    assert_eq!(s.install(&p2, Some(1)).unwrap(), 2);
    assert_eq!(s.sql(|db| count(db, "normalized_result").unwrap()), 0);
    assert_eq!(
        s.sql(|db| db
            .query_row(
                "SELECT cancelled FROM authorized_nonce WHERE nonce='fixture-first'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap()),
        1
    );
    assert!(s.broker.admit(I, &first).is_err());
    assert!(s.broker.authorize_fixture(I, &first, NOW + 300).is_err());
    assert!(s.install(&p, Some(2)).is_err());
    assert_eq!(s.broker.usage(p.provider).unwrap().daily_consumed, 1);
    let next = grant(&s.broker, J, &p2, "fixture-next", City::Shenzhen);
    complete(&s.broker, &p2, &next, J, City::Shenzhen);
    assert_eq!(s.broker.usage(p.provider).unwrap().daily_consumed, 2);
    assert_eq!(
        s.current(p.provider).unwrap().config.account_ref,
        p.account_ref
    );
}
#[test]
fn negative_revoke_missing_clock_and_unknown_do_not_refund_or_reactivate_after_restart() {
    let s = Setup::new();
    let p = make(Provider::VisualCrossing, "fixture-vc-a");
    s.install(&p, None).unwrap();
    let q = grant(&s.broker, I, &p, "fixture-unknown", City::Shenzhen);
    let f = flight(&s.broker, I, &q);
    let t = s.broker.begin_send(&f).unwrap().unwrap();
    s.broker.mark_unknown(t).unwrap();
    s.clock.0.store(0, Ordering::SeqCst);
    assert_eq!(s.op.revoke(p.provider, 1).unwrap(), 2);
    assert_eq!(s.current(p.provider).unwrap().state, "revoked");
    assert_eq!(s.op.revoke(p.provider, 2).unwrap(), 2);
    let b = Broker::open(&s.broker.path, s.clock.clone()).unwrap();
    let ctl = OperatorFixture::open(b.clone()).unwrap();
    assert_eq!(ctl.status(p.provider).unwrap().unwrap().generation, 2);
    s.clock.0.store(NOW, Ordering::SeqCst);
    assert!(b.admit(I, &q).is_err());
    assert_eq!(b.usage(p.provider).unwrap().daily_consumed, 3);
    let next = revise(&p, "fixture-vc-b", 2);
    assert!(ctl
        .apply(Some(2), &serde_json::to_vec(&next).unwrap())
        .is_err());
    assert!(b
        .install_fixture_policy(FixturePolicy::allowed(
            p.provider,
            "fixture-bypass",
            NOW + 3600,
            100
        ))
        .is_err());
    assert_eq!(ctl.status(p.provider).unwrap().unwrap().state, "revoked");
}
#[test]
fn managed_operator_race_cas_has_one_winner_and_direct_stop_is_atomic() {
    let s = Setup::new();
    let p = make(Provider::Qweather, "fixture-qw-a");
    s.install(&p, None).unwrap();
    let gate = Arc::new(Barrier::new(2));
    let mut handles = Vec::new();
    for rev in ["fixture-qw-b", "fixture-qw-c"] {
        let b = Broker::open(&s.broker.path, s.clock.clone()).unwrap();
        let ctl = OperatorFixture::open(b).unwrap();
        let gate = gate.clone();
        let n = revise(&p, rev, 2);
        handles.push(std::thread::spawn(move || {
            gate.wait();
            ctl.apply(Some(1), &serde_json::to_vec(&n).unwrap())
        }));
    }
    assert_eq!(
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .filter(|x| x.is_ok())
            .count(),
        1
    );
    assert_eq!(s.current(p.provider).unwrap().generation, 2);
    s.clock.0.store(0, Ordering::SeqCst);
    assert!(s.broker.revoke_provider(p.provider).is_ok());
    assert_eq!(s.current(p.provider).unwrap().state, "revoked");
    assert_eq!(s.current(p.provider).unwrap().generation, 3);
}
#[test]
fn injected_sql_failure_rolls_back_policy_cache_nonce_and_control_together() {
    let s = Setup::new();
    let p = make(Provider::Qweather, "fixture-qw-a");
    s.install(&p, None).unwrap();
    let q = grant(&s.broker, I, &p, "fixture-first", City::Shenzhen);
    complete(&s.broker, &p, &q, I, City::Shenzhen);
    s.sql(|db|db.execute_batch("CREATE TRIGGER test_fail_ops BEFORE INSERT ON fixture_operator_audit BEGIN SELECT RAISE(ABORT,'fixture-fail'); END;").unwrap());
    let p2 = revise(&p, "fixture-qw-b", 2);
    assert!(s.install(&p2, Some(1)).is_err());
    assert_eq!(s.current(p.provider).unwrap().generation, 1);
    assert_eq!(s.sql(|db| count(db, "normalized_result").unwrap()), 1);
    assert!(matches!(s.broker.admit(I, &q), Ok(Admission::Ready(_))));
    assert!(s.op.revoke(p.provider, 1).is_err()); // no false durable revocation acknowledgement
    assert!(s.broker.admit(I, &q).is_err()); // actual clone-local latch
    let b = Broker::open(&s.broker.path, s.clock.clone()).unwrap();
    let op = OperatorFixture::open(b.clone()).unwrap();
    assert_eq!(op.status(p.provider).unwrap().unwrap().state, "active"); // independent stop still required
    s.sql(|db| db.execute_batch("DROP TRIGGER test_fail_ops").unwrap());
    assert_eq!(op.revoke(p.provider, 1).unwrap(), 2);
    assert!(b.admit(I, &q).is_err());
}
#[test]
fn stored_projection_or_schema_downgrade_cannot_grant_or_reanimate() {
    let s = Setup::new();
    let p = make(Provider::Qweather, "fixture-qw-a");
    s.install(&p, None).unwrap();
    let q = grant(&s.broker, I, &p, "fixture-first", City::Shenzhen);
    complete(&s.broker, &p, &q, I, City::Shenzhen);
    s.sql(|db| {
        db.execute(
            "UPDATE fixture_operator_current SET digest=zeroblob(32)",
            [],
        )
        .unwrap()
    });
    assert!(s.op.status(p.provider).is_err());
    assert!(s.broker.admit(I, &q).is_err());
    s.sql(|db| db.pragma_update(None, "user_version", 1).unwrap());
    assert!(Broker::open(&s.broker.path, s.clock.clone()).is_err());
    assert!(s.broker.admit(I, &q).is_err());
}

#[test]
fn unknown_spend_blocks_new_reservations_and_pending_sends_across_cities() {
    let s = Setup::new();
    let p = make(Provider::Qweather, "fixture-qw-a");
    s.install(&p, None).unwrap();
    let q = grant(&s.broker, I, &p, "fixture-uncertain", City::Shenzhen);
    let r = grant(&s.broker, J, &p, "fixture-other", City::Beijing);
    let a = flight(&s.broker, I, &q);
    let b = flight(&s.broker, J, &r);
    let t = s.broker.begin_send(&a).unwrap().unwrap();
    s.broker.mark_unknown(t).unwrap();
    assert!(s.broker.begin_send(&b).is_err());
    let u = s.broker.usage(p.provider).unwrap();
    assert_eq!((u.daily_consumed, u.daily_reserved), (1, 1));
}

#[test]
fn uncertain_provider_rejects_a_fresh_city_on_reopen_but_other_account_remains_usable() {
    for abandoned in [false, true] {
        let s = Setup::new();
        let p = make(Provider::Qweather, "fixture-qw-a");
        let other = make(Provider::VisualCrossing, "fixture-vc-a");
        s.install(&p, None).unwrap();
        s.install(&other, None).unwrap();
        let a = grant(&s.broker, I, &p, "fixture-uncertain", City::Shenzhen);
        let t = s
            .broker
            .begin_send(&flight(&s.broker, I, &a))
            .unwrap()
            .unwrap();
        if abandoned {
            drop(t); // process lost a consumed dispatch; no completion observed
            s.clock.0.store(NOW + FLIGHT_SECONDS, Ordering::SeqCst);
        } else {
            s.broker.mark_unknown(t).unwrap();
        }
        let b = Broker::open(&s.broker.path, s.clock.clone()).unwrap();
        let r = grant(&b, J, &p, "fixture-new-city", City::Beijing);
        assert!(b.admit(J, &r).is_err());
        let u = b.usage(p.provider).unwrap();
        assert_eq!(
            (
                u.daily_reserved,
                u.daily_consumed,
                u.monthly_reserved,
                u.monthly_consumed
            ),
            (0, 1, 0, 1)
        );
        let r = grant(&b, I, &other, "fixture-separate-account", City::Beijing);
        complete(&b, &other, &r, I, City::Beijing);
        assert_eq!(b.usage(other.provider).unwrap().daily_consumed, 3);
    }
}

#[test]
fn dropping_old_revision_marker_cannot_reopen_a_retired_revision() {
    let s = Setup::new();
    let p = make(Provider::Qweather, "fixture-qw-a");
    s.install(&p, None).unwrap();
    let second = revise(&p, "fixture-qw-b", 2);
    s.install(&second, Some(1)).unwrap();
    s.sql(|db| {
        db.execute(
            "DELETE FROM fixture_policy_revision WHERE provider=?1 AND revision=?2",
            params![p.provider.id(), p.revision],
        )
        .unwrap()
    });
    assert!(s.op.status(p.provider).is_err());
    assert!(s.install(&revise(&p, "fixture-qw-a", 2), Some(2)).is_err());
}

#[test]
fn damaged_policy_revision_index_or_missing_tombstone_blocks_authorization() {
    for sql in [
        "UPDATE fixture_policy SET revision='fixture-other'",
        "DELETE FROM fixture_policy_revision",
    ] {
        let s = Setup::new();
        let p = make(Provider::Qweather, "fixture-qw-a");
        s.install(&p, None).unwrap();
        s.sql(|db| db.execute_batch(sql).unwrap());
        let q = raw(p.provider, &p.revision, "fixture-query", City::Shenzhen);
        assert!(s.broker.authorize_fixture(I, &q, NOW + 60).is_err());
    }
}
