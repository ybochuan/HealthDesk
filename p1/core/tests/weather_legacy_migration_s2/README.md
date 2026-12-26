# W-S2 legacy weather credentials migration candidate (default closed)

## Current native integration

The four main-window commands are `p4_weather_legacy_status` (token),
`p4_weather_legacy_prepare` (token, request providerId),
`p4_weather_legacy_confirm` (token, request ticket and confirmed),
and `p4_weather_legacy_cancel` (token, request ticket). The actual
Accounts owner captures and revalidates account authority; no renderer
supplied account/installation, Host, coordinates, credential handle,
or Key reaches these commands. A member token is accepted by existing
account-owner policy only while its actual member lease remains live.

Status is schemaVersion 1, cleanupAvailable false, and exactly two
records (qweather, weatherapi). The historical credential table only
has those two providers. With the existing reviewed weather credential
metadata implementation compiled, native status uses its existing
strict get/slot/target and account/installation/AI collision checks;
it returns just absent, configured, bound-metadata, cleanup-pending,
or unknown. Otherwise the state is unavailable, **not** absent.
Bound-metadata means a matching database binding, not a WinCred
existence probe. No secret, host, revision, account, installation,
slot ID or raw OS state is sent to UI. In particular, cleanupAvailable
is false in all actual application builds.

All real cleanup prepare/confirm/cancel calls reject with the existing
generic unavailable result under actual guard checks. They do not mint
a ticket, consult a WinCred object, invoke the old revoke path, or access
the fake owner. The reserved positive preview is ticket/providerId/state;
reserved outcome is providerId/state (removed or cleanup-pending).
There is no shipped actual success response.

## Synthetic SQLite transaction proof

The test-only migration module uses exact old SQLite DDL (independently
compared against current actual source) with actual SQLite transactions
and a fake delete/contains interface. No read/write or operating-system
vault method is available. Tests use only synthetic identifiers, a real
native OperationGuard and isolated SQLite stores (in-memory or a new
temporary database). It is intentionally not the actual SQLCipher/WinCred
adapter; the existing metadata and GC helpers are unchanged.

Prepare freezes exact reviewed provider, account/install/member/
principal/native session serial, profile revision + host/protocol
identity, and slot revision + opaque handle. It accepts only an exact
currently bound, valid legacy slot with no existing target cleanup
journal; unknown, unbound, pending or mismatching state is refused.
The one-use synthetic task ticket is not the underlying credential
handle. Confirm consumes it even on denial, timeout, clock rollback,
revisions/handle changed, or upload/scope mismatch. A stale ticket never
consumes a different live ticket; explicit cancel is negative and does
not depend on a positive clock check. Actual lock/member/owner invalidation
must clear the future mounted owner just as it currently clears the
weather runtime.

At confirmed removal, transaction 1 uses IMMEDIATE plus exact row/scope
CAS to commit a tombstone (incremented revision, null handle/origin/
protocol) and precisely one cleanup journal marker. Before this commit,
failed writes/authority leave the old binding intact and never call
delete. A second database connection in a test observes that durable
tombstone/journal before the fake OS operation.

Transaction 2 uses IMMEDIATE to verify the exact unchanged historical
profile, expected tombstone, one exact GC row with expected intent, no
active slot reference, and current authority. Then it invokes fake
delete on exactly that one handle. **Only** confirmed absence,
matching journal removal commit, and a still-valid final guard yield
removed. A delete failure, uncertainty, or claimed delete with key still
present yields cleanup-pending, not removed. If authority is revoked
during the OS operation, discard successful delivery; preserve the
tombstone/journal and never resurrect the old binding. A real deletion
cannot be undone; the database and OS vault are not a single atomic
transaction. Existing unrelated or unknown GC entries are never swept.
Future retries need explicit target-provenanced recovery confirmation;
this candidate intentionally rejects previously pending cleanup.

The historical host profile row remains inert metadata for revision
and scope validation; configured after verified fake cleanup does
not mean a valid key exists. It must cease being a reachable endpoint
after cutover. Removing or changing its schema while a tombstone exists
would break the actual existing store's orphan-slot check. Do not
delete that row blindly.

Neither status nor candidate cleanup copies credentials to the shared
service, archive, member history, city/favorites, or AI. Source review
of family_backup.rs confirms family backup builds a new manifest,
selected member chunks and cabinet ledger rather than cloning the
account credential database; restore builds a fresh account schema
and remaps members. The actual native tests add metadata/guard and
family-restore non-inheritance checks (not run here).

## Joint atomic cutover checklist (NOT implemented by this independent candidate)

`WeatherAccessMode` supplies the tested native policy fragment:
Compatibility preserves existing candidate guards; SharedService
denies legacy key administration and direct send, and has no old
route fallback. It is not a renderer setting and does not by itself
authorize a new service. Old gates are intentionally unchanged now.

The coordinated integration must:
1. Introduce the reviewed trusted build/installation mode and native
   policy generation under the same root lease and account/native
   revocation fence. Ambiguous, missing or rolled-back cutover policy
   disables sends; do not allow a UI toggle or downgrade to revive
   old online grants. A single explicit activation must retire all
   old in-flight weather owners, shared caches, quotas and receipts
   before routing/display changes. Keep existing local city/favorites,
   weather environment history, and one-shot local positioning.
2. Gate both discovery and execution of old direct commands
   (main.rs p4_commercial_weather_available/products/prepare/start/
   validate-delivery, p4_weather_live_available/prepare/start,
   p4_air_live_available/prepare/start) and any actual old alerts/
   automatic refresh source. Gate owner-level prepare, start, run,
   final publication and native adapter send; do not just hide UI.
   Keep the separate local preference/positioning path without old
   network permission. Retire old local commercial quota activation
   as a production entry. The existing lifecycle invalidation remains
   available even when every positive command is closed.
3. Gate old p4_weather_credential and Host/Key write/revoke commands
   before old profile/OS activity. Add the same native mode restriction
   to p4_weather_credentials saved_weather_credential,
   weather_credential_current, resolve_weather_credential and the
   lower weather-only Key permit/read boundary in network_policy
   credentials/jobs and qweather/weatherapi endpoints. Do not change
   AI credential scope/permissions. The only new public legacy read
   entry is the metadata-only status; exact explicit verified migration
   is its own owner. No old direct Key is copied/reused as a service
   token or obtained as fallback by shared runtime.
4. Replace the test-only exact deletion candidate with a native
   adapter reusing the actual validated Stored/CredentialScope/Target
   and existing schema/CAS. Require OS dispatch/publication fence,
   root lease, exact one-use confirmed target, durable own-marker
   recovery with no generic drain of unknown entries and strict final
   authority. Independently prove crash boundaries, no resurrected
   authorization, and WinCred failures in isolated Windows tests.
   UI must distinguish configured, bound metadata, cleanup pending,
   unavailable, and **verified** removed without claiming physical
   credential state from an SQL status.
5. Integrate UI contract and only then jointly enable the mode switch.
   Keep actual shared service closed until approved provider, scope,
   service identity and deployment/permission gates. Prove debug old
   route calls cannot send, write, restore or fallback after cutover,
   including stale tasks and cross-account/installation restores.
   Verify family backup not inheriting this metadata, source archives,
   shared AI key functionality, city/favorites and W12 data unchanged.

## Evidence

Independent harness:
```sh
cargo test --locked --offline --manifest-path p1/core/tests/weather_legacy_migration_s2/Cargo.toml
cargo check --release --locked --offline --manifest-path p1/core/tests/weather_legacy_migration_s2/Cargo.toml
node --test p1/core/tests/weather_legacy_migration_s2/wiring.test.cjs
```
Observed initial 1/7 and 2/4 (expected RED); final 10/10 Rust, 4/4
static, Release checked. The standalone test module is not production
compiled. Full project offline check and focused actual native test
both failed before application compilation (argon2 unavailable, exit
101). No GUI or OCR dependencies installed. Real status and the two
new Accounts tests await full application compilation/Windows QA.
Shared error inventory checker found only two aggregate deltas
(1447→1455 non-error occurrences, 135→137 files); the union of
integrated candidates must synchronize and rerun the generated
inventory in the integration branch, not weaken the check.
