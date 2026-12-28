#!/usr/bin/env bash
# Compile selected upstream JVM tests in a disposable tree without switching branches.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
lib="${GRADLE_HOME:?Set GRADLE_HOME to unpacked Gradle 8.11.1}/lib"
base=mobile/android/contract/src
code=$base/main/kotlin/org/healthdesk/contract
tests=$base/test/kotlin/org/healthdesk/contract
sdk=mobile/android/app/src/m5Hc/kotlin/org/healthdesk/preview/HcSdkEvidence.kt
git archive b7f422619aef3fff37c2aed776514a12c32821ea "$base" "$sdk" p0/hc05e/HcSdkEvidenceJvmTest.kt | tar -xC "$tmp"
git archive 3e3631eae7d8f48b10c2d2b49ee8f32cb8a9aabd mobile/android/m7Lab/src | tar -xC "$tmp"
git archive 3e09dc8f993c1dae0963a740899824766f3e3aca "$tests/vendor" | tar -xC "$tmp"
cd "$tmp"
cp="$lib/kotlin-stdlib-2.0.20.jar:$lib/junit-4.13.2.jar:$lib/hamcrest-core-1.3.jar"
java -cp "$lib/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -cp "$cp" \
  "$code" "$tests"/{ScopeTest,WeightTest}.kt "$tests/vendor" "$sdk" p0/hc05e/HcSdkEvidenceJvmTest.kt \
  mobile/android/m7Lab/src -d history.jar
classes=$(unzip -Z1 history.jar | grep 'Test.class$' | sed 's/\.class$//;s|/|.|g')
java -cp "history.jar:$cp" org.junit.runner.JUnitCore $classes
