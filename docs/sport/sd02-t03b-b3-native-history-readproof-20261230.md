# SD02 T03-B3 legacy history native readproof (2026-12-30)

**Partial B3 native test-only candidate; not persisted SportRef, functional release or a legal write.** Parent 076a950db1e65aab9d219e37ce285d55eb1f19e7 (B2). Product ActivityEvent decoder, DDL/schema marker, existing TCX and hand-entry write path, old tests, UI/IPC, restore, transfer and main remain unchanged. The new helper in activity.rs is compiled only under all(test,feature="sport-workbench-candidate"); accounts_sport module is already under that same cfg. It reads the actual validated legacy event sequence in a real synthetic member's SQLCipher connection; explicit rollback, no commit or business write. No caller-supplied historical TCX boolean. Fixed staged FIT source/hash/owner evidence is recomputed, actual native member authority, ticket deadline, history digest, target revision and post-transaction guard checked. No grant, no new source or adoption; the only persisted-fit result remains Unknown.

## Behavior

- The history helper returns exact revision, effective active status, whether the active primary is TCX, and counts of live/retired TCX sources based on real tcxUndo batch relationships. An undone source is still represented by retired history; the presence or absence of TCX is readproof classification, not permission to write a future SportRef. Separately implement and validate the actual native durable reference resolver, exclusivity enforcement and new schema at approved later gates.
- Native test 1 uses actual manual create, TCX attach, select and undo; verifies states (revision/active/selected TCX/live/retired) (1,true,false,0,0), (2,true,false,1,0), (3,true,true,1,0), (4,true,false,0,1). Confirms stale ticket rejection after actual history changes, exact expected revision and source digest tamper rejection. Compares actual DB stamp and raw seq/payload around readproof, unchanged. No legacy source history is erased or promoted.
- Native test 2 uses actual standalone TCX import and undo, retained (2,false,false,0,1), no effective row. Unknown target fails, old ticket cannot cross member, same child FIT proof cannot observe absent old target. Current member DB stamp unchanged.
- Existing T02-C precision/minute, cross-midnight, native guard, two-connection stale history, TCX operations, and T03-A illegal old-payload rollback tests rerun unchanged. B3 does not establish durable FIT+TCX mutual exclusion or real new marker, does not write a legitimate sport event and does not authorize retry or synchronization.

## Real test execution (Linux auxiliary native, not Windows or product Release)

Actual source exports: 251/251 Git blobs from exact frozen parent verified before changes (238 core/source fixtures +13 additional text/binary compile fixtures). After implementation 248/251 identical and only the 3 planned .rs paths changed. Removing appended test-only code reproduces original activity.rs e5d6f2e92558bd966fe732fddb266eda121cdd99, accounts_sport.rs 8dbb66efdca06c36ed2ff41f21c8559af963d6e8, accounts_sport_tests.rs 87aa5acab40a6a1e489473f5bfd976c8ddbabe58. Four exact OCR resources independently matched pinned SHA-256; initial dictionary URL returned 404; the upstream v3.10.0 dictionary returned the same pinned hash. No OCR test run. Private Git clone could not authenticate; exact source blobs used instead, no credential access. Rust 1.101.0 official toolchain, Linux x86_64, actual bundled SQLCipher/openssl crate. Independent auxiliary Cargo.toml matching existing docs/sport/check_native.py Linux library approach: remove tauri and tauri-build only; path bound to actual frozen src/lib.rs; rapidocr-core load-dynamic only. Original Cargo.toml/Cargo.lock unchanged. Initial copied lock with --locked refused pruning (exit101); offline metadata pruned auxiliary lock but could not download archive (exit101); compared actual lock identity (name/version/source/checksum) old558→aux287, zero new identities, then real --locked build with public dependency downloads. All subsequent commands --offline --locked. Auxiliary lock SHA256 a305ea87862ba9c5f020d4fd779117479043164a38550c1557b9c3a20ae1049b. Not a Windows shell, real OCR, full production dependency graph, or complete library run; compiler warnings recorded, no new product lint correction.

Commands use actual auxiliary manifest and real library, synthetic member roots only:

~~~sh
cargo test --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate t03_b3 -- --test-threads=1
# first with minimal test-only method returning internal.unavailable (both behavior tests fail)
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate t03_b3 -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate accounts::accounts_sport::tests -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate activity:: -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate sport_tests:: -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --no-default-features -- --list
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --no-default-features activity:: -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --no-default-features sport_tests:: -- --test-threads=1
~~~

| Actual run | Result (exit) | SHA256 log |
|---|---|---|
| B3 behavior RED | 0/2, internal.unavailable, 101 | aa713262d60035d6557f28a75db3828777ddb995bd4360874e32100f61e6cac5 |
| B3 GREEN | 2/2, 0 | 298553b50c057a1db40daed4407026cf75f0ef62d4876d202043ff35fda2e440 |
| Owner T02/T03 including B3 | 24/24, 0 | 4becd188b5b7024b804ab2207e17bcf15b1e56f24e07f428abc1ca72a48422a5 |
| Candidate legacy activity/TCX | 4/4, 0 | 2b69a9ea41deda5cc539aae0a69bc2d95d18f26c6ef6bd469ad5931d874665c1 |
| Candidate sport layout/source bounds | 10/10, 0 | 7499ab672f3235fa95a07821f066e13afb6740d3575b894225d24169065c0e05 |
| Default test registration | 681, no B3/owner/candidate; 2 legacy refusal tests retained, 0 | 79a21fe635663ada0cdc0d3bf9c00996ddb0ea7b1fd39b3f250b723c359ab5b8 |
| Default activity/TCX | 3/3, 0 | 5c70515db5303ab31812692f2e4345a2cfcf8d88bf41e0cc164aaadeea0f75f0 |
| Default legacy marker refusals | 2/2, 0 | e00b58107e3db7ebd4f0ca7878e060a5b4f03789a2fb03434d2780e53f169363 |

Three distinct candidate regression filters total 38/38 including B3; do not add B3 twice or add these numbers to old Windows 43/43. Default 5/5 separately. Windows this exact tree not executed. No main/CI/Codex/UI/production schema/data writes; actual legacy CRUD operations took place only in owned synthetic test roots.

Next B4 exact marker/layout review, B1/B2 native facts/adoption and future formal resolver, approved legal SportRef persistence+old-EXE refusal, B5 restore/wire, actual UI and complete cross-platform tests remain open. No post-test inference of current legal write capability.
