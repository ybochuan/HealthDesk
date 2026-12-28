#!/usr/bin/env bash
# Pure isolated fixture only. No downloads, native app, source access beyond explicit frozen exports, or CI.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${KOTLIN_DEPS:?verified JAR directory}"
: "${RUST_TOOLS:?verified official Rust archive/prefix directory}"
: "${SHA2_CRATES:?locally obtained checksum-verified crate archives}"
: "${FROZEN_ROOT:?D2 frozen exports root, <commit>/<path>}"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
tools="$(cd "$RUST_TOOLS" && pwd)"
crates="$(cd "$SHA2_CRATES" && pwd)"
frozen="$(cd "$FROZEN_ROOT" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf -- "$out"' EXIT
count=0
while IFS=$'\t' read -r ref sha path; do
    test "$ref" = commit && continue
    test "$(git hash-object --no-filters "$frozen/$ref/$path")" = "$sha"
    count=$((count+1))
done < "$here/source-map.tsv"
test "$count" -eq 27
printf 'D2 exact source blobs %s\n' "$count"
(cd "$deps" && sha256sum -c "$here/../kotlin-deps.sha256")
(cd "$tools" && sha256sum -c "$here/../rust-toolchain.sha256")
test "$(sha256sum "$tools/prefix/bin/rustc"|cut -d ' ' -f1)" = f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b
export PATH="$tools/prefix/bin:$PATH" CARGO_HOME="$out/cargo-home" CARGO_TARGET_DIR="$out/target"
mkdir -p "$CARGO_HOME" "$out/vendor" "$out/rust/src"
# Compare lock against actual project lock and use only pre-supplied official archive bytes.
python3 - "$here" "$crates" "$frozen" "$out" <<'PY'
import hashlib,json,sys,tarfile,tomllib
from pathlib import Path
here,crates,frozen,out=map(Path,sys.argv[1:])
root={(x['name'],x['version'],x.get('checksum')) for x in tomllib.loads((frozen/'3a028883af3fdcb542fd90e47a155d7b21e8b132/p1/core/Cargo.lock').read_text())['package']}
locked={(x['name'],x['version'],x['checksum']) for x in tomllib.loads((here/'Cargo.lock').read_text())['package'] if 'checksum' in x}
assert len(locked)==10 and locked<=root
rows=[line.split('\t') for line in (here/'sha2-deps.tsv').read_text().splitlines()[1:]]
assert len(rows)==11 and locked<=set(map(tuple,rows))<=root
for name,v,sha in rows:
    stem=f'{name}-{v}'
    arc=crates/f'{stem}.crate'
    assert hashlib.file_digest(arc.open('rb'),'sha256').hexdigest()==sha
    with tarfile.open(arc,'r:gz') as tf:tf.extractall(out/'vendor',filter='data')
    folder=out/'vendor'/stem
    hashes={str(p.relative_to(folder)):hashlib.file_digest(p.open('rb'),'sha256').hexdigest() for p in folder.rglob('*') if p.is_file() and p.name!='.cargo-checksum.json'}
    (folder/'.cargo-checksum.json').write_text(json.dumps({'files':hashes,'package':sha}))
print('Rust 10 real locked registry packages + 1 optional archive, all project checksum matched')
PY
printf '[source.crates-io]\nreplace-with = "local"\n[source.local]\ndirectory = "%s/vendor"\n' "$out" > "$CARGO_HOME/config.toml"
cp "$here/Cargo.toml" "$here/Cargo.lock" "$out/rust/"
cp "$here/rust-main.rs" "$out/rust/src/main.rs"
cp "$here/make_golden.py" "$here/make_golden_final.py" "$out/"
python3 "$out/make_golden.py"
python3 "$out/make_golden_final.py"
cmp "$out/canonical-vectors.tsv" "$here/canonical-vectors.tsv"
cmp "$out/canonical-vectors-final.tsv" "$here/canonical-vectors-final.tsv"
cp="$(awk -v p="$deps" '{print p "/" $2}' "$here/../kotlin-deps.sha256"|paste -sd: -)"
run_pair() {
    local label="$1" kmodel="$2" rmodel="$3" vectors="$4" expectedk="$5" expectedr="$6" result="$7" expectedsha="$8"
    cp "$rmodel" "$out/rust/src/model.rs"
    RUSTFLAGS=-Dwarnings cargo build --manifest-path "$out/rust/Cargo.toml" --offline --locked
    java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -Werror -jvm-target 17 -no-stdlib -no-reflect -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$out/$label.jar" "$kmodel" "$here/Harness.kt"
    local k=0 r=0
    java -cp "$out/$label.jar:$deps/kotlin-stdlib-2.0.21.jar" od1canonical.HarnessKt "$vectors" > "$out/$label-k.out" 2> "$out/$label-k.err" || k=$?
    "$CARGO_TARGET_DIR/debug/od1-canonical-fixture" "$vectors" > "$out/$label-r.out" 2> "$out/$label-r.err" || r=$?
    test "$k" -eq "$expectedk" && test "$r" -eq "$expectedr"
    test "$(tail -1 "$out/$label-k.out")" = "$result"
    cmp "$out/$label-k.out" "$out/$label-r.out"
    test "$(sha256sum "$out/$label-k.out"|cut -d ' ' -f1)" = "$expectedsha"
    if test "$k" -eq 0; then test ! -s "$out/$label-k.err" && test ! -s "$out/$label-r.err"; fi
    printf '%s exit %s/%s %s %s\n' "$label" "$k" "$r" "$result" "$expectedsha"
}
run_pair red1 "$here/Red.kt" "$here/rust-red.rs" "$here/canonical-vectors.tsv" 1 101 'RESULT 1/76' 8090e8c8db6aa5d7a1cbf2c51e9721d8b58562c2f43f1b014e7b162c7542b77d
run_pair green1 "$here/CanonicalV1.kt" "$here/rust-model-v1.rs" "$here/canonical-vectors.tsv" 0 0 'RESULT 76/76' abb7c6e1756442f68f3f4cd5b8e4f7f1d3c8ff4b5c3cc9e7a3c6572ea27086ba
run_pair red2 "$here/ReviewRed.kt" "$here/rust-review-red.rs" "$here/canonical-vectors-final.tsv" 1 101 'RESULT 77/87' 0fcac491565f1d43f722d6af3690fcfffbbc2dc27c6eea7d29b84787328ae71d
run_pair green2 "$here/CanonicalFinal.kt" "$here/rust-model-final.rs" "$here/canonical-vectors-final.tsv" 0 0 'RESULT 87/87' cf966758287561d52fb62c7db6fff58933b67b00a3c17bd95656dd34b51f1497
cmp "$out/rust/Cargo.lock" "$here/Cargo.lock"
