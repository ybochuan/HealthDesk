#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=$(mktemp -d)
trap 'rm -f "$out"/{LifeRules.kt,care.jar,ts,jvm}; rmdir "$out"' EXIT
k=mobile/android/m6CareLab/src
deps=${M6_KOTLIN_DEPS:?verified Kotlin 2.0.21 and JUnit directory}
cp=""
while IFS=$'\t' read -r jar digest; do
    test "$(sha256sum "$deps/$jar" | cut -d' ' -f1)" = "$digest"
    grep -q "$digest" mobile/android/gradle/verification-metadata.xml
    cp="${cp:+$cp:}$deps/$jar"
done < docs/quality/06b1-f1-local/kotlin-lock.tsv
d=docs/quality/06c4-batch-local
src=$k/main/kotlin/org/healthdesk/care
mode=${1:-batch}
[[ "$mode" == red || "$mode" == batch ]]
patch --fuzz=0 -o "$out/LifeRules.kt" "$src/LifeRules.kt" < "$d/$mode.patch"
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d "$out/care.jar" "$src/CareTasks.kt" "$out/LifeRules.kt" "$d"/*.kt
java -cp "$out/care.jar:$cp" org.junit.runner.JUnitCore org.healthdesk.care.BatchTest
node --experimental-strip-types "$d/oracle.mjs" >"$out/ts"
java -cp "$out/care.jar:$cp" org.healthdesk.care.BatchProjectionKt >"$out/jvm"
cmp "$out/ts" "$out/jvm"
echo "Desktop match $(wc -l <"$out/ts") lines"
