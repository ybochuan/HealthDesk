#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
parent="$(cd "$here/.." && pwd)"; p1="$(cd "$parent/../health-exchange-p1" && pwd)"
: "${KOTLIN_DEPS:?set path to verified jars}"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
(cd "$deps" && sha256sum -c "$p1/kotlin-deps.sha256")
cp="$(awk -v p="$deps" '{print p "/" $2}' "$p1/kotlin-deps.sha256" | paste -sd: -)"
out="$(mktemp -d)"
trap 'rm -f "$out/p2b.jar" "$out/golden.tsv" "$out/negative.tsv"; rmdir "$out" 2>/dev/null || true' EXIT
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$out/p2b.jar" "$parent/kotlin/TypedContract.kt" "$here"/kotlin/*.kt
python3 "$here/boundary_vectors.py" "$here/fixtures" "$out"
export P2B_FIXTURES="$out"
set +e
java -cp "$out/p2b.jar:$deps/kotlin-stdlib-2.0.21.jar" p2b.RunnerKt "$out"; kt=$?
cargo test --offline --locked --manifest-path "$here/rust/Cargo.toml" p2b_vectors -- --nocapture; rs=$?
set -e
test "$kt" -eq 0 && test "$rs" -eq 0
