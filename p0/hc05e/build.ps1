# Run only in the separate 05e worktree with JDK17, SDK36/build-tools 36.0.0 on PATH.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Resolve-Path "$PSScriptRoot/../..")
$jar = "$env:ANDROID_HOME/platforms/android-36/android.jar"
$out = ".p0/seed"
New-Item -ItemType Directory -Force "$out/classes" | Out-Null
javac --release 17 -cp $jar -d "$out/classes" p0/hc05e/Seed.java
jar cf "$out/classes.jar" -C "$out/classes" .
d8 --lib $jar --min-api 36 --output $out "$out/classes.jar"
aapt2 link -I $jar --manifest p0/hc05e/AndroidManifest.xml -o "$out/fixture.apk"
jar u0f "$out/fixture.apk" -C $out classes.dex
zipalign -f 4 "$out/fixture.apk" "$out/aligned.apk"
if (!(Test-Path "$out/test.jks")) {
    keytool -genkeypair -keystore "$out/test.jks" -storepass synthetic -alias avd -keyalg RSA -validity 10 -dname CN=Emulator
}
apksigner sign --ks "$out/test.jks" --ks-pass pass:synthetic --out "$out/test.apk" "$out/aligned.apk"
apksigner verify "$out/test.apk"
