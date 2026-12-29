#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out/host.jar" "$out/ts" "$out/jvm"; rmdir "$out"' EXIT
f=docs/quality/06c1-f1-local
k=mobile/android/m6CareLab/src
deps=${M6_KOTLIN_DEPS:?verified Kotlin 2.0.21 and JUnit directory}
cp=""
while IFS=$'\t' read -r jar digest; do
    test "$(sha256sum "$deps/$jar" | cut -d' ' -f1)" = "$digest"
    grep -q "$digest" mobile/android/gradle/verification-metadata.xml
    cp="${cp:+$cp:}$deps/$jar"
done < docs/quality/06b1-f1-local/kotlin-lock.tsv
p=mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect \
    -classpath "$cp" -d "$out/host.jar" "$f"/host/*.kt "$p"/{Medication,Cycle}*.kt \
    "$k"/main/kotlin/org/healthdesk/care/*.kt \
    mobile/android/contract/src/main/kotlin/org/healthdesk/contract/{ErrorCatalog,Failures}.kt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.MainKt
