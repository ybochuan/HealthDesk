#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out/care.jar" "$out/EncounterRules.kt" "$out/EncounterContractTest.kt"; rmdir "$out"' EXIT
f=docs/quality/06c1-f1-local
oral=docs/quality/06c2-f1-local
life=docs/quality/06c4-f1-local
meals=docs/quality/06c3-f1-local
k=mobile/android/m6CareLab/src
deps=${M6_KOTLIN_DEPS:?verified Kotlin 2.0.21 and JUnit directory}
cp=""
while IFS=$'\t' read -r jar digest; do
    test "$(sha256sum "$deps/$jar" | cut -d' ' -f1)" = "$digest"
    grep -q "$digest" mobile/android/gradle/verification-metadata.xml
    cp="${cp:+$cp:}$deps/$jar"
done < docs/quality/06b1-f1-local/kotlin-lock.tsv
# Rebuild the first four cases on the pre-validation implementation in a temp directory.
ep=docs/quality/06d1b-a-local
patch --quiet -o "$out/EncounterRules.kt" "$k/main/kotlin/org/healthdesk/care/EncounterRules.kt" <"$ep/red.patch"
sed '/@Test fun replaySourceAndLimits/,$d' "$k/test/kotlin/org/healthdesk/care/EncounterContractTest.kt" >"$out/EncounterContractTest.kt"
echo '}' >>"$out/EncounterContractTest.kt"
mapfile -d '' sources < <(find "$k" -name '*.kt' ! -name EncounterRules.kt ! -name EncounterContractTest.kt -print0)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d "$out/care.jar" "${sources[@]}" "$out/EncounterRules.kt" "$out/EncounterContractTest.kt"
java -cp "$out/care.jar:$cp" org.junit.runner.JUnitCore org.healthdesk.care.{CareContractTest,CareJournalTest,FollowWorkspaceTest,M6MedicationContractTest,CycleContractTest,OralContractTest,LifeContractTest,MealContractTest,EpisodeContractTest,ReportContractTest,EncounterContractTest}
