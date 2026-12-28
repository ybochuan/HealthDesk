#!/usr/bin/env bash
# Pure F0 fixture using exact source roots; no app/DB/device/network. Toolchain/deps already prepared.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
desk="$(cd -- "${1:?desktop main checkout required}" && pwd)"
android="$(cd -- "${2:?frozen M567 source checkout required}" && pwd)"
reg="$(cd -- "${3:-$here/../../..}" && pwd)"
tools="$(cd -- "${M6_RUST_BIN:?Verified Rust bin directory}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Verified Kotlin/JUnit jar directory}" && pwd)"
vendor="$(cd -- "${M6_RUST_VENDOR:?Verified vendored source directory}" && pwd)"
papa="$(realpath "${M6_PAPA_TGZ:?Locked papaparse5.7.2 source archive}")"
export PATH="$tools:$PATH"
rustc --version | grep -E '^rustc 1\.101\.0 '
cargo --version | grep -E '^cargo 1\.101\.0 '
while IFS=$'\t' read -r ref file hash; do
 case "$ref" in 3a028883*) root="$desk";; b34ecaff*) root="$android";; e8da0217*|23c81c8c*) root="$reg";; *) exit 2;; esac
 actual="$(git hash-object "$root/$file")"
 test "$actual" = "$hash" || { echo "Source mismatch: $file ($ref)" >&2; exit 2; }
done <"$here/source-lock.tsv"
(
 cd "$deps"; sha256sum -c <<'JARS'
ace2a10dc8e2d5fd34925ecac03e4988b2c0f851650c94b8cef49ba1bd111478  annotations-13.0.jar
c5fd725bffab51846bf3c77db1383c60aaaebfe1b7fe2f00d23fe1b7df0a439d  trove4j-1.0.20200330.jar
9fa8cdd1de0dccffe154c997d423ec6b5f53cd6d9177e3a77a9b0de03fb1bc81  kotlin-compiler-embeddable-2.0.21.jar
b1a0a73c5022f8dd05a638c6b76b2bd7361818a1f3860ff2644133b1dd2bdb03  kotlin-daemon-embeddable-2.0.21.jar
3277ac102ae17aad10a55abec75ff5696c8d109790396434b496e75087854203  kotlin-reflect-1.6.10.jar
9c111f8d08ade455566272d561921adc2b2cb6b7a4ccee38d9829c5e3a1ca6a3  kotlin-script-runtime-2.0.21.jar
f31cc53f105a7e48c093683bbd5437561d1233920513774b470805641bedbc09  kotlin-stdlib-2.0.21.jar
c24c8bb27bb320c4a93871501a7e5e0c61607638907b197aef675513d4c820be  kotlinx-coroutines-core-jvm-1.6.4.jar
8e495b634469d64fb8acfa3495a065cbacc8a0fff55ce1e31007be4c16dc57d3  junit-4.13.2.jar
66fdef91e9739348df7a096aa384a5685f4e875584cce89386a7a47251c4d8e9  hamcrest-core-1.3.jar
JARS
)
# Cargo.lock uses only registry identities/checksums from current desktop lock. Cargo independently verifies vendored files.
python - "$desk" "$android" "$here" "$vendor" "$papa" <<'PY'
import json,sys,tomllib,hashlib,base64,xml.etree.ElementTree as E
from pathlib import Path
d,a,h,v,p=map(Path,sys.argv[1:])
locked={(x["name"],x["version"]):x.get("checksum") for x in tomllib.load((d/"p1/core/Cargo.lock").open("rb"))["package"]}
wanted=dict(((n,z),sha) for n,z,sha in (line.split("\t") for line in (h/"rust-locked-deps.tsv").read_text().splitlines()))
assert all(locked[k]==sha for k,sha in wanted.items()) and len(wanted)==47
for (name,version),sha in wanted.items():
 m=json.loads((v/f"{name}-{version}"/".cargo-checksum.json").read_text())
 assert m["package"]==sha
registry=[x for x in tomllib.load((h/"Cargo.lock").open("rb"))["package"] if x.get("source")]
assert len(registry)==39 and all(x["checksum"]==wanted[(x["name"],x["version"])] for x in registry)
gradle=E.parse(a/"mobile/android/gradle/verification-metadata.xml")
meta={}
for artifact in gradle.iter():
 if artifact.tag.rsplit("}",1)[-1]=="artifact":
  meta.setdefault(artifact.attrib.get("name",""),set()).update(x.attrib.get("value","") for x in artifact if x.tag.rsplit("}",1)[-1]=="sha256")
for row in (h/"kotlin-lock.tsv").read_text().splitlines():
 n,s=row.split("\t");assert s in meta[n]
npm=json.loads((d/"p1/web/package-lock.json").read_text())["packages"]["node_modules/papaparse"]
assert npm["version"]=="5.7.2"
assert "sha512-"+base64.b64encode(hashlib.sha512(p.read_bytes()).digest()).decode()==npm["integrity"]
print("Exact dependency identities: 47 locked crate closure/39 selected Cargo.lock, 10 Kotlin/JUnit, 1 npm")
PY
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo-home"
export CARGO_TARGET_DIR="$tmp/target"
mkdir -p "$tmp/crate/src" "$tmp/crate/.cargo" "$tmp/view/p1/web/src" "$tmp/view/p1/web/node_modules/papaparse"
# Build only in temp; source checkout untouched.
python "$here/extract.py" "$desk" "$tmp/crate/src"
cp "$here/"{Cargo.toml,Cargo.lock} "$tmp/crate/"
cp "$here/main.rs" "$tmp/crate/src/main.rs"
python - "$vendor" "$tmp/crate/.cargo/config.toml" <<'PY'
import sys,json
from pathlib import Path
Path(sys.argv[2]).write_text('[source.crates-io]\nreplace-with = "locked-vendor"\n[source.locked-vendor]\ndirectory = '+json.dumps(sys.argv[1])+'\n')
PY
for f in medication.ts encounter.ts episode.ts follow.ts cycle.ts lifestyle.ts; do cp "$desk/p1/web/src/$f" "$tmp/view/p1/web/src/"; done
python - "$papa" "$tmp/view/p1/web/node_modules/papaparse" <<'PY'
import sys,tarfile
from pathlib import Path
dest=Path(sys.argv[2])
with tarfile.open(sys.argv[1],"r:gz") as t:
 for m in t.getmembers():
  p=Path(m.name)
  if not p.parts or p.parts[0]!="package" or ".." in p.parts or p.is_absolute() or m.issym() or m.islnk() or m.isdev():raise ValueError(m.name)
 t.extractall(dest,filter="data")
for p in (dest/"package").iterdir(): p.rename(dest/p.name)
(dest/"package").rmdir()
PY
cp "$here/red/compatibility.rs" "$tmp/crate/src/compatibility.rs"
(cd "$tmp/crate" && cargo build --offline --locked)
rust="$tmp/target/debug/hd_m6_f0_contract_probe"
compiler="$deps/kotlin-compiler-embeddable-2.0.21.jar:$deps/kotlin-daemon-embeddable-2.0.21.jar:$deps/kotlin-reflect-1.6.10.jar:$deps/kotlin-script-runtime-2.0.21.jar:$deps/kotlin-stdlib-2.0.21.jar:$deps/kotlinx-coroutines-core-jvm-1.6.4.jar:$deps/trove4j-1.0.20200330.jar:$deps/annotations-13.0.jar"
testcp="$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar:$deps/junit-4.13.2.jar:$deps/hamcrest-core-1.3.jar"
make_kotlin(){
 java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$testcp" -d "$1" \
  "$android/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/"{CareTasks,CareJournal,CareReminders,FollowWorkspace}.kt \
  "$android/mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt" \
  "$android/mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/"{CareContractTest,CareJournalTest,FollowWorkspaceTest}.kt \
  "$reg/docs/quality/m6-b1-contract/B1Projection.kt" "$here/F0.kt" "$2"
}
make_kotlin "$tmp/red.jar" "$here/red/Compatibility.kt"
"$rust" native "$here" >"$tmp/rust.native.red"
java -cp "$tmp/red.jar:$testcp" f0.F0Kt native "$here" >"$tmp/kotlin.native.red"
set +e
"$rust" gate "$here" "$tmp/rust.native.red" "$tmp/kotlin.native.red" >"$tmp/rust.red.out" 2>"$tmp/rust.red.err"; r=$?
java -cp "$tmp/red.jar:$testcp" f0.F0Kt gate "$here" "$tmp/rust.native.red" "$tmp/kotlin.native.red" >"$tmp/kotlin.red.out" 2>"$tmp/kotlin.red.err"; k=$?
set -e
test "$r" -eq 101 && test "$k" -eq 1
grep -q 'assertions=79 failed=37' "$tmp/rust.red.err"
grep -q 'assertions=79 failed=37' "$tmp/kotlin.red.err"
printf 'Fixed-deny RED Rust=%s Kotlin=%s (37 each failed as expected)\n' "$r" "$k"
sha256sum "$tmp/rust.red.err" "$tmp/kotlin.red.err"
cp "$here/compatibility.rs" "$tmp/crate/src/compatibility.rs"
(cd "$tmp/crate" && cargo build --offline --locked)
make_kotlin "$tmp/green.jar" "$here/Compatibility.kt"
"$rust" native "$here" >"$tmp/rust.native"
java -cp "$tmp/green.jar:$testcp" f0.F0Kt native "$here" >"$tmp/kotlin.native"
"$rust" gate "$here" "$tmp/rust.native" "$tmp/kotlin.native" >"$tmp/rust.green.out"
java -cp "$tmp/green.jar:$testcp" f0.F0Kt gate "$here" "$tmp/rust.native" "$tmp/kotlin.native" >"$tmp/kotlin.green.out"
cmp "$tmp/rust.green.out" "$tmp/kotlin.green.out"
test "$(sha256sum "$tmp/rust.green.out" | cut -d' ' -f1)" = 6d5cd15827ebff2451ac40c9ee4d6087a68664ec5cec929053bc8d9a34bf7cd1
sha256sum "$tmp/"{rust.native,kotlin.native,rust.green.out,kotlin.green.out}
node --experimental-strip-types "$here/oracle.mjs" "$tmp/view" "$here"
java -cp "$tmp/green.jar:$testcp" org.junit.runner.JUnitCore org.healthdesk.care.CareContractTest org.healthdesk.care.CareJournalTest org.healthdesk.care.FollowWorkspaceTest
java -cp "$tmp/green.jar:$testcp" candidate.B1ProjectionKt "$reg/docs/quality/m6-b1-contract/vectors.tsv" >"$tmp/b1.kotlin"
node --experimental-strip-types "$reg/docs/quality/m6-b1-contract/oracle.mjs" "$tmp/view/p1/web/src/medication.ts" "$reg/docs/quality/m6-b1-contract/vectors.tsv" >"$tmp/b1.ts"
cmp "$tmp/b1.kotlin" "$tmp/b1.ts"
test "$(sha256sum "$tmp/b1.kotlin" | cut -d' ' -f1)" = cf1f8f0ebe461ebefccc7da881a3911e04fc513e8ff18a4e97428bf12f009ef7
java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$testcp" -d "$tmp/c1.jar" "$reg/docs/quality/m6-cycle-contract/"{CycleCandidate,CycleTest}.kt
java -cp "$tmp/c1.jar:$testcp" candidate.CycleTestKt "$reg/docs/quality/m6-cycle-contract/vectors.tsv" >"$tmp/c1.kotlin"
node --experimental-strip-types "$reg/docs/quality/m6-cycle-contract/oracle.mjs" "$tmp/view/p1/web/src/cycle.ts" "$reg/docs/quality/m6-cycle-contract/vectors.tsv" >"$tmp/c1.ts"
cmp "$tmp/c1.kotlin" "$tmp/c1.ts"
test "$(sha256sum "$tmp/c1.kotlin" | cut -d' ' -f1)" = 2b65add69aa7ee1ee45613c304c927f8209f5582e3ca03f791a603cf69a67f48
sha256sum "$tmp/"{b1.kotlin,b1.ts,c1.kotlin,c1.ts}
echo "F0 pure compatibility gate and C4 field candidate only. Native DB, actual authority/transport and OD1 envelope not changed."
