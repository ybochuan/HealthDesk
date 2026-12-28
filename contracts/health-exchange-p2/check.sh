#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
p1="$(cd "$here/../health-exchange-p1" && pwd)"
: "${KOTLIN_DEPS:?set path to frozen P1 verified jars}"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
(cd "$deps" && sha256sum -c "$p1/kotlin-deps.sha256")
cp="$(awk -v p="$deps" '{print p "/" $2}' "$p1/kotlin-deps.sha256" | paste -sd: -)"
out="$(mktemp -d)"
trap 'rm -f "$out/p2.jar"; rmdir "$out" 2>/dev/null || true' EXIT
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect \
  -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$out/p2.jar" "$here"/kotlin/*.kt
java -cp "$out/p2.jar:$deps/kotlin-stdlib-2.0.21.jar" p2.TypedContractTestKt "$here/fixtures"
cargo test --offline --locked --manifest-path "$here/rust/Cargo.toml" -- --nocapture
