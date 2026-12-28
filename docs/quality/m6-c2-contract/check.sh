#!/usr/bin/env bash
# Run from a checkout of this independent C2 docs-only candidate; no Windows, Android SDK, DB, network.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
desk="$(cd -- "${1:?Frozen desktop source checkout required}" && pwd)"
android="$(cd -- "${2:?Frozen Android dependency lock checkout required}" && pwd)"
old="$(cd -- "${3:-$here/../m6-f0-contract}" && pwd)"
tools="$(cd -- "${M6_RUST_BIN:?Verified Rust bin directory}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Verified Kotlin/JUnit jar directory}" && pwd)"
vendor="$(cd -- "${M6_RUST_VENDOR:?Verified vendored source directory}" && pwd)"
export PATH="$tools:$PATH"
rustc --version | grep -E '^rustc 1\.101\.0 '
cargo --version | grep -E '^cargo 1\.101\.0 '
node --version
while IFS=$'\t' read -r ref file hash; do
 case "$ref" in 3a028883*) root="$desk";; b34ecaff*) root="$android";; *) exit 2;; esac
 actual="$(git hash-object "$root/$file")"
 test "$actual" = "$hash" || { echo "Source mismatch: $file" >&2; exit 2; }
done <"$here/source-lock.tsv"
printf '11 exact frozen source/dependency blobs match\n'
# Reuse prior F0 dependency locks, not an independent upgraded package set.
test "$(git hash-object "$old/Cargo.toml")" = dbe6054ba95a9d935b03622a2793b936cf24eff7
test "$(git hash-object "$old/Cargo.lock")" = 775f4230cd9f22409ffb445af81b118dcc94a550
test "$(git hash-object "$old/rust-locked-deps.tsv")" = e3b234bea7b764328291d059eb6cec84a665ae1e
test "$(git hash-object "$old/kotlin-lock.tsv")" = 9fb8c25eacf953da9c9bff137b1ec18f10aa8d51
printf '4 exact parent F0 dependency manifest blobs match\n'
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
jarrows=[line.split("\t") for line in (h/"kotlin-lock.tsv").read_text().splitlines()]
assert len(jarrows)==10
for n,s in jarrows:
 assert s in meta[n] and hashlib.sha256((j/n).read_bytes()).hexdigest()==s,n
print("Exact prior 47 locked crate closure/39 selected Cargo.lock +10 Kotlin/JUnit archives locked; 8 used here")
PY
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo-home"
export CARGO_TARGET_DIR="$tmp/target"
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
grep -Fx 'native Rust: fields=77, calendar=15, history negatives=13, failed=0' "$tmp/native.out"
test "$(sha256sum "$tmp/native.out" | cut -d' ' -f1)" = e78f27ec045d49f2295bbc43191b971e093a3be4d6063220776447e2df3f3759
cp "$desk/p1/web/src/oral.ts" "$tmp/view/oral.ts"
node --experimental-strip-types "$here/oracle.mjs" "$tmp/view/oral.ts" "$here" "$tmp/ts-projection.out"
compiler="$(printf '%s:' "$deps"/{kotlin-compiler-embeddable-2.0.21,kotlin-daemon-embeddable-2.0.21,kotlin-reflect-1.6.10,kotlin-script-runtime-2.0.21,kotlin-stdlib-2.0.21,kotlinx-coroutines-core-jvm-1.6.4,trove4j-1.0.20200330,annotations-13.0}.jar)"
compiler="${compiler%:}"
rcp="$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar"
compile(){
 java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$rcp" -d "$tmp/$1.jar" "$here/Types.kt" "$here/Test.kt" "$here/$2"
}
compile red Red.kt
set +e
java -cp "$tmp/red.jar:$rcp" c2.TestKt "$here" "$tmp/red-projection.out" >"$tmp/red.out" 2>"$tmp/red.err";red=$?
set -e
test "$red" = 1
grep -Fx 'Kotlin C2 assertions=143 failed=71 (fields=77, timeline=15)' "$tmp/red.out"
test "$(sha256sum "$tmp/red.err" | cut -d' ' -f1)" = 1c4a97ee4944985512604133bc738800a5a40dcccade0e08443fba68a2fbe3bb
compile green Candidate.kt
java -cp "$tmp/green.jar:$rcp" c2.TestKt "$here" "$tmp/kotlin-projection.out" >"$tmp/green.out"
grep -Fx 'Kotlin C2 assertions=143 failed=0 (fields=77, timeline=15)' "$tmp/green.out"
cmp "$tmp/ts-projection.out" "$tmp/kotlin-projection.out"
test "$(sha256sum "$tmp/ts-projection.out" | cut -d' ' -f1)" = adcb27e4973f449413254fc613a60859f0b53c442da12a9825e649768f62f2a6
for f in native.out red.err red.out green.out ts-projection.out; do
 cmp "$tmp/$f" "$here/evidence/$f"
done
sha256sum "$tmp/"{native.out,red.err,red.out,green.out,ts-projection.out,kotlin-projection.out}
echo 'C2 field/history/calendar and draft gate pure candidate only. No original app, runtime authority, network, database or sync.'
