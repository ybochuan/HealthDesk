# M8 four-APK preparation dry-run (test-only)

Parent: 0ff1a2b22d222a7ea67593af9fddfc0cae5b888f. No executable build/sign/install/upgrade implementation. This dry-run adds a non-executing source snapshot and SDK metadata validator; it does not change the preceding four-metadata contract, original frozen prepare_upgrade_build.py or verify_upgrade_pair.py, production files, M8 gates, or real native template.

## Verified

- 2 x 12 exact raw Git blob files independently exported into standalone old/new pure snapshots; both snapshots had no .git metadata, reparse paths or other files. Source blobs all exact 24/24. The same preflight performed actual raw Git blob checks on these copies. A complete source tree is **declared**, not verified by a twelve-file subset.
- Existing installed SDK metadata only: Android platform 36 rev2 source.properties SHA256 72291ff6611dbfc46fdfb6de2821c4a62c87befa5200713847eda426e3a501c2; Build Tools 36.0.0 source.properties SHA256 7dee6632e9ad6cb111da2bb99d747211e27927061b1276d040bb1d71fded5ebb. These small exact files were copied into a separate pure metadata directory; no tool executable was run; metadata verification cannot establish SDK byte provenance, build success or device state.
- Initial test-only RED: 26 tests with 25 intentional failing assertions and 1 existing pure no-mutation test passing, exit 1. GREEN: 26/26, 3.021s, exit 0. Combined with the unchanged parent metadata test module: 59/59 in 2.918s (33 previous cases are regressions, not new native tests).
- Actual dry-run CLI on the locked 24 blobs/two SDK metadata files emitted UNAPPROVED_DRY_RUN_ONLY, native_template_status=MISSING_NOT_FROZEN, source_blob_count=24; actual_artifacts=0, native_methods=0, approved=false, executable=false, build_executed=false, signing_executed=false, device_started=false. No key, password, actual APK or user data read or created; real source/project/main remained unchanged. This is not a four-APK build, signer attestation, SDK tool verification, original in-place upgrade, portable archive or new native test.

Local evidence SHA256 (original logs/JSON retained locally):

| Item | SHA256 |
|---|---|
| m8_dry_run.py | c7255c97fab80add8b2f0a0c53af75f4edbd37cd0c0b2ba3a6c477ddf1b09ded |
| test_m8_dry_run.py | be84583555cbdf3bf7cc5518a19b12fe59b41f146aa8bd9df59f0f8233bd2d7b |
| final RED log | 6843e8dcf441dfab8dda5871a5cdbdd358e5f979e053649e93d4fa5be54b4da4 |
| GREEN log | 4b2a830bc7d730db93ebdc225d2cc0fe34931341e10e8cadc5271fc827df722a |
| combined regression log | 745cc756bddf26848eb8bea57763ddf958024c29eaf094bf1e387ced426a140c |
| actual dry-run JSON | 0a8307391e2db4854f93786cd50ec126c56602d331ebb0ad7abf17ddd132de7e |

## Guard and reproducibility

Only read the internally fixed twelve source filenames from each track; require exact whitelist/directory shape, ordinary files, no symlink/reparse/Git metadata or overlapping source roots, no unlocked files, and bounded byte reads with pre/post metadata consistency. Two exact SDK metadata filenames/hash/values are required. The optional native template must be supplied as a separate pure snapshot containing only the exact androidTest template path, and pinned SHA256; any hash match is only HASH_MATCH_NOT_REVIEWED. The test driver never takes an entire checkout or uses copytree; its independent input validator explicitly copies approved raw files into disposable temporary fixtures. Windows real symlink creation has not been attempted here: no claim of a new OS reparse test result.

For rerun, export **only** the 12 raw committed Git blobs per role from the locked source commits in m8_pair_contract.TRACKS and paths in m8_dry_run.SOURCE_PATHS. Use a new sibling fixture directory named fixtures with old/new/sdk-metadata directories, no .git. Copy just the two source.properties files above into sdk-metadata/platform-36.properties and sdk-metadata/build-tools-36.0.0.properties. Never use a working checkout as a snapshot. Then run:

~~~text
python -B -m unittest -v test_m8_dry_run test_m8_pair_contract
python -B m8_dry_run.py --dry-run --old-snapshot <pure-old> --new-snapshot <pure-new> --sdk-metadata <pure-sdk> --run-id <32-lowercase-hex>
~~~

No execute/build/sign/install mode or command-generation facility. Output is stdout JSON only. The fixed tasks list and version/paths are declarative; descriptor digests are **not actual Gradle overlay byte hashes**. Actual APK/signature hashes remain null, password/key creation is false. A valid-looking run id, path, template or SDK metadata does not confer execution approval.

Next gate remains the actual separately reviewed and locked synthetic native old/new seed/observe test template, followed only after user approval by a new isolated four-artifact signed build using the real official SDK checks and independent approved freeze. No actual signing, build, device or native validation has begun.
