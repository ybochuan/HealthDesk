# M8-08e mobile dependency inventory and M8 closeout checkpoint

2026-12-30. **Source-lock inventory only; not a final APK SBOM, artifact verification, legal approval or M8 closure.** Parent M8 R2 3b28317fa71c0a558ff492482b10f4485da980d5. Actual source 82bbc8e7229e8d1dbb9c54568364e2d34082f494, same seven Git blobs in parent R2. No production sources, CI, dependency versions, keys, permissions or release artifacts changed. No Windows or Android device access.

## 08e actual cloud evidence

Python 3.12.16; independently read the six existing Gradle lockfiles and verification-metadata.xml from the authorized committed source; recomputed Git blob IDs, 7/7 exact. Actual source-lock check exited 0. The tests cover strict coordinate/configuration parsing, duplicate/conflicting versions, empty marker, namespace/artifact identity, missing/ambiguous digest, disabled metadata, missing coordinate, exact input hash, and false artifact/license completion. Initial red against deliberately incomplete parser: 9 tests, 21 FAIL subassertions and 1 error, exit1. Final green: 9/9, exit0. Actual inventory command exit0.

| Scope | Unique locked coordinates |
|---|---:|
| Ordinary app all configurations | 257 |
| Health Connect variant all configurations | 275 |
| Contract | 25 |
| M6 laboratory | 19 |
| M7 laboratory | 21 |
| Settings | 0 |
| Union over locks | 280 |
| Verification metadata components | 520 |
| Verification metadata artifact SHA-256 declarations | 927 |
| Locked components absent from metadata | 0 |
| Metadata not referenced by these six locks | 240 |

Ordinary debugRuntimeClasspath 86; HC debugRuntimeClasspath 97; ordinary/HC debugAndroidTestRuntimeClasspath 80 each. Both release runtime lock coordinate sets are exactly the same 84 coordinates, listed in release-runtime-lock.csv. These are resolution declarations, not the packaged graph: BOMs, duplicate/metadata variants, build-time dependencies and unused artifacts must not be treated as APK payload. The 240 metadata-only entries are not proof of dead dependencies. No removal recommendation is made. Dependency verification's committed configuration uses SHA-256 and verify-metadata=true, verify-signatures=false; this is not APK signer verification.

Run from this directory against a pure snapshot containing precisely the seven source inputs (paths relative to mobile/android):

~~~sh
python -B -m unittest -v test_inventory
python -B inventory.py <snapshot_android_dir> > inventory.json
~~~

Exact report includes all 280 coordinates with full lock scopes and declared artifact names/hashes. Generate the 84-row release subset by selecting either app lock scope releaseRuntimeClasspath in the JSON; status stays NOT_VERIFIED/NOT_REVIEWED. Reproducibility hashes (actual captured output):
- red log: 6c538ab94345d5971c58962e7d7e97db3dfa8a929b0377b0f9b386b573d9e07f
- green log: 0069cdf9da49bd5e0896b24a128838821ab756fc83d3fc548825a00f2fbf68c3
- complete JSON: e129c76a24deb5120608590d07cf6e09842b80f1fa280cc40800cade95d2cbd1
- release-runtime-lock.csv: 24139f11e0b2239706c2698b38af4486c85de3e0bd6468574708e037556de391

### Upstream license leads checked, not distribution approval

- SQLCipher Android 4.9.0: [exact upstream tag's BSD-style license](https://github.com/sqlcipher/sqlcipher-android/blob/v4.9.0/LICENSE). Verify the actual AAR and every linked native component, including their exact versions and original notices before distribution.
- Kotlin 2.0.21: [exact upstream tag Apache-2.0 license](https://github.com/JetBrains/kotlin/blob/v2.0.21/license/LICENSE.txt). Other Kotlin versions and embedded components need separate review.
- kotlinx.coroutines 1.7.3: [exact upstream tag Apache-2.0 license](https://github.com/Kotlin/kotlinx.coroutines/blob/1.7.3/LICENSE.txt).
- AndroidX: [official repository Apache-2.0 license](https://android.googlesource.com/platform/frameworks/support/+/refs/heads/androidx-main/LICENSE.txt), repository-level lead only, not each locked artifact.
- No license text copied into the project or claim that original attribution alone fulfills distribution. Reconcile actual APK/AAB files, transitive runtime modules and native libraries, original notices, source and license versions, restrictions, security vulnerability review and signature/ABI evidence; retain NOT_REVIEWED until review. No assets/medical-content rights are evaluated here.

## M8 closeout gate (original 08a–08e; do not expand denominator)

| Original task | Current evidence | Remaining hard gate |
|---|---|---|
| 08a signed upgrade/data preservation | Prior T08 legacy rejection actual Android 4K+16K 6/6; host four-APK metadata 33/33, dry-run historical 26/26, R2 44+33/77 leave template unapproved | Four actually built same-signed old v3/new v4 app/test APKs, exact frozen test-only overlays, witness redesign review, real uninterrupted in-place nonempty upgrade on each 4K/16K synthetic guest and independent portable new-key/new-space restore. Positive upgrade 0. No old artifact laundering. |
| 08b Windows same source artifact | D6 isolated 0.1.2→0.1.3 evidence, H9 Linux auxiliary and Android 4K/16K synthetic evidence | Verify actual same-source Windows Release and Android counterpart, Windows H9 receiver actual 0/1, real two-end receipt scope and no duplicate transmission. CI #23 pending separate evidence. |
| 08c privacy, accessibility, performance, rollback | Existing M1/M2 synthetic layout/auth evidence only | Fresh same-frozen-build privacy and failure/rollback, ordinary/real member isolation, targeted foldable/IME/TalkBack, 30-run physical performance / 10k records, battery and release logs; never mark unmeasured budgets passed. |
| 08d actual acceptance/support list | Evidence indexed by original T01–T11/08a–e, M1–M7 source merged; six new ordinary-domain F1 candidates outside M8 shipped scope | Build-specific T01–T11 results, explicit disabled capabilities, user/device/transport/support boundaries, archive recovery, release approval; pending items remain visible. |
| 08e SBOM and rights | This actual source-lock inventory 7/7, 280 coordinates and 927 SHA-256 declarations, 9/9 parser regression | Actual artifact/package graph and native payload hashes, license texts/NOTICE and third-party distribution, SBOM and signer/ABI/security review. Actual artifact inventory/licensing approval 0. |

Cloud environment checked: adb/emulator/sdkmanager/Gradle and Android SDK absent, /dev/kvm absent. No new native build, signing, install or test. The 08a raw witness is still a separate synthetic app/test-only overlay requiring independent approval and native safety review; no generic SQL, reflection, key export, scope bypass or user archive. Continue with exact isolation and source lock; do not treat a synthetic or static pass as a native/production closeout.
