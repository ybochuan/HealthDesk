#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
base=b7f422619aef3fff37c2aed776514a12c32821ea
git show "$base:mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Scope.kt" > "$tmp/Scope.kt"
lib="${GRADLE_HOME:?Set GRADLE_HOME to unpacked Gradle 8.11.1}/lib"
java -cp "$lib/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect \
  -cp "$lib/kotlin-stdlib-2.0.20.jar" "$tmp/Scope.kt" src/main/kotlin src/test/kotlin -d "$tmp/source.jar"
java -cp "$tmp/source.jar:$lib/kotlin-stdlib-2.0.20.jar" org.healthdesk.source.BoundariesKt
