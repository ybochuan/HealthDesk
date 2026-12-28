#!/usr/bin/env bash
# Pure C3/C4 projection from frozen inputs. No app, DB, network, SDK, device, or writes to source roots.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
desk="$(cd -- "${1:?Frozen desktop source root required}" && pwd)"
android="$(cd -- "${2:?Frozen Android dependency lock root required}" && pwd)"
reg="$(cd -- "${3:-$here/../../..}" && pwd)"
old="$(cd -- "${4:-$reg/docs/quality/m6-f0-contract}" && pwd)"
tools="$(cd -- "${M6_RUST_BIN:?Verified Rust bin directory}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Verified Kotlin jar directory}" && pwd)"
vendor="$(cd -- "${M6_RUST_VENDOR:?Verified vendor directory}" && pwd)"
papa="$(realpath "${M6_PAPA_TGZ:?Locked papaparse5.7.2 source archive}")"
export PATH="$tools:$PATH"
rustc --version | grep -E '^rustc 1\.101\.0 '
cargo --version | grep -E '^cargo 1\.101\.0 '
node --version
while IFS=$'\t' read -r ref file hash; do
 case "$ref" in 3a028883*) root="$desk";; b34ecaff*) root="$android";; f90315f0*) root="$reg";; *) exit 2;; esac
 test "$(git hash-object "$root/$file")" = "$hash" || { echo "Source mismatch: $file" >&2; exit 2; }
done <"$here/source-lock.tsv"
printf '13 frozen source/dependency blobs match\n'
test "$(git hash-object "$old/Cargo.toml")" = dbe6054ba95a9d935b03622a2793b936cf24eff7
test "$(git hash-object "$old/Cargo.lock")" = 775f4230cd9f22409ffb445af81b118dcc94a550
test "$(git hash-object "$old/rust-locked-deps.tsv")" = e3b234bea7b764328291d059eb6cec84a665ae1e
test "$(git hash-object "$old/kotlin-lock.tsv")" = 9fb8c25eacf953da9c9bff137b1ec18f10aa8d51
python - "$desk" "$android" "$old" "$vendor" "$deps" "$papa" <<'PY'
import json,sys,tomllib,hashlib,base64,xml.etree.ElementTree as E
from pathlib import Path
d,a,h,v,j,p=map(Path,sys.argv[1:])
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
for n,s in jarrows:assert s in meta[n] and hashlib.sha256((j/n).read_bytes()).hexdigest()==s,n
npm=json.loads((d/"p1/web/package-lock.json").read_text())["packages"]["node_modules/papaparse"]
assert npm["version"]=="5.7.2" and "sha512-"+base64.b64encode(hashlib.sha512(p.read_bytes()).digest()).decode()==npm["integrity"]
print("4 parent manifest blobs, 47 locked crate closure/39 selected, 10 Kotlin/JUnit jars, papaparse5.7.2 locked")
PY
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo-home" CARGO_TARGET_DIR="$tmp/target"
mkdir -p "$tmp/crate/src" "$tmp/crate/.cargo" "$tmp/view/node_modules/papaparse"
python "$here/extract.py" "$desk" "$tmp/crate/src"
cp "$old/"{Cargo.toml,Cargo.lock} "$tmp/crate/"
cp "$here/native.rs" "$tmp/crate/src/main.rs"
python - "$vendor" "$tmp/crate/.cargo/config.toml" <<'PY'
import sys,json
from pathlib import Path
Path(sys.argv[2]).write_text('[source.crates-io]\nreplace-with = "locked-vendor"\n[source.locked-vendor]\ndirectory = '+json.dumps(sys.argv[1])+'\n')
PY
(cd "$tmp/crate" && cargo run --offline --locked -- "$here") >"$tmp/native.out"
grep -Fx 'native meals fields=83, calendar/head=16, history negatives=15, customized=1, failed=0' "$tmp/native.out"
grep -F 'native water:' "$tmp/native.out"
test "$(sha256sum "$tmp/native.out" | cut -d' ' -f1)" = 0e7a5a5e4c29bb499fab7a8133c4f3d1ccedf3e487f775e41c4b95decd60a945
cp "$desk/p1/web/src/"{meals,lifestyle}.ts "$tmp/view/"
python - "$papa" "$tmp/view/node_modules/papaparse" <<'PY'
import sys,tarfile
from pathlib import Path
dest=Path(sys.argv[2])
with tarfile.open(sys.argv[1],"r:gz") as t:
 for m in t.getmembers():
  p=Path(m.name)
  if not p.parts or p.parts[0]!="package" or ".." in p.parts or p.is_absolute() or m.issym() or m.islnk() or m.isdev():raise ValueError(m.name)
 t.extractall(dest,filter="data")
for p in (dest/"package").iterdir():p.rename(dest/p.name)
(dest/"package").rmdir()
PY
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
java -cp "$tmp/red.jar:$rcp" c3.TestKt "$here" "$tmp/red-projection.out" >"$tmp/red.out" 2>"$tmp/red.err";red=$?
set -e
test "$red" = 1
grep -Fx 'Kotlin C3 assertions=150 failed=72 (fields=83, timeline=16, waterStages=5)' "$tmp/red.out"
test "$(sha256sum "$tmp/red.err" | cut -d' ' -f1)" = b53a6ef2d01c0743dc11b850787b1554e3b2d9e09f66e629e14972ec5cab18dc
compile green Candidate.kt
java -cp "$tmp/green.jar:$rcp" c3.TestKt "$here" "$tmp/kotlin-projection.out" >"$tmp/green.out"
grep -Fx 'Kotlin C3 assertions=150 failed=0 (fields=83, timeline=16, waterStages=5)' "$tmp/green.out"
cmp "$tmp/ts-projection.out" "$tmp/kotlin-projection.out"
test "$(sha256sum "$tmp/ts-projection.out" | cut -d' ' -f1)" = d4b1e007f7e1591b8131ed564fb2adc92b1d73625a921800a03e2fe098bf2005
for f in native.out ts.out red.err red.out green.out ts-projection.out;do cmp "$tmp/$f" "$here/evidence/$f";done
sha256sum "$tmp/"{native.out,ts.out,red.err,red.out,green.out,ts-projection.out,kotlin-projection.out}
echo 'Pure C3/C4 field and read projection only; no new water fact/ledger, native authority, production sync, or actual devices.'
