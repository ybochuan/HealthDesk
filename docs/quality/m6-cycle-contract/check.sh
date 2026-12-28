#!/usr/bin/env bash
# Pure synthetic C1 only. No Android, database, network, SDK, or runtime grant.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
source_file="${1:-$root/p1/web/src/cycle.ts}"
deps="${M6_KOTLIN_DEPS:?Set M6_KOTLIN_DEPS to Kotlin 2.0.21 dependencies; no downloads performed}"
deps="$(cd -- "$deps" && pwd)"
test "$(git hash-object "$source_file")" = b5fe3b7279f734ac5f7b8e2ff97357c27411b279
(
 cd "$deps"
 sha256sum -c <<'LOCK'
ace2a10dc8e2d5fd34925ecac03e4988b2c0f851650c94b8cef49ba1bd111478  annotations-13.0.jar
c5fd725bffab51846bf3c77db1383c60aaaebfe1b7fe2f00d23fe1b7df0a439d  trove4j-1.0.20200330.jar
9fa8cdd1de0dccffe154c997d423ec6b5f53cd6d9177e3a77a9b0de03fb1bc81  kotlin-compiler-embeddable-2.0.21.jar
b1a0a73c5022f8dd05a638c6b76b2bd7361818a1f3860ff2644133b1dd2bdb03  kotlin-daemon-embeddable-2.0.21.jar
3277ac102ae17aad10a55abec75ff5696c8d109790396434b496e75087854203  kotlin-reflect-1.6.10.jar
9c111f8d08ade455566272d561921adc2b2cb6b7a4ccee38d9829c5e3a1ca6a3  kotlin-script-runtime-2.0.21.jar
f31cc53f105a7e48c093683bbd5437561d1233920513774b470805641bedbc09  kotlin-stdlib-2.0.21.jar
c24c8bb27bb320c4a93871501a7e5e0c61607638907b197aef675513d4c820be  kotlinx-coroutines-core-jvm-1.6.4.jar
LOCK
)
cp="$deps/kotlin-compiler-embeddable-2.0.21.jar:$deps/kotlin-daemon-embeddable-2.0.21.jar:$deps/kotlin-reflect-1.6.10.jar:$deps/kotlin-script-runtime-2.0.21.jar:$deps/kotlin-stdlib-2.0.21.jar:$deps/kotlinx-coroutines-core-jvm-1.6.4.jar:$deps/trove4j-1.0.20200330.jar:$deps/annotations-13.0.jar"
tmp="$(mktemp -d)"
trap 'rm -f -- "$tmp/candidate.jar" "$tmp/kotlin.out" "$tmp/node.out"; rmdir "$tmp"' EXIT
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect \
  -classpath "$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar" \
  -d "$tmp/candidate.jar" "$here/CycleCandidate.kt" "$here/CycleTest.kt"
java -cp "$tmp/candidate.jar:$deps/kotlin-stdlib-2.0.21.jar" candidate.CycleTestKt "$here/vectors.tsv" > "$tmp/kotlin.out"
node --experimental-strip-types "$here/oracle.mjs" "$(realpath "$source_file")" "$here/vectors.tsv" > "$tmp/node.out"
cmp "$tmp/kotlin.out" "$tmp/node.out"
sha256sum "$tmp/kotlin.out" "$tmp/node.out"
printf 'Exact projection output match; no product claim.\n'
