#!/usr/bin/env bash
# Pure D0 frozen source + fixture metadata/bytes, no media, DB, SDK, network or device.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
desk="$(cd -- "${1:?Frozen desktop f5d10138 source checkout}" && pwd)"
android="$(cd -- "${2:?Frozen PR20 2352bd metadata checkout}" && pwd)"
reg="$(cd -- "${3:-$here/../../..}" && pwd)"
old="$(cd -- "${4:-$reg/docs/quality/m6-f0-contract}" && pwd)"
tools="$(cd -- "${M6_RUST_BIN:?Verified Rust bin directory}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Verified Kotlin jars}" && pwd)"
vendor="$(cd -- "${M6_D0_VENDOR:?Combined existing locked F0+D2 vendor root from prepare-vendor.py}" && pwd)"
export PATH="$tools:$PATH"
rustc --version | grep -E '^rustc 1\.101\.0 '
cargo --version | grep -E '^cargo 1\.101\.0 '
node --version
while IFS=$'\t' read -r ref file hash; do
 case "$ref" in f5d10138*) root="$desk";; 2352bd01*) root="$android";; f90315f0*) root="$reg";; *) exit 2;; esac
 test "$(git hash-object "$root/$file")" = "$hash" || { echo "Source mismatch: $file" >&2; exit 2; }
done <"$here/source-lock.tsv"
printf '12 exact frozen source/dependency blobs match\n'
test "$(git hash-object "$old/kotlin-lock.tsv")" = 9fb8c25eacf953da9c9bff137b1ec18f10aa8d51
test "$(sha256sum "$here/Cargo.toml" | cut -d' ' -f1)" = 650a99311452b0ae22089ce2455d93268d7a96ff5eb5a163262eb19a372b65db
test "$(sha256sum "$here/Cargo.lock" | cut -d' ' -f1)" = 3d44e07fa7a4317c31c9ccab4eb84d1ebc35942d21bfcfc2b6984536c0076a01
python - "$desk" "$android" "$old" "$here" "$vendor" "$deps" <<'PY'
import json,sys,tomllib,hashlib,xml.etree.ElementTree as E
from pathlib import Path
d,a,o,h,v,j=map(Path,sys.argv[1:])
locked={(x["name"],x["version"]):x.get("checksum") for x in tomllib.load((d/"p1/core/Cargo.lock").open("rb"))["package"]}
wanted=dict(((n,z),sha) for n,z,sha in (line.split("\t") for line in (h/"vendor-lock.tsv").read_text().splitlines()))
assert len(wanted)==56 and all(locked[k]==sha for k,sha in wanted.items())
for (n,z),sha in wanted.items():assert json.loads((v/f"{n}-{z}"/".cargo-checksum.json").read_text())["package"]==sha
registry=[x for x in tomllib.load((h/"Cargo.lock").open("rb"))["package"] if x.get("source")]
assert len(registry)==47 and all(x["checksum"]==wanted[(x["name"],x["version"])] for x in registry)
assert any(x["name"]=="sha2" and x["version"]=="0.10.9" for x in registry)
meta={}
for artifact in E.parse(a/"mobile/android/gradle/verification-metadata.xml").iter():
 if artifact.tag.rsplit("}",1)[-1]=="artifact":
  meta.setdefault(artifact.attrib.get("name",""),set()).update(x.attrib.get("value","") for x in artifact if x.tag.rsplit("}",1)[-1]=="sha256")
jarrows=[l.split("\t") for l in (o/"kotlin-lock.tsv").read_text().splitlines()]
assert len(jarrows)==10
for n,s in jarrows:assert s in meta[n] and hashlib.sha256((j/n).read_bytes()).hexdigest()==s,n
print("56 official vendor closure/47 locked registry identities (SHA2 0.10.9), 10 Kotlin/JUnit archives locked in current PR20 metadata")
PY
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo-home" CARGO_TARGET_DIR="$tmp/target"
mkdir -p "$tmp/crate/src" "$tmp/crate/.cargo" "$tmp/view"
python "$here/extract.py" "$desk" "$tmp/crate/src"
cp "$here/"{Cargo.toml,Cargo.lock} "$tmp/crate/"
cp "$here/native.rs" "$tmp/crate/src/main.rs"
python - "$vendor" "$tmp/crate/.cargo/config.toml" <<'PY'
import sys,json
from pathlib import Path
Path(sys.argv[2]).write_text('[source.crates-io]\nreplace-with = "locked-vendor"\n[source.locked-vendor]\ndirectory = '+json.dumps(sys.argv[1])+'\n')
PY
(cd "$tmp/crate" && cargo run --offline --locked -- "$here") >"$tmp/native.out"
grep -Fx 'native report row checks=122, metadata timeline=15, metadata cases=29, in-memory digest=7, failed=0' "$tmp/native.out"
test "$(sha256sum "$tmp/native.out" | cut -d' ' -f1)" = 32d39e200f53d7d517fbd02eb68dc86fbff48a5cde2aab12afac4bbd07886b7c
cp "$desk/p1/web/src/"{reports,labHeaders}.ts "$tmp/view/"
node --experimental-strip-types "$here/oracle.mjs" "$tmp/view" "$here" "$tmp/ts-projection.out" >"$tmp/ts.out"
cat "$tmp/ts.out"
compiler="$(printf '%s:' "$deps"/{kotlin-compiler-embeddable-2.0.21,kotlin-daemon-embeddable-2.0.21,kotlin-reflect-1.6.10,kotlin-script-runtime-2.0.21,kotlin-stdlib-2.0.21,kotlinx-coroutines-core-jvm-1.6.4,trove4j-1.0.20200330,annotations-13.0}.jar)"
compiler="${compiler%:}"
rcp="$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar"
compile(){
 java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$rcp" -d "$tmp/$1.jar" "$reg/docs/quality/m6-c2-contract/Types.kt" "$here/Types.kt" "$here/Test.kt" "$here/$2"
}
compile red Red.kt
set +e
java -cp "$tmp/red.jar:$rcp" d0.TestKt "$here" "$tmp/red-projection.out" >"$tmp/red.out" 2>"$tmp/red.err";red=$?
set -e
test "$red" = 1
grep -Fx 'Kotlin D0 assertions=198 failed=85 (rows=122, timeline=15, metadata=29)' "$tmp/red.out"
test "$(sha256sum "$tmp/red.err" | cut -d' ' -f1)" = 936b1e534d77ad63b93932ebc1382543125911d4fd6b558234b4a5739485d4bf
compile green Candidate.kt
java -cp "$tmp/green.jar:$rcp" d0.TestKt "$here" "$tmp/kotlin-projection.out" >"$tmp/green.out"
grep -Fx 'Kotlin D0 assertions=198 failed=0 (rows=122, timeline=15, metadata=29)' "$tmp/green.out"
cmp "$tmp/ts-projection.out" "$tmp/kotlin-projection.out"
test "$(sha256sum "$tmp/ts-projection.out" | cut -d' ' -f1)" = f4bfd7629bc393595c3fab8b5d39975dc605ae1864ff775d672a1d941805c3c9
for f in native.out ts.out red.err red.out green.out ts-projection.out;do cmp "$tmp/$f" "$here/evidence/$f";done
sha256sum "$tmp/"{native.out,ts.out,red.err,red.out,green.out,ts-projection.out,kotlin-projection.out}
echo 'Pure D0 report metadata and original-binding fixture only. No media/clinical inference/native authority/transport.'
