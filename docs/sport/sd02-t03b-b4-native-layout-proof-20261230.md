# SD02 T03-B4 native marker/layout fixture proof (2026-12-30)

**Partial B4 native test-only evidence; no production schema or new version assigned.** Parent 473bfccd72ead066dcd361e4259444cb9543b916 (B3). This adds only a cfg(feature) submodule within existing cfg(test) sport_tests.rs and its test-only helper. Original test module byte-for-byte unchanged when added module declaration removed (371907bc9b0edc74b4d31bd310b17e64d3e62925). No production Rust, formal DDL, live profile gate, backup writer, API, UI or sync changed.

## Actual findings

1. Exact existing **declared marker identity set**: 1–10 legacy base plus 11–15 × {0,100,200,300 member/cabinet flags} × {0,400,1200,2800 ingest/device/manual families} = 90 distinct marker values. Real member_records::base_version and cabinet_links/ingest_ledger marked/device/manual predicates agree on all 80 modern combinations. Independent enumeration of the range −1..6400 and explicit outliers agrees exactly with the old-opener predicate. Candidate +3200 is disjoint in this inventory only and is **not allocated**. This is not a positive payload/schema/recovery proof for every marker, especially not proof of R3 receipts or real private-space data.
2. Actual gap preserved as an explicit regression observation: an independently created *encrypted synthetic* DB at old marker 11 with the declaration-only sport layout and one synthetic sentinel table was accepted by the frozen legacy Rust **read-only** opener. Original source schema, bytes and sentinel unchanged. Original same_layout rejected the extra objects. The new test-only strict fixture gate rejects this unmarked reserved sport namespace. This is not a successful legacy EXE refusal test; no real archive, user file or writable old product opening performed. It demonstrates why new sport facts and version marker must be committed atomically and why the exact old release EXE rejection remains a hard gate. The legacy opener is not fixed by this test.
3. Real fixture gate refuses incomplete member/cabinet/ingest/device/manual markers, unknown marker, case-varied sport view/table, temp shadow and reserved archive-scope objects without modifying the fixture. Exact existing member-record schema/marker is verified using its original ensure path. Known W12 optional live layout remains compatible with its original marker; dropping its table and misusing the archive reserved scope fail. Original W12 layout/header gates were reused, not replaced.
4. Guard is scoped to known fixture marker/domain and reserved names; it does not establish complete arbitrary storage schema validation, authorized adoption/rollback or formal durable SportRef acceptance. All B4 reads are isolated fixture-only; legacy CRUD tests operate only on synthetic roots. Actual production guard and marker allocation still require T04 design approval and exact Windows/old-EXE proof.

## Actual cloud verification

Freeze 251 raw Git blobs from parent, 251/251 matched; after tests, 250 unchanged and only sport_tests.rs declaration changed, plus new file. Four OCR resource SHA-256 match exact pins; no OCR execution. Rust 1.101.0 Linux native auxiliary library approach matching earlier B3, original source/lock unchanged, remove only Tauri/tauri-build and use rapidocr load-dynamic in isolated manifest. Auxiliary Cargo.lock contains 287 identities all in original 558 (0 new package/source/checksum identities), digest a305ea87862ba9c5f020d4fd779117479043164a38550c1557b9c3a20ae1049b. Real bundled SQLCipher/openssl. Independent dependency resolution and lock compare then --offline --locked. Existing compiler warnings preserved. Not a Windows EXE or release build.

~~~sh
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate t03_b4 -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate sport_tests:: -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate accounts::accounts_sport::tests -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate activity:: -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate w12_optional_bundle_exact_layout_and_old_versions -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --features sport-workbench-candidate w12_s3b2_live_profile_cannot_open_archive_only_scope_header -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --no-default-features -- --list
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --no-default-features activity:: -- --test-threads=1
cargo test --offline --locked --manifest-path aux/Cargo.toml --lib --no-default-features sport_tests:: -- --test-threads=1
~~~

Actual RED with minimal test-only skeleton 0/4 (three internal.unavailable, one expected nonempty inventory vs empty), exit101; after minimal fixture gate GREEN 4/4, exit0. Distinct candidate regression: sport14/14, owner24/24, activity4/4, W12 two existing tests 1/1 each = 44/44 including B4, not added to prior 38/38 or old Windows43/43. Default registration 681, B3/B4 and real candidate 0, legacy 3 activity + 2 layout = 5/5. No ignored or skipped within the targeted executed groups. Windows exact tree and actual old release EXE still not run. No remote CI, main merge or day-use release.

## Actual log hashes (raw logs retained locally)

- red-native.log: 6baf0e4820f7800e9a4695549ccf9efcf95e74aed6f2cd929b83dd1a79544a10
- green-native.log: 3730028916ce28cbfffc121d3bd72eccce008b2a4c726d760bc4b944ca26e67f
- regression-source.log: 5d8c5e55f33f37d81946a888a1760ec872d55c7b7444fe67d7ecc6c4b45ab376
- regression-owner.log: da88ac859773ebde073c3c85a5bf2772bf2379b0c32bbb98489e9a3fa9702d52
- regression-activity.log: 54e96df3a992f8bfac4f62991bb860f684bb3336940e4d40fc1eca979837d34f
- w12_optional_bundle_exact_layout_and_old_versions.log: bc353c3337ab339934694d79dc47527edbcf8ce503ebf3dcbd039ebe34f860ff
- w12_s3b2_live_profile_cannot_open_archive_only_scope_header.log: eb43fa49f680bfc01aeb372921c2dc1bd63d7158a59e192ea587646688a8b3d4
- default-list.log: ed6b1252047a96a1bd83077a2baf740967b988c418d2e2d8633ff32fe093792f
- default-activity.log: bb7c01a4a49bb6cef21377e7112a8fcadf5aa1dc2998e1c0bd68fc4dfb8db642
- default-layout.log: 863c091f7fc484b9cc295308b15a6159476c882a412c4e51b225725a6ae58298

Next: formal marker/layout allocation and native B1/B2 proof, B5 restore/wire strict gates, then approved T04 transaction. No production data or current legacy file was exposed.
