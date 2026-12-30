#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out/care.jar" "$out/ClinicalReplay.kt" "$out/ts" "$out/jvm"; rmdir "$out"' EXIT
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
# Run the unchanged C2a projection first, then repeat its full timeline including review.
sed -e '1i package clinicalreplay' -e 's/if(c\[4\]!="review") {/run {/' \
    -e 's/\.filterNot { it\[1\]=="review" }//' \
    -e '/println("Applicable fields/c\    check(tested==68 \&\& book.size==15);println("Clinical replay 68 unlinked fields and all 15/15 events including review")' \
    "$oral/OralProjection.kt" >"$out/ClinicalReplay.kt"
mapfile -d '' sources < <(find "$k" -name '*.kt' -print0)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d "$out/care.jar" "${sources[@]}" "$f/Projection.kt" "$oral/OralProjection.kt" "$out/ClinicalReplay.kt" "$life/LifeProjection.kt" "$meals/MealProjection.kt" docs/quality/06d1-f1-local/EpisodeProjection.kt docs/quality/06d-f1-local/ReportProjection.kt docs/quality/06d1b-a-local/EncounterProjection.kt docs/quality/06c2b-a-local/ClinicalProjection.kt
java -cp "$out/care.jar:$cp" org.junit.runner.JUnitCore org.healthdesk.care.{CareContractTest,CareJournalTest,FollowWorkspaceTest,M6MedicationContractTest,CycleContractTest,OralContractTest,LifeContractTest,MealContractTest,EpisodeContractTest,ReportContractTest,EncounterContractTest,OralClinicalTest}
node --experimental-strip-types "$f/oracle.mjs" "$PWD/p1/web/src/cycle.ts" "$f/vectors.tsv" >"$out/ts"
java -cp "$out/care.jar:$cp" ProjectionKt "$f/vectors.tsv" >"$out/jvm"
cmp "$out/ts" "$out/jvm"
node --experimental-strip-types "$oral/oracle.mjs" "$PWD/p1/web/src/oral.ts" "$oral" "$out/ts"
java -cp "$out/care.jar:$cp" OralProjectionKt "$oral" "$out/ts"
java -cp "$out/care.jar:$cp" clinicalreplay.ClinicalReplayKt "$oral" "$out/ts"
node --experimental-strip-types "$life/oracle.mjs" >"$out/ts"
java -cp "$out/care.jar:$cp" LifeProjectionKt "$life/vectors.tsv" >"$out/jvm"
cmp "$out/ts" "$out/jvm"
test "$(wc -l <"$out/ts")" = 34
sha256sum "$out/ts" "$out/jvm"
node --experimental-strip-types "$meals/oracle.mjs" "$PWD/p1/web/src" "$meals" "$out/ts"
java -cp "$out/care.jar:$cp" MealProjectionKt "$meals" >"$out/jvm"
test "$(wc -l <"$out/jvm")" = 16
head -16 "$out/ts" | cmp - "$out/jvm"
sha256sum "$out/jvm"
episode=docs/quality/06d1-f1-local
node --experimental-strip-types "$episode/oracle.mjs" "$PWD/p1/web/src/episode.ts" "$episode" "$out/ts"
java -cp "$out/care.jar:$cp" d1fixture.EpisodeProjectionKt "$episode" >"$out/jvm"
test "$(wc -l <"$out/jvm")" = 20
cmp "$out/ts" "$out/jvm"
echo 'D1a common fields 56, encoded replay and TS trace 20'
sha256sum "$out/jvm"
report=docs/quality/06d-f1-local
node --experimental-strip-types "$report/oracle.mjs" "$PWD/p1/web/src" "$report" "$out/ts"
java -cp "$out/care.jar:$cp" d0fixture.ReportProjectionKt "$report" >"$out/jvm"
test "$(wc -l <"$out/jvm")" = 15
cmp "$out/ts" "$out/jvm"
echo 'D0 common row cases 61 x 2, desktop trace 15'
sha256sum "$out/jvm"
visit=docs/quality/06d1b-a-local
node --experimental-strip-types "$visit/oracle.mjs" >"$out/ts"
java -cp "$out/care.jar:$cp" visitfixture.EncounterProjectionKt "$visit/trace.txt" >"$out/jvm"
test "$(wc -l <"$out/jvm")" = 12
cmp "$out/ts" "$out/jvm"
echo '12 D1b-A stages: encounter fields, histories, follow state and test-only date keys'
sha256sum "$out/jvm"
clinical=docs/quality/06c2b-a-local
node --experimental-strip-types "$clinical/oracle.mjs" >"$out/ts"
java -cp "$out/care.jar:$cp" clinicalfixture.ClinicalProjectionKt "$oral" "$clinical/trace.txt" >"$out/jvm"
test "$(wc -l <"$out/jvm")" = 19
cmp "$out/ts" "$out/jvm"
echo '12 kinds, 18 mixed stages: wall time, FDI, fields, ordered heads, history and stats'
sha256sum "$out/jvm"
