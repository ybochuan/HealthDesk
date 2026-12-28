#!/usr/bin/env bash
set -euo pipefail
# Independent pure B1 contract. No Android, network, native DB, or OS notification.
here="$(cd -- "$(dirname -- "$0")" && pwd)"
root="$(cd -- "${1:-$here/../../..}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Existing verified Kotlin 2.0.21/JUnit jars required}" && pwd)"
while read -r hash path; do
  test "$(git hash-object "$root/$path")" = "$hash" || { printf 'source mismatch: %s\n' "$path" >&2; exit 2; }
done <<'LOCK_SRC'
d9ac92ac76bf259c126256a3a6234dd0645b25ba mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareTasks.kt
92a3784ef127187ff258df84c80d45948b0a7597 mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareJournal.kt
714bdd360e248ab7070f503db14310d7ca0d4cfb mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareReminders.kt
e88811acef30d2c9b3230528f0961a5f08589d62 mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/FollowWorkspace.kt
1075db26537411957de5fdecf212f1d7ffed7735 mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/CareContractTest.kt
2aa1daa84e8bca5b1f3f75151fe5121f63f9283f mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/CareJournalTest.kt
f15ff2d84673935adae72c20ab1697bc80d158d0 mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/FollowWorkspaceTest.kt
3a45f8d272556f737d41c7eefbf66bf31cae28f4 mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt
61973ba9ad930332fc8557d0d8db56ba19eac37d p1/web/src/medication.ts
ec49b7985dd22b946b8bf588b2a18d91cba4cd52 p1/web/src/encounter.ts
9cdba067cefb72d095566a32f79c4a9f2daa9ce4 p1/web/src/episode.ts
3fb2abd5e4369d758f11cf25ffad1fd870184e69 p1/web/src/follow.ts
LOCK_SRC
(
 cd "$deps"; sha256sum -c <<'LOCK_DEPS'
ace2a10dc8e2d5fd34925ecac03e4988b2c0f851650c94b8cef49ba1bd111478  annotations-13.0.jar
c5fd725bffab51846bf3c77db1383c60aaaebfe1b7fe2f00d23fe1b7df0a439d  trove4j-1.0.20200330.jar
9fa8cdd1de0dccffe154c997d423ec6b5f53cd6d9177e3a77a9b0de03fb1bc81  kotlin-compiler-embeddable-2.0.21.jar
b1a0a73c5022f8dd05a638c6b76b2bd7361818a1f3860ff2644133b1dd2bdb03  kotlin-daemon-embeddable-2.0.21.jar
3277ac102ae17aad10a55abec75ff5696c8d109790396434b496e75087854203  kotlin-reflect-1.6.10.jar
9c111f8d08ade455566272d561921adc2b2cb6b7a4ccee38d9829c5e3a1ca6a3  kotlin-script-runtime-2.0.21.jar
f31cc53f105a7e48c093683bbd5437561d1233920513774b470805641bedbc09  kotlin-stdlib-2.0.21.jar
c24c8bb27bb320c4a93871501a7e5e0c61607638907b197aef675513d4c820be  kotlinx-coroutines-core-jvm-1.6.4.jar
8e495b634469d64fb8acfa3495a065cbacc8a0fff55ce1e31007be4c16dc57d3  junit-4.13.2.jar
66fdef91e9739348df7a096aa384a5685f4e875584cce89386a7a47251c4d8e9  hamcrest-core-1.3.jar
LOCK_DEPS
)
cp="$deps/kotlin-compiler-embeddable-2.0.21.jar:$deps/kotlin-daemon-embeddable-2.0.21.jar:$deps/kotlin-reflect-1.6.10.jar:$deps/kotlin-script-runtime-2.0.21.jar:$deps/kotlin-stdlib-2.0.21.jar:$deps/kotlinx-coroutines-core-jvm-1.6.4.jar:$deps/trove4j-1.0.20200330.jar:$deps/annotations-13.0.jar"
testcp="$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar:$deps/junit-4.13.2.jar:$deps/hamcrest-core-1.3.jar"
tmp="$(mktemp -d)"
trap 'rm -f -- "$tmp/actual.jar" "$tmp/legacy.out" "$tmp/legacy.err" "$tmp/kotlin.out" "$tmp/node.out"; rmdir "$tmp"' EXIT
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$testcp" -d "$tmp/actual.jar" \
 "$root/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareTasks.kt" \
 "$root/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareJournal.kt" \
 "$root/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/CareReminders.kt" \
 "$root/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/FollowWorkspace.kt" \
 "$root/mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/CareContractTest.kt" \
 "$root/mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/CareJournalTest.kt" \
 "$root/mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/FollowWorkspaceTest.kt" \
 "$root/mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt" \
 "$here/B1Projection.kt"
set +e
java -cp "$tmp/actual.jar:$testcp" candidate.B1ProjectionKt "$here/vectors.tsv" --reject-legacy-version >"$tmp/legacy.out" 2>"$tmp/legacy.err"
rc=$?
set -e
test "$rc" -eq 1
grep -q 'CareRejection: record.revisionConflict' "$tmp/legacy.err"
cat "$tmp/legacy.err"
printf 'Deliberate legacy-counter mismatch exit=%s (expected)\n' "$rc"
java -cp "$tmp/actual.jar:$testcp" candidate.B1ProjectionKt "$here/vectors.tsv" >"$tmp/kotlin.out"
node --experimental-strip-types "$here/oracle.mjs" "$root/p1/web/src/medication.ts" "$here/vectors.tsv" >"$tmp/node.out"
cmp "$tmp/kotlin.out" "$tmp/node.out"
sha256sum "$tmp/legacy.err" "$tmp/kotlin.out" "$tmp/node.out"
java -cp "$tmp/actual.jar:$testcp" org.junit.runner.JUnitCore org.healthdesk.care.CareContractTest org.healthdesk.care.CareJournalTest org.healthdesk.care.FollowWorkspaceTest
printf 'Actual pure-model projections agree. Unresolved capacity/link/native gates remain.\n'
