#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
base=b7f422619aef3fff37c2aed776514a12c32821ea
for name in Scope SleepRules DailyStepRules; do
  git show "$base:mobile/android/contract/src/main/kotlin/org/healthdesk/contract/$name.kt" > "$tmp/$name.kt"
done
if [[ -n "${KOTLIN_HOME:-}" ]]; then
  "$KOTLIN_HOME/bin/kotlinc" -jvm-target 17 "$tmp"/*.kt src/main/kotlin src/test/kotlin -include-runtime -d "$tmp/source.jar"
  java -cp "$tmp/source.jar" org.healthdesk.source.BoundariesKt
  exit
fi
lib="${GRADLE_HOME:?Set GRADLE_HOME to unpacked Gradle 8.11.1}/lib"
java -cp "$lib/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect \
  -cp "$lib/kotlin-stdlib-2.0.20.jar" "$tmp"/*.kt src/main/kotlin src/test/kotlin -d "$tmp/source.jar"
java -cp "$tmp/source.jar:$lib/kotlin-stdlib-2.0.20.jar" org.healthdesk.source.BoundariesKt
