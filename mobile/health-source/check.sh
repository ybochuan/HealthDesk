#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export SPORT_FIXTURES="$tmp"
python3 -B encode.py "$tmp" | diff -u fixtures.sha256 -
jackson="${JACKSON_CORE:-${GRADLE_HOME:-}/lib/jackson-core-2.16.1.jar}"
echo "f5f8ef90609e64fec82eb908e497dc7d81b2eb983fe509b870292a193cde4dfb  $jackson" | sha256sum -c -
base=b7f422619aef3fff37c2aed776514a12c32821ea
for name in Scope SleepRules DailyStepRules; do
  git show "$base:mobile/android/contract/src/main/kotlin/org/healthdesk/contract/$name.kt" > "$tmp/$name.kt"
done
if [[ -n "${KOTLIN_HOME:-}" ]]; then
  "$KOTLIN_HOME/bin/kotlinc" -jvm-target 17 -cp "$jackson" "$tmp"/*.kt src/main/kotlin src/test/kotlin -include-runtime -d "$tmp/source.jar"
  java -cp "$tmp/source.jar:$jackson" org.healthdesk.source.BoundariesKt
  exit
fi
lib="${GRADLE_HOME:?Set GRADLE_HOME to unpacked Gradle 8.11.1}/lib"
java -cp "$lib/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect \
  -cp "$lib/kotlin-stdlib-2.0.20.jar:$jackson" "$tmp"/*.kt src/main/kotlin src/test/kotlin -d "$tmp/source.jar"
java -cp "$tmp/source.jar:$lib/kotlin-stdlib-2.0.20.jar:$jackson" org.healthdesk.source.BoundariesKt
