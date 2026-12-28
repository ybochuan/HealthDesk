#!/usr/bin/env bash
# Standalone synthetic F0 only. No downloads, no build system, no device/production calls.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${KOTLIN_DEPS:?point to verified Kotlin 2.0.21 jars}"
: "${RUST_TOOLS:?point to Rust 1.101.0 archive/manifest/prefix directory}"
: "${FROZEN_ROOT:?point to source exports under <commit>/<path>}"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
tools="$(cd "$RUST_TOOLS" && pwd)"
rustc="$tools/prefix/bin/rustc"
frozen="$(cd "$FROZEN_ROOT" && pwd)"
r0="$frozen/3a028883af3fdcb542fd90e47a155d7b21e8b132"
out="$(mktemp -d)"
trap 'rm -rf -- "$out"' EXIT
count=0
while IFS=$'\t' read -r ref sha path; do
    test "$ref" = commit && continue
    test "$(git hash-object --no-filters "$frozen/$ref/$path")" = "$sha"
    count=$((count+1))
done < "$here/source-map.tsv"
test "$count" -eq 24
printf 'locked repository blobs: %s\n' "$count"
(cd "$deps" && sha256sum -c "$here/kotlin-deps.sha256")
cmp "$here/kotlin-deps.sha256" "$frozen/10150133290f2c69fe38ac3abed83a0539ee2b26/contracts/health-exchange-p1/kotlin-deps.sha256"
(cd "$tools" && sha256sum -c "$here/rust-toolchain.sha256")
test "$("$rustc" --version)" = 'rustc 1.101.0 (4fe83d837 2026-12-22)'
test "$(sha256sum "$rustc" | cut -d ' ' -f1)" = 'f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b'
# Verify actual extracted stdlib/driver files used from the installed prefix, rather than only archives.
python3 - "$tools" <<'PY'
import hashlib
from pathlib import Path
import sys
tools=Path(sys.argv[1])
for src_rel,prefix_rel in (
    ('rust-std-1.101.0-x86_64-unknown-linux-gnu/rust-std-x86_64-unknown-linux-gnu/lib','lib'),
    ('rustc-1.101.0-x86_64-unknown-linux-gnu/rustc/lib','lib'),
):
    src=tools/src_rel
    for p in src.rglob('*'):
        if p.is_file():
            q=tools/'prefix'/prefix_rel/p.relative_to(src)
            assert hashlib.file_digest(p.open('rb'),'sha256').hexdigest()==hashlib.file_digest(q.open('rb'),'sha256').hexdigest(),p.name
print('installed compiler libs and stdlib match extracted components')
PY
cp="$(awk -v p="$deps" '{print p "/" $2}' "$here/kotlin-deps.sha256" | paste -sd: -)"
compile_k() {
    java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -Werror -jvm-target 17 -no-stdlib -no-reflect \
      -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$1" "$2" "$3" "$4"
}
compile_r() {
    local outbase="$1"; local lint="$2"; shift 2
    cat "$@" > "$out/$outbase.rs"
    "$rustc" --edition=2021 "$lint" "$out/$outbase.rs" -o "$out/$outbase"
}
run_pair() {
    local label="$1" harness="$2" vectors="$3" expected_k="$4" expected_r="$5" result="$6"
    local kc=0 rc=0
    java -cp "$out/$label.jar:$deps/kotlin-stdlib-2.0.21.jar" "od1fixture.$harness" "$vectors" > "$out/$label-k.out" 2> "$out/$label-k.err" || kc=$?
    "$out/$label" "$vectors" > "$out/$label-r.out" 2> "$out/$label-r.err" || rc=$?
    test "$kc" -eq "$expected_k" && test "$rc" -eq "$expected_r"
    test "$(tail -n1 "$out/$label-k.out")" = "$result"
    cmp "$out/$label-k.out" "$out/$label-r.out"
    if test "$kc" -eq 0; then test ! -s "$out/$label-k.err" && test ! -s "$out/$label-r.err"; fi
    printf '%s exit %s/%s %s\n' "$label" "$kc" "$rc" "$result"
    sha256sum "$out/$label-k.out" "$out/$label-r.out"
}
compile_k "$out/red1.jar" "$here/red1/Types.kt" "$here/red1/Red.kt" "$here/red1/Harness.kt"
compile_r red1 -Awarnings "$here/red1/rust-types.rs" "$here/red1/rust-red.rs" "$here/red1/rust-harness.rs"
run_pair red1 HarnessKt "$here/red1/vectors.tsv" 1 101 'RESULT 11/60'
compile_k "$out/green1.jar" "$here/red1/Types.kt" "$here/red2/LedgerV1.kt" "$here/red1/Harness.kt"
compile_r green1 -Dwarnings "$here/red1/rust-types.rs" "$here/red2/rust-ledger-v1.rs" "$here/red1/rust-harness.rs"
run_pair green1 HarnessKt "$here/red1/vectors.tsv" 0 0 'RESULT 60/60'
compile_k "$out/red2.jar" "$here/Types2.kt" "$here/red2/LedgerV1.kt" "$here/Harness2.kt"
compile_r red2 -Awarnings "$here/rust-types2.rs" "$here/red2/rust-ledger-v1.rs" "$here/rust-harness2.rs"
run_pair red2 Harness2Kt "$here/red2/vectors75.tsv" 1 101 'RESULT 70/75'
run_pair red2 Harness2Kt "$here/vectors-final.tsv" 1 101 'RESULT 70/79'
compile_k "$out/green.jar" "$here/Types2.kt" "$here/LedgerFinal.kt" "$here/Harness2.kt"
compile_r green -Dwarnings "$here/rust-types2.rs" "$here/rust-ledger-final.rs" "$here/rust-harness2.rs"
run_pair green Harness2Kt "$here/vectors-final.tsv" 0 0 'RESULT 79/79'
# Run the exact old oracle from its own frozen path, not a replacement.
python3 -B "$r0/p0/verify_mobile_contract.py"
python3 -B "$here/r0_refusal.py" "$r0"
