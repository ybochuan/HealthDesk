#!/usr/bin/env bash
# Standalone single HC/P1 weight synthetic F0 test. No downloads, native app, production storage, or CI.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${KOTLIN_DEPS:?verified parent Kotlin JAR closure}"
: "${RUST_TOOLS:?verified Rust official packages/prefix}"
: "${SHA2_CRATES:?verified parent official crate archives}"
: "${FROZEN_ROOT:?D3 frozen exported repository blobs <commit>/<path>}"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
tools="$(cd "$RUST_TOOLS" && pwd)"
crates="$(cd "$SHA2_CRATES" && pwd)"
frozen="$(cd "$FROZEN_ROOT" && pwd)"
parent="$frozen/3cbcf9d85531f02920906bbeb8ad747687bfeaa4/docs/quality/od1-h9a-f0-20261229/canonical-f0"
out="$(mktemp -d)"
trap 'rm -rf -- "$out"' EXIT
count=0
while IFS=$'\t' read -r ref sha path; do
    test "$ref" = commit && continue
    test "$(git hash-object --no-filters "$frozen/$ref/$path")" = "$sha"
    count=$((count+1))
done < "$here/source-map.tsv"
test "$count" -eq 27
printf 'D3 exact source blobs %s\n' "$count"
(cd "$deps" && sha256sum -c "$here/../../kotlin-deps.sha256")
(cd "$tools" && sha256sum -c "$here/../../rust-toolchain.sha256")
test "$(sha256sum "$tools/prefix/bin/rustc"|cut -d ' ' -f1)" = f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b
export PATH="$tools/prefix/bin:$PATH" CARGO_HOME="$out/cargo-home" CARGO_TARGET_DIR="$out/target"
mkdir -p "$CARGO_HOME" "$out/vendor" "$out/rust/src"
# Exact same frozen D2 Cargo manifest/lock and checksum-matched archives; no new dependencies.
python3 - "$parent" "$crates" "$out" <<'PY'
import hashlib,json,sys,tarfile,tomllib
from pathlib import Path
parent,crates,out=map(Path,sys.argv[1:])
actual={(x['name'],x['version'],x['checksum']) for x in tomllib.loads((parent/'Cargo.lock').read_text())['package'] if 'checksum' in x}
rows=[line.split('\t') for line in (parent/'sha2-deps.tsv').read_text().splitlines()[1:]]
assert len(actual)==10 and len(rows)==11 and actual<=set(map(tuple,rows))
for name,v,sha in rows:
    stem=f'{name}-{v}';arc=crates/f'{stem}.crate'
    assert hashlib.file_digest(arc.open('rb'),'sha256').hexdigest()==sha
    with tarfile.open(arc,'r:gz') as tf:tf.extractall(out/'vendor',filter='data')
    folder=out/'vendor'/stem
    hashes={str(p.relative_to(folder)):hashlib.file_digest(p.open('rb'),'sha256').hexdigest() for p in folder.rglob('*') if p.is_file() and p.name!='.cargo-checksum.json'}
    (folder/'.cargo-checksum.json').write_text(json.dumps({'files':hashes,'package':sha}))
print('Parent D2 ten actual locked registry packages and eleven verified archives; no new deps')
PY
printf '[source.crates-io]\nreplace-with = "local"\n[source.local]\ndirectory = "%s/vendor"\n' "$out" > "$CARGO_HOME/config.toml"
cp "$parent/Cargo.toml" "$parent/Cargo.lock" "$out/rust/"
cp "$parent/rust-model-final.rs" "$out/rust/src/d2.rs"
cp "$here/rust-main.rs" "$out/rust/src/main.rs"
cp "$here/make_golden.py" "$here/make_golden_final.py" "$out/"
python3 "$out/make_golden.py";python3 "$out/make_golden_final.py"
cmp "$out/weight-vectors.tsv" "$here/weight-vectors.tsv"
cmp "$out/weight-vectors-final.tsv" "$here/weight-vectors-final.tsv"
cp="$(awk -v p="$deps" '{print p "/" $2}' "$here/../../kotlin-deps.sha256"|paste -sd: -)"
run_pair() {
    local label="$1" kfixture="$2" rfixture="$3" kmodel="$4" rmodel="$5" vectors="$6" expectedk="$7" expectedr="$8" result="$9" expectedsha="${10}"
    cp "$rfixture" "$out/rust/src/fixtures.rs";cp "$rmodel" "$out/rust/src/model.rs"
    RUSTFLAGS='-Dwarnings -Adead_code' cargo build --manifest-path "$out/rust/Cargo.toml" --offline --locked
    cat "$parent/CanonicalFinal.kt" "$kfixture" "$kmodel" > "$out/$label.kt"
    java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -Werror -jvm-target 17 -no-stdlib -no-reflect -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$out/$label.jar" "$out/$label.kt" "$here/D3Harness.kt"
    local k=0 r=0
    java -cp "$out/$label.jar:$deps/kotlin-stdlib-2.0.21.jar" od1canonical.D3HarnessKt "$vectors" > "$out/$label-k.out" 2> "$out/$label-k.err" || k=$?
    "$CARGO_TARGET_DIR/debug/od1-canonical-fixture" "$vectors" > "$out/$label-r.out" 2> "$out/$label-r.err" || r=$?
    test "$k" -eq "$expectedk" && test "$r" -eq "$expectedr"
    test "$(tail -1 "$out/$label-k.out")" = "$result"
    cmp "$out/$label-k.out" "$out/$label-r.out"
    test "$(sha256sum "$out/$label-k.out"|cut -d ' ' -f1)" = "$expectedsha"
    if test "$k" -eq 0; then test ! -s "$out/$label-k.err" && test ! -s "$out/$label-r.err"; fi
    printf '%s exit %s/%s %s %s\n' "$label" "$k" "$r" "$result" "$expectedsha"
}
run_pair legacy-red "$here/D3Fixtures.kt.inc" "$here/rust-fixtures.rs" "$here/D3Red.kt.inc" "$here/rust-red.rs" "$here/weight-vectors.tsv" 1 101 'RESULT 15/80' acd2334e4bf15ff9a5b9789988ac1a2933c30b1a7f16124c3dd2ed105e312b9d
run_pair green1 "$here/D3Fixtures.kt.inc" "$here/rust-fixtures.rs" "$here/D3Green.kt.inc" "$here/rust-green.rs" "$here/weight-vectors.tsv" 0 0 'RESULT 80/80' f4a2fb9f18331d4684b37d95039fbdd1a68dcc9f8417aaa2b20a881f330c4ef2
run_pair review-red "$here/D3FixturesFinal.kt.inc" "$here/rust-fixtures-final.rs" "$here/D3Green.kt.inc" "$here/rust-green.rs" "$here/weight-vectors-final.tsv" 1 101 'RESULT 86/94' 273f7df31ffccbb28a06fcd71d70fc6118df9eebed3215edd0ad0d48911aa2b4
run_pair green-final "$here/D3FixturesFinal.kt.inc" "$here/rust-fixtures-final.rs" "$here/D3Final.kt.inc" "$here/rust-final.rs" "$here/weight-vectors-final.tsv" 0 0 'RESULT 94/94' 3c316fe05200d16114a7ee83e3018b4f815826775f3d4d59ea24a71cb8c9e85f
cmp "$out/rust/Cargo.lock" "$parent/Cargo.lock"
