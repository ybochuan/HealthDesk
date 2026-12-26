# HealthDesk weather broker (W-S0-A, synthetic candidate)

This standalone library is an **offline engineering fixture**, not a deployed
weather service, a supplier adapter, an account-login system or evidence that
a supplier grants commercial use. It has no HTTP listener/client, credentials,
health/archive/desktop dependency, production authentication, paid source,
provider fallback or external network call. All five real sources are closed
by default. Only explicit `FixturePolicy` and `fixture-install-…` harness
authorization can exercise the synthetic current-observation path.

Run from this directory, using an independent target directory if needed:

```sh
cargo test --locked
cargo build --locked --release
cargo fmt --check
```

The checked-in `tests/fixtures/wire-v1.json` is the exact W-S0-C frozen
fixture (SHA-256
`7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`).
The current wire has seven required query fields; unknown, duplicate and
unimplemented product/history fields fail closed. Identifiers are bounded
to 96 ASCII alphanumeric, hyphen and underscore bytes, and queries to 4 KiB.
The error producer emits only the frozen schema version, safe nonce (or
null for malformed input), status and code. No retry deadline is emitted.
The current successful response contains only the fixed public scope and
normalized observation source, timestamps, attribution, TTL, cache state
and nullable values. Other product response DTOs and real suppliers remain
unimplemented.

## Transaction and failure model

- Multiple independent broker instances open the same dedicated SQLite
  file, with `BEGIN IMMEDIATE` and full synchronous commit. The account-wide
  and product-specific daily/monthly budgets are four checked reservations
  in one transaction. All cost values and caps are integers. The only
  implemented authoritative fixture billing time zone is UTC; unknown
  unit, territory, terms, hard-stop or zone closes admission. Policy/ID
  changes cannot create another account budget ledger for the same window.
- The trusted harness time source is out-of-wire. Its high water is durable,
  even when an operation is rejected. Rollback/unknown time closes positive
  operations. The explicit negative operations `cancel`, `revoke_provider` and
  `mark_unknown` instead use the same IMMEDIATE transaction without a wall
  clock, changing only durable denial/unknown state and never refunding,
  reserving or advancing high water. A negative storage failure closes
  this fixture instance and its clones to positive operations; that latch
  is not a proof of global revocation across independently opened instances
  or restarts. Policy revisions are single-use, and old authorization is
  not revived; a request digest binds its short-lived nonce and identity.
- A shipment is represented by a durable single-flight dispatch. Before a
  non-cloneable synthetic send ticket can leave `begin_send`, all four
  reservations become consumed in the same transaction. Pending reservations
  and lost/unknown sends never refund automatically or produce a second
  ticket. A valid other waiter may claim a still-pending flight when the
  first waiter cancels. Replays and cache reads recheck the individual grant
  and policy generation.
- Valid current results retain their original receipt time; the publication
  and cache read are transaction-linearized. Expiry is bounded by the
  supplied source expiry, source observation plus 1800 seconds, receipt
  plus the fixture TTL (at most 900 seconds), and policy lease. The fixed
  r1 freshness-rule label denotes the reviewed maximum; a stricter policy
  TTL shortens actual expiry without changing the wire rule. This is not a
  production source rule. Missing values stay null, but two missing values
  are not a valid current observation. Cache-denied display returns one result to the
  still-authorized sender without persisting payload. Invalid or cancelled
  delivery does not undo consumption. Expired payloads and old policy
  payloads are not returned. Cache reads revalidate the stored dispatch
  scope, required nullable fields, canonical source, value ranges and
  row/body expiry using the producer normalization invariants. Malformed
  rows fail closed, with no repeated upstream work. This is not a
  cryptographically authenticated snapshot or proof against arbitrary
  valid-shaped rewrites or ledger rollback.
- Nonce, dispatch, policy history and window tables are bounded and fail
  closed rather than silently resurrecting old retries. A synthetic
  in-flight deadline and per-install new-grant limit apply.

## Evidence and open gates

Tests include 100 simultaneous installations across two instances sharing
one real temporary ledger; separate account and product hard stops under
competing cities; exact nonce replay and revision revocation; cache hit and
expiry; cancelled and surviving waiters; all-provider default deny; fault
at reservation/consumption and a real abruptly exiting child process after
durable consumption. They use fake clocks/policies/observations and no
supplier requests.

WA01 and the exercised portions of WA03–WA09, WA11–WA12 have synthetic
evidence only. WA02 supplier protocol/transport, WA10 circuit breaker,
non-UTC/DST billing rules, multi-product normalization, official alerts,
cryptographic installation authorization, production rate/queue policy,
safe ledger backup/retention/recovery and explicit unknown-flight
reconciliation are **not complete**. Lost in-flight work intentionally
remains conservative, not an automatic retry. No claim of provider
licence, real budget, HA/network fencing or delivery guarantee is made.
HTTP transport and actual upstream-send/response-delivery fencing,
credentials and operator deployment require a separate reviewed
integration and actual provider permission. No W-S0 client or W12 history
entry is connected by this package.
