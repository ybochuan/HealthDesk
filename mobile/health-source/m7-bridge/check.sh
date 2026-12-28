#!/usr/bin/env bash
# Detached frozen contract bridge. Reads authorized Git objects or a byte-verified export.
# Never launches Android, reads a device or uses network.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
u="$(cd "$here/.." && pwd)"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
take() {
    local name=$1 ref=$2 path=$3 sha=$4
    if [[ -n "${FROZEN_M7_HANDOFF_ROOT:-}" ]]; then
        cp "${FROZEN_M7_HANDOFF_ROOT}/$name" "$tmp/$name"
    else
        git -C "$u" show "$ref:$path" > "$tmp/$name"
    fi
    [[ "$(git hash-object "$tmp/$name")" == "$sha" ]] || { echo "Frozen blob mismatch: $name"; exit 1; }
}
take Scope.kt b7f422619aef3fff37c2aed776514a12c32821ea mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Scope.kt c8e175cefe4e94f62d73f210fb4ed8c30bf12293
take SleepRules.kt b7f422619aef3fff37c2aed776514a12c32821ea mobile/android/contract/src/main/kotlin/org/healthdesk/contract/SleepRules.kt f300163ade6e19504f7361d06a469bff1c62e8ba
take DailyStepRules.kt b7f422619aef3fff37c2aed776514a12c32821ea mobile/android/contract/src/main/kotlin/org/healthdesk/contract/DailyStepRules.kt cb3d8b5f86d6ab4d1a3ff2545a87c3b1969cb937
take verification-metadata.xml b7f422619aef3fff37c2aed776514a12c32821ea mobile/android/gradle/verification-metadata.xml 1411e81e73806521eac80ff8fa50aea078fd52b7
take SigMeasurement.kt c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812 mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/SigMeasurement.kt e52fbab9fe74dcfa27e0bd5258826b130db3afa8
take SyntheticBle.kt c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812 mobile/android/m7Lab/src/main/kotlin/org/healthdesk/ble/SyntheticBle.kt 889778c76a5d765e60a5dca4d699e56c9cac3ccc
take Contract.kt 10150133290f2c69fe38ac3abed83a0539ee2b26 contracts/health-exchange-p1/kotlin/Contract.kt 7fd1e4886f0a1ab71e189da6fbacc9c26f8765e9
take TypedContract.kt 10150133290f2c69fe38ac3abed83a0539ee2b26 contracts/health-exchange-p2/kotlin/TypedContract.kt 4f4852d898f1f3bbee81f4fdda06667138c6f217
take P2b.kt 10150133290f2c69fe38ac3abed83a0539ee2b26 contracts/health-exchange-p2/next/kotlin/P2b.kt 620f8ca56ee02d64ca9ec331c658989b2e8fd972
take p1-golden.tsv 10150133290f2c69fe38ac3abed83a0539ee2b26 contracts/health-exchange-p1/fixtures/golden.tsv 8f77e698dcfaf768840b4ab2a2941677c24a65be
take p2a-golden.tsv 10150133290f2c69fe38ac3abed83a0539ee2b26 contracts/health-exchange-p2/fixtures/golden.tsv 35459c985639f4858ee2342f4a086d693d8c533e
take p2b-golden.tsv 10150133290f2c69fe38ac3abed83a0539ee2b26 contracts/health-exchange-p2/next/fixtures/golden.tsv 97b75fe64f8fae9090c32a1e36ebef6ad950d0e7
export KOTLIN_DEPS="${KOTLIN_DEPS:?Set KOTLIN_DEPS to frozen 2.0.21 JAR directory}"
python3 - "$tmp/verification-metadata.xml" <<'PY'
from pathlib import Path
from xml.etree import ElementTree as ET
import os, hashlib, sys
root=Path(os.environ["KOTLIN_DEPS"])
meta=ET.parse(sys.argv[1])
names=("annotations-13.0.jar","hamcrest-core-1.3.jar","junit-4.13.2.jar",
       "kotlin-compiler-embeddable-2.0.21.jar","kotlin-daemon-embeddable-2.0.21.jar",
       "kotlin-reflect-1.6.10.jar","kotlin-script-runtime-2.0.21.jar","kotlin-stdlib-2.0.21.jar",
       "kotlinx-coroutines-core-jvm-1.6.4.jar","trove4j-1.0.20200330.jar")
for n in names:
    allowed={d.get("value") for a in meta.iterfind(".//{*}artifact[@name='%s']"%n) for d in a.findall("{*}sha256")}
    assert hashlib.sha256((root/n).read_bytes()).hexdigest() in allowed,n
assert hashlib.sha256((root/"jackson-core-2.16.1.jar").read_bytes()).hexdigest()=="f5f8ef90609e64fec82eb908e497dc7d81b2eb983fe509b870292a193cde4dfb"
print("Frozen JVM toolchain and Jackson 11/11")
PY
cp_jars="$KOTLIN_DEPS/kotlin-stdlib-2.0.21.jar:$KOTLIN_DEPS/jackson-core-2.16.1.jar"
# Only the verified compiler's exact dependency identities enter the compiler classpath.
compiler_cp=$(printf '%s:' "$KOTLIN_DEPS"/{annotations-13.0,hamcrest-core-1.3,junit-4.13.2,kotlin-compiler-embeddable-2.0.21,kotlin-daemon-embeddable-2.0.21,kotlin-reflect-1.6.10,kotlin-script-runtime-2.0.21,kotlin-stdlib-2.0.21,kotlinx-coroutines-core-jvm-1.6.4,trove4j-1.0.20200330}.jar)
compiler=(java -cp "${compiler_cp%:}" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 17)
mkdir "$tmp/fixtures"
export SPORT_FIXTURES="$tmp/fixtures"
python3 -B "$u/encode.py" "$SPORT_FIXTURES" | diff -u "$u/fixtures.sha256" -
"${compiler[@]}" -cp "$cp_jars" "$tmp"/{Scope,SleepRules,DailyStepRules}.kt "$u/src/main/kotlin" "$u/src/test/kotlin" -d "$tmp/source.jar"
java -cp "$tmp/source.jar:$cp_jars" org.healthdesk.source.BoundariesKt
"${compiler[@]}" "-Xfriend-paths=$tmp/source.jar" -cp "$tmp/source.jar:$cp_jars" "$tmp"/{SigMeasurement,SyntheticBle,TypedContract,P2b,Contract}.kt "$here/FrozenM7Bridge.kt" -d "$tmp/bridge.jar"
java -cp "$tmp/bridge.jar:$tmp/source.jar:$cp_jars" org.healthdesk.source.FrozenM7BridgeKt "$tmp/p2a-golden.tsv" "$tmp/p2b-golden.tsv" "$tmp/p1-golden.tsv"
