# W-S1 native lifecycle harness (isolated candidate)

This crate includes the actual core `access_context.rs` with a minimal
error-code alias, plus the W-S0-B DTO/validation module and the new
native owner. It does **not** compile or mount Tauri, Accounts, existing
network_policy owner, renderer, provider calls, or W12 storage. The
positive context/clock/grant mint is available only under `cfg(test)`.
The non-test owner is disabled and has no enable facility.

```sh
cargo test --locked --offline --manifest-path p1/core/tests/weather_service_runtime_s1/Cargo.toml
cargo check --release --locked --offline --manifest-path p1/core/tests/weather_service_runtime_s1/Cargo.toml
```

Use an independent target directory. Tests use synthetic public-city data,
a real SessionLease/OperationGuard/AccessBarrier, deterministic synthetic
wall and monotonic time, and no I/O to a weather service. The crate's
independent lock avoids modifying the application or broker package.

## Contract for a later integration owner

- Authenticate and capture native account/principal/member/installation,
  generation and revisions through the existing Accounts/member-authority
  and P4 policy owner. A new, explicit consent for the **first-party
  weather-query destination** and selected public city and product is
  required; no older provider credentials or direct-route permissions
  may be reused. Do not construct Scope from serialized renderer values.
  The local scope binding does not leave this process; Dispatch contains
  only the seven frozen v1 public fields.
- One local slot: idle → prepared → confirmed/ready → one Dispatch →
  running → validated response → delivered → consumption. Reject incorrect
  or stale handles. Refused confirmation, cancellation, dropped worker,
  new context, revoked grant and invalid clocks retire old work. A server
  disabled/revoked/license-pending error also retires local context.
  The dispatch contains no host; resolve only the reviewed fixed
  first-party identity later. It is not an independent send authorization
  nor retry capability.
- Hold fresh authority through every transition and publish check. The
  local Mutex makes these candidate transitions linearizable with
  local cancellation/context replacement. The existing AccessBarrier is
  atomic and invalidated by OS outside the Accounts mutex. Joining the
  real native pre-send/final-publication fence and the renderer generation
  checks is still mandatory; this candidate does not prove atomicity with
  later IPC serialization, actual OS events or renderer paint. A delayed
  response must be withheld, including a delayed error.
- Caller must deliver only the value consumed by validate_delivery, after
  rechecking its scoped renderer lifecycle. No state call returns weather
  values; no source history or W12 receipt is produced. Gateway result IDs
  and public fact digests are not native archive authorization.
- No actual first-party origin, upstream key, direct route, real HTTP/TLS,
  capabilities negotiation, automatic refresh, fallback, production policy
  gate, IPC command, error-code registration, member archive write or OS
  hook is installed now. The returned weather-service error names are
  contract semantics pending shared registry integration. Real permission
  and actual Windows acceptance remain separate.

## W-S1 clock/revocation follow-up

Four additional negative controls were first reproduced against the exact
original candidate: cancellation on missing/backwards clock, denial with
an expired operation guard, old session/policy generations, and reopening
a retired scope after the clock recovers. Cancellation now clears an
exact process-local handle before any positive clock/guard check. A
native deny/disable retires context and records a nondecreasing policy
watermark without requiring the earlier positive permit. Clock faults
retire context and preserve the high-water sample. A new login cannot
alone undo a policy denial.

The positive fixture owner binds one installation and requires
nondecreasing installation-scoped policy, device epoch and consent
revisions, monotonic native session serials, and a new serial for a changed
member/principal/account. Following retirement it requires a fresh session
or increased authorization revision; following deny, an independently
reviewed policy/consent revision must advance. The production adapter must
supply those monotonic snapshots from the trusted native owner (not raw
per-account file revisions or stale renderer data). None of this creates a
production permit or proves durable cross-process policy storage.
