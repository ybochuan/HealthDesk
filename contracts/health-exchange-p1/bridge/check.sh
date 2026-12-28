#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
parent="$(cd "$here/.." && pwd)"
: "${FROZEN_BRIDGE_ROOT:?provide frozen Android and desktop source exports validated by manifest}"
: "${KOTLIN_DEPS:?provide pre-verified jars listed in parent/kotlin-deps.sha256}"
export FROZEN_BRIDGE_ROOT="$(cd "$FROZEN_BRIDGE_ROOT" && pwd)"
deps="$(cd "$KOTLIN_DEPS" && pwd)"
(cd "$FROZEN_BRIDGE_ROOT" && sha256sum -c "$here/frozen-sources.sha256")
(cd "$deps" && sha256sum -c "$parent/kotlin-deps.sha256")
cp="$(awk -v p="$deps" '{print p "/" $2}' "$parent/kotlin-deps.sha256" | paste -sd: -)"
mapfile -t kt < <(awk -v p="$FROZEN_BRIDGE_ROOT" '$2 ~ /\.kt$/ {print p "/" $2}' "$here/frozen-sources.sha256")
test "${#kt[@]}" -eq 6
out="$(mktemp -d)"
trap 'rm -f "$out/bridge.jar"; rmdir "$out" 2>/dev/null || true' EXIT
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect \
  -classpath "$deps/kotlin-stdlib-2.0.21.jar" -d "$out/bridge.jar" "${kt[@]}" "$parent/kotlin/Contract.kt" "$here"/kotlin/*.kt
java -cp "$out/bridge.jar:$deps/kotlin-stdlib-2.0.21.jar" exchange.bridge.FrozenBridgeTestKt "$parent/fixtures" "$here/fixtures"
cargo test --offline --locked --manifest-path "$here/rust/Cargo.toml" -- --nocapture
