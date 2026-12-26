# W-S1 first-party weather native owner (closed integration candidate)

The new public discovery command is local-only and always returns
`schemaVersion: 1, mode: "disabled", runtimeAvailable: false,
actualAuthorization: false`, no policy revision, empty approved source/
city/product arrays, all display/cache/archive/backup/restore/export
permissions false, and a typed reason. It does not claim the user's
weather preferences were changed or any server was contacted.

The four registered Tauri names are:

- `p4_weather_service_capabilities`
- `p4_weather_service_prepare`
- `p4_weather_service_start`
- `p4_weather_service_cancel`

The latter three require the actual main-window check and member guard
from native Accounts and **always deny**. They use the existing generic
`internal.unavailable` for a closed service; malformed tickets use the
existing input-invalid code and stale session/window checks keep their
existing codes. This avoids labelling a weather-service failure as AI.
No new translated error codes have been registered. Request objects
accept only fixed enum selections or bounded ticket and confirmation
fields; no renderer-supplied fixture, policy, coordinates, health facts,
URL, host or key is a service input.

The owner is now registered in the native module tree; real session
lock, cleanup, idle expiry, member transitions, weather preference/provider
or authorization invalidations call its retire/prune hooks. The OS
notification path invalidates the existing shared AccessBarrier before
deferred cleanup, so future guarded work cannot use the old lease;
tray exit and actual window close additionally retire the owner.
No old direct-provider feature gate or route was removed. No actual
public service endpoint, configuration, permission mint, W12 write,
transport, UI integration or credential cleanup was added. The
cancellation command is also closed because no real ticket can be
created; native lifecycle invalidation remains independent of a live
clock or positive guard. The actual dispatch/publication fence and real
UI plus native provider migration still require later joint review.

## Reproduction (independent target)

```sh
cargo test --locked --offline --manifest-path p1/core/tests/weather_service_owner_s1/Cargo.toml
cargo check --release --locked --offline --manifest-path p1/core/tests/weather_service_owner_s1/Cargo.toml
node --test p1/core/tests/weather_service_owner_s1/wiring.test.cjs
```

The Rust harness imports the actual core error constants,
OperationGuard/SessionLease/AccessBarrier, wire parser, the lifecycle
and this owner: 5/5 after all 5 initial baseline cases failed.
The static Node checks inspect actual main/module registration,
lifecycle call sites and unchanged window ACL: 3/3 after two initial
baseline checks failed. Independent release check passed. These
checks are not a Tauri build, UI test or OS callback acceptance.

Actual full-project offline commands
`cargo check --locked --offline --manifest-path p1/core/Cargo.toml`
and `cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib p4_weather::service_owner_account_tests`
both stopped before compiling the application: missing `argon2` in the
isolated registry cache (exit 101). The cloud also lacked WebKit2GTK
and pinned OCR models. No GUI dependencies were installed and
the new real-Accounts fixture test has **not run** in the application.
The integration gate must run that test, complete Rust/Tauri source
and Windows/WebView acceptance separately.

The unchanged shared error inventory checker reported four known
candidate discrepancies: new non-error state word `disabled` (two
messages), expected occurrence count 1447 instead of 1426 and files
135 instead of 132. These arise from the mounted candidate sources,
not new error code values. The shared generated files remain untouched;
the integration owner must classify/synchronize the union of all
candidate changes and rerun the full checker before merge.
