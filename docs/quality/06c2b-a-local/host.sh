#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out/host.jar" "$out/main.kt" "$out/HostSmoke.kt" "$out/ts" "$out/jvm"; rmdir "$out"' EXIT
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
oral=docs/quality/06c2-f1-local
# Reuse the frozen C1 host doubles without touching the original sources.
sed '/^object R /,$d' "$f/host/main.kt" >"$out/main.kt"
echo 'object R {object string {' >>"$out/main.kt"
grep -oh 'R.string.[a-zA-Z_0-9]*' "$p"/{Medication,Cycle,Oral,Life,Meal,Episode,Report,Encounter}Panel.kt | sort -u | sed 's/R.string.\(.*\)/const val \1=1/' >>"$out/main.kt"
echo '}}' >>"$out/main.kt"
# Extend the frozen oral smoke after its final assertion on the same synthetic member.
sed '/println("Oral state and fake rows only OK")/a\    clinicalSmoke(state,db)' "$oral/HostSmoke.kt" >"$out/HostSmoke.kt"
grep -q 'clinicalSmoke(state,db)' "$out/HostSmoke.kt"
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect \
    -classpath "$cp" -d "$out/host.jar" "$f"/host/{button,compose,res,text}.kt "$out/main.kt" "$out/HostSmoke.kt" docs/quality/06c2b-a-local/ClinicalSmoke.kt docs/quality/06c4-f1-local/LifeSmoke.kt docs/quality/06c3-f1-local/MealSmoke.kt docs/quality/06d1-f1-local/EpisodeSmoke.kt docs/quality/06d-f1-local/ReportSmoke.kt docs/quality/06d1b-a-local/{EncounterSmoke,MaterialStub,RuntimeStub}.kt \
    "$p"/{Medication,Cycle,Oral,Life,Meal,Episode,Report,Encounter}*.kt "$k"/main/kotlin/org/healthdesk/care/*.kt \
    mobile/android/contract/src/main/kotlin/org/healthdesk/contract/{ErrorCatalog,Failures}.kt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.MainKt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.HostSmokeKt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.LifeSmokeKt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.MealSmokeKt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.EpisodeSmokeKt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.ReportSmokeKt
java -cp "$out/host.jar:$cp" org.healthdesk.preview.EncounterSmokeKt
