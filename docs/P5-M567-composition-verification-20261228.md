# P5 M5/M6/M7 independent composition verification · 2026-12-28

Product source frozen at cf7d6b142590347fc516cceff0432e5660388d1e, tree 529752b78d0b670ef3dddf5c8bd7f8223246e947. Three exact parents: caf9db2fbd6cb42bbdd024fd7a339b3506f54e7a, 6fc317e512c7eab8d0af5f49c79202b406e9a40c, c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812. Android 36, JDK17.0.21.1+2, Gradle8.11.1, existing strictly checked offline dependencies; no new SDK or device access in this composition step. Main retained f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88 at composition time. Ordinary artifact is an isolated debug inspection artifact, NOT a daily build.

## Executed configuration gates

7/7 positive :app:tasks --all invocations verified Debug exists, only all-off ordinary has assembleRelease; M4, M5 synthetic, M5 readiness, M5 HC, M6, M7 native fixture all omit Release. 15/15 pairwise app flag combinations rejected with explicit "Android application experiments are mutually exclusive"; M7 missing selected module rejected, readiness ABI unbound and invalid rejected (3/3). Independent parser inspected all 25 actual logs and exit files; aggregate validator exit 0. The PowerShell wrapper itself propagated its last expected negative exit 1; this was not counted as success. Matrix evidence SHA256 5165a9901ab76a439f686ef957388685193cdd49a9dd8b5e49807b967222fcef.

## Executed isolated builds and checks

Common flags: --offline --dependency-verification strict --max-workers 1 --no-daemon --console=plain --no-build-cache -Pkotlin.compiler.execution.strategy=in-process. Each row exit 0. No Gradle/SDK upgrade, no lock rewrite.

|Mode|Tasks|JVM|Artifact guard|
|---|---:|---:|---|
|ordinary :contract:test :app:assembleDebug|41 executed|46/46 contract|signature/SDK36/pkg/permissions+DEX pass|
|M5HC -Pm5Hc=true :app:assembleDebug :app:assembleDebugAndroidTest|65 (63 executed)|shared above|signature/SDK36/pkg/HC permissions+DEX pass|
|M6 -Pm6Lab=true :m6CareLab:test :app:assembleDebug :app:assembleDebugAndroidTest|69 (67 executed)|20/20 care|signature/SDK36/pkg/permissions+DEX pass|
|M7 -Pm7Lab=true -Pm7NativeLab=true :m7Lab:test :app:assembleDebug :app:assembleDebugAndroidTest|69 (67 executed)|59/59 fixture|signature/SDK36/pkg/permissions+DEX pass|

125 independent JVM cases, zero failed/skipped. All 7 app/test APK signatures independently verified; three app/test pairs shared the same per-build debug certificate. Debug signer SHA256 3c3ce3400f30997fcc02668903d5ba987cb1da885208bf9a25213bbe38017290. No production signing/publishing/installation. Compose test dependency resolution reported graph stabilization warning; build passed strict checked lock, not a new lint result. Native stripping retained libraries as-is; no ABI claim from this alone.

|app artifact|SHA256|androidTest SHA256|
|---|---|---|
|ordinary|895c54f57338a3161dd13749db49b7766774458c5e006e33bdda4b3cedd7b220|not built|
|M5 HC|bdefa485eee5fdc28811c6de09fc7ea611563b72125e045dbc5a31fd345405b4|a1248e4329dde131660c66d56575ac771aacc2858fbf0b70b5356a6f1ef3bb70|
|M6|2b15198506e5048ceb66b49c0268e02238250696e62dfdd89ed85d499d6fa7a6|3ba5f876a171c930c587126d6d23a6d0f9bc34c4ad8ff4bbb92b59295f101a31|
|M7|7b8d5dae19485c8a1c3f38867b00376de4cdd419a6cdf35c8dd4b7ab1c604e96|fdc0de2d286aac5ba8989979f699ef885bf0f44b9364f4ea4e53fdc2e0b2c88b|

Build log SHA256:
- ordinary 527ffe729a910ec2a91c0d3338706cb54c496a1854e1d5ee1272271edd90d0a1
- M5 HC 9ccc53766f3081a7479d9123814dbe6fcc4721b50d3f01f81e863bbd79ec1b36
- M6 2d7a9d16e674b47e2df8d09b884e5ee8c238717826dfe960c49d452dcb3564a7
- M7 06ef8827f791a799ea7b6a5a1b6ae11215ed3baa62c9e717e7ef35cd7b2aa068

M5HC exact requested permissions were READ_WEIGHT, READ_SLEEP, READ_STEPS, USE_BIOMETRIC, and its package's non-exported receiver permission. HC adapter present, other lane business classes absent; synthetic HcAuthority's shared type isn't itself a synthetic UI entry. Ordinary/M6/M7 builds lack network, HC, Bluetooth and location permissions; M6 additionally no reminder notification/exact alarm/boot permissions; ordinary and M6/M7 have only USE_BIOMETRIC and own receiver permission. All builds exclude detached M7 SDK callback/driver/subscription classes. Product checkout clean after build. Room/SQLCipher and cross-Rust m3.json identity checked before/after.

## Reproduction / limits

Run each flag separately. Do not combine variants. Use p0/verify_m5_apks.py for ordinary/M6/M7 (and M4/M5 synthetic when their APKs are built); p0/verify_m567_hc_apk.py with isolated M5HC APK and saved aapt dump permissions output. p0/verify_m567_configuration_logs.py rechecks each actual Gradle task-list log plus exit files (format: matrix-ordinary.log, matrix-m4.log, matrix-m5-synthetic.log, matrix-m5-readiness.log, matrix-m5-hc.log, matrix-m6.log, matrix-m7.log and matching -exit.txt; negative logs named reject-flagA-flagB, reject-m7-without-module, reject-readiness-abi-unbound, reject-readiness-abi-invalid). No need to reinstall official image or use a device for these checks.

Actual combined package native/4KB/16KB credential UI, delivery transport, physical phone, real Health Connect user data, real GATT/permissions, Android release APKs, new lint, M4/M5 synthetic/readiness combined-build APKs and actual P5 end-to-end release remain unverified. Constituent frozen native/16KB results apply only to their original signed bytes. M7 detached API36 contract remains detached: its verifier pins a distinct AOSP stub 738e6848…, local SDK36 android.jar D9EB9DA8… is not substituted or hash-override. This independent source branch is not main, not a functional all-on integrated application, and not an authorized release.
