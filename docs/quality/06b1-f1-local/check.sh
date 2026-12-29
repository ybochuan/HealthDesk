#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out/care.jar"; rmdir "$out"' EXIT
k=mobile/android/m6CareLab/src
deps=${M6_KOTLIN_DEPS:?verified Kotlin 2.0.21 and JUnit directory}
cp=""
while IFS=$'\t' read -r jar digest; do
    test "$(sha256sum "$deps/$jar" | cut -d' ' -f1)" = "$digest"
    grep -q "$digest" mobile/android/gradle/verification-metadata.xml
    cp="${cp:+$cp:}$deps/$jar"
done < docs/quality/06b1-f1-local/kotlin-lock.tsv
mapfile -d '' sources < <(find "$k" -name '*.kt' -print0)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d "$out/care.jar" "${sources[@]}"
java -cp "$out/care.jar:$cp" org.junit.runner.JUnitCore org.healthdesk.care.{CareContractTest,CareJournalTest,FollowWorkspaceTest,M6MedicationContractTest}
