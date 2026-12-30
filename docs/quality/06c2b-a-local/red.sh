#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out/care.jar" "$out/OralRules.kt"; rmdir "$out"' EXIT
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
git show "063291c0cab88c4a3dd41f130a1e2e70e184389f:$k/main/kotlin/org/healthdesk/care/OralRules.kt" >"$out/OralRules.kt"
mapfile -d '' sources < <(find "$k" -name '*.kt' ! -name OralRules.kt -print0)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d "$out/care.jar" "${sources[@]}" "$out/OralRules.kt"
java -cp "$out/care.jar:$cp" org.junit.runner.JUnitCore org.healthdesk.care.{CareContractTest,CareJournalTest,FollowWorkspaceTest,M6MedicationContractTest,CycleContractTest,OralContractTest,LifeContractTest,MealContractTest,EpisodeContractTest,ReportContractTest,EncounterContractTest,OralClinicalTest}
