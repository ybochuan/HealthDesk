#!/usr/bin/env bash
# Frozen actual Rust/Kotlin/TS pure D1a; no native app, DB, SDK, network, or device.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
desk="$(cd -- "${1:?Frozen desktop f5d10138 source checkout}" && pwd)"
android="$(cd -- "${2:?Frozen PR20 2352bd source checkout}" && pwd)"
reg="$(cd -- "${3:-$here/../../..}" && pwd)"
old="$(cd -- "${4:-$reg/docs/quality/m6-f0-contract}" && pwd)"
tools="$(cd -- "${M6_RUST_BIN:?Verified Rust bin directory}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Verified Kotlin jars}" && pwd)"
vendor="$(cd -- "${M6_RUST_VENDOR:?Verified vendor source directory}" && pwd)"
export PATH="$tools:$PATH"
rustc --version | grep -E '^rustc 1\.101\.0 '
cargo --version | grep -E '^cargo 1\.101\.0 '
node --version
while IFS=$'\t' read -r ref file hash; do
 case "$ref" in f5d10138*) root="$desk";; 2352bd01*) root="$android";; f90315f0*) root="$reg";; *) exit 2;; esac
 test "$(git hash-object "$root/$file")" = "$hash" || { echo "Source mismatch: $file" >&2; exit 2; }
done <"$here/source-lock.tsv"
printf '16 frozen source/dependency blobs match\n'
test "$(git hash-object "$old/Cargo.toml")" = dbe6054ba95a9d935b03622a2793b936cf24eff7
test "$(git hash-object "$old/Cargo.lock")" = 775f4230cd9f22409ffb445af81b118dcc94a550
test "$(git hash-object "$old/rust-locked-deps.tsv")" = e3b234bea7b764328291d059eb6cec84a665ae1e
test "$(git hash-object "$old/kotlin-lock.tsv")" = 9fb8c25eacf953da9c9bff137b1ec18f10aa8d51
python - "$desk" "$android" "$old" "$vendor" "$deps" <<'PY'
import json,sys,tomllib,hashlib,xml.etree.ElementTree as E
from pathlib import Path
d,a,h,v,j=map(Path,sys.argv[1:])
locked={(x["name"],x["version"]):x.get("checksum") for x in tomllib.load((d/"p1/core/Cargo.lock").open("rb"))["package"]}
wanted=dict(((n,z),sha) for n,z,sha in (line.split("\t") for line in (h/"rust-locked-deps.tsv").read_text().splitlines()))
assert all(locked[k]==sha for k,sha in wanted.items()) and len(wanted)==47
for (name,version),sha in wanted.items():
 assert json.loads((v/f"{name}-{version}"/".cargo-checksum.json").read_text())["package"]==sha
registry=[x for x in tomllib.load((h/"Cargo.lock").open("rb"))["package"] if x.get("source")]
assert len(registry)==39 and all(x["checksum"]==wanted[(x["name"],x["version"])] for x in registry)
meta={}
for artifact in E.parse(a/"mobile/android/gradle/verification-metadata.xml").iter():
 if artifact.tag.rsplit("}",1)[-1]=="artifact":
  meta.setdefault(artifact.attrib.get("name",""),set()).update(x.attrib.get("value","") for x in artifact if x.tag.rsplit("}",1)[-1]=="sha256")
jarrows=[l.split("\t") for l in (h/"kotlin-lock.tsv").read_text().splitlines()]
assert len(jarrows)==10
for n,s in jarrows:assert s in meta[n] and hashlib.sha256((j/n).read_bytes()).hexdigest()==s,n
print("4 parent manifest blobs, 47 official crate closure/39 locked, all 10 Kotlin/JUnit jars pinned in latest PR20 verification metadata")
PY
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo-home" CARGO_TARGET_DIR="$tmp/target"
mkdir -p "$tmp/crate/src" "$tmp/crate/.cargo" "$tmp/view"
python "$here/extract.py" "$desk" "$tmp/crate/src"
cp "$old/"{Cargo.toml,Cargo.lock} "$tmp/crate/"
cp "$here/native.rs" "$tmp/crate/src/main.rs"
python - "$vendor" "$tmp/crate/.cargo/config.toml" <<'PY'
import sys,json
from pathlib import Path
Path(sys.argv[2]).write_text('[source.crates-io]\nreplace-with = "locked-vendor"\n[source.locked-vendor]\ndirectory = '+json.dumps(sys.argv[1])+'\n')
PY
(cd "$tmp/crate" && cargo run --offline --locked -- "$here") >"$tmp/native.out"
grep -Fx 'native episode fields=56, ordinary views=20, history negatives=15, sort observation=1, failed=0' "$tmp/native.out"
grep -Fx 'equal-instant-raw-utc-order:3,2' "$tmp/native.out"
test "$(sha256sum "$tmp/native.out" | cut -d' ' -f1)" = d225a872a42d0e5fcde7bc1ea98d2cfb3a6b6c07b6fec14458d153d1c7c70323
cp "$desk/p1/web/src/episode.ts" "$tmp/view/"
node --experimental-strip-types "$here/oracle.mjs" "$tmp/view/episode.ts" "$here" "$tmp/ts-projection.out" >"$tmp/ts.out"
cat "$tmp/ts.out"
compiler="$(printf '%s:' "$deps"/{kotlin-compiler-embeddable-2.0.21,kotlin-daemon-embeddable-2.0.21,kotlin-reflect-1.6.10,kotlin-script-runtime-2.0.21,kotlin-stdlib-2.0.21,kotlinx-coroutines-core-jvm-1.6.4,trove4j-1.0.20200330,annotations-13.0}.jar)"
compiler="${compiler%:}"
rcp="$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar"
compile(){
 java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$rcp" -d "$tmp/$1.jar" \
 "$reg/docs/quality/m6-c2-contract/Types.kt" "$android/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/"{CareTasks,CareJournal,CareReminders,FollowWorkspace}.kt "$android/mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt" \
 "$here/Types.kt" "$here/NativeMoment.kt" "$here/Test.kt" "$here/$2"
}
compile red Red.kt
set +e
java -cp "$tmp/red.jar:$rcp" d1a.TestKt "$here" "$tmp/red-projection.out" >"$tmp/red.out" 2>"$tmp/red.err";red=$?
set -e
test "$red" = 1
grep -Fx 'Kotlin D1a assertions=132 failed=60 (fields=56, timeline=20, existing Moment=14)' "$tmp/red.out"
test "$(sha256sum "$tmp/red.err" | cut -d' ' -f1)" = f225020bfa13a5c0ad70c94830e8eeda94bd0ca18613be9168f06b4e0af79dce
compile green Candidate.kt
java -cp "$tmp/green.jar:$rcp" d1a.TestKt "$here" "$tmp/kotlin-projection.out" >"$tmp/green.out"
grep -Fx 'Kotlin D1a assertions=132 failed=0 (fields=56, timeline=20, existing Moment=14)' "$tmp/green.out"
cmp "$tmp/ts-projection.out" "$tmp/kotlin-projection.out"
test "$(sha256sum "$tmp/ts-projection.out" | cut -d' ' -f1)" = 792fada92347dc9834b851661ed822c11a651c436e16f724ea1e7d61fedf4a69
for f in native.out ts.out red.err red.out green.out ts-projection.out;do cmp "$tmp/$f" "$here/evidence/$f";done
sha256sum "$tmp/"{native.out,ts.out,red.err,red.out,green.out,ts-projection.out,kotlin-projection.out}
echo 'Pure D1a source validation and ordinary projection; no actual archive/store/access/receipt/transport.'
