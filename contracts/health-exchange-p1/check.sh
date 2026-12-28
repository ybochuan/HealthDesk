#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${KOTLIN_DEPS:?set KOTLIN_DEPS to the directory of pre-verified jars listed in kotlin-deps.sha256}"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
(cd "$deps" && sha256sum -c "$here/kotlin-deps.sha256")
cp="$(awk -v p="$deps" '{print p "/" $2}' "$here/kotlin-deps.sha256" | paste -sd: -)"
out="$(mktemp -d)"
trap 'rm -f "$out/kotlin.jar"; rmdir "$out" 2>/dev/null || true' EXIT
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect \
  -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$out/kotlin.jar" "$here"/kotlin/*.kt
java -cp "$out/kotlin.jar:$deps/kotlin-stdlib-2.0.21.jar" exchange.ContractTestKt "$here/fixtures"
# Caller may supply an isolated target directory. Never fetch packages implicitly.
cargo test --offline --locked --manifest-path "$here/rust/Cargo.toml" -- --nocapture
