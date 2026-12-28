#!/usr/bin/env bash
# F1 B1 test-only: actual Kotlin/JVM source, static checks, native source signature compile only.
# No Android Gradle build, emulator, SQLCipher execution, notifications, native auth, or media.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
src="$(cd -- "${1:?Frozen cae product source root}" && pwd)"
testdir="$(cd -- "${2:-$here/../../../mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview}" && pwd)"
deps="$(cd -- "${M6_KOTLIN_DEPS:?Official locked Kotlin/JUnit JAR directory}" && pwd)"
while IFS=$'\t' read -r ref file sha;do
 test "$ref" = cae76e58754a0efd96514ecf2ce5a293b0126c17
 test "$(git hash-object "$src/$file")" = "$sha" || { echo "Source mismatch: $file" >&2; exit 2; }
done <"$here/source-lock.tsv"
printf '20 exact cae source/dependency blobs match\n'
test "$(git hash-object "$here/kotlin-lock.tsv")" = 9fb8c25eacf953da9c9bff137b1ec18f10aa8d51
python - "$src" "$here" "$deps" <<'PY'
import sys,hashlib,xml.etree.ElementTree as E
from pathlib import Path
s,h,j=map(Path,sys.argv[1:])
meta={}
for artifact in E.parse(s/"mobile/android/gradle/verification-metadata.xml").iter():
 if artifact.tag.rsplit("}",1)[-1]=="artifact":
  meta.setdefault(artifact.attrib.get("name",""),set()).update(x.attrib.get("value","") for x in artifact if x.tag.rsplit("}",1)[-1]=="sha256")
rows=[l.split("\t") for l in (h/"kotlin-lock.tsv").read_text().splitlines()]
assert len(rows)==10
for n,sha in rows:assert sha in meta[n] and hashlib.sha256((j/n).read_bytes()).hexdigest()==sha,n
print("10 actual official JAR SHA256 values match current cae full Gradle verification metadata")
PY
tmp="$(mktemp -d)";trap 'rm -rf -- "$tmp"' EXIT
python "$here/source-signatures.py" "$src" >"$tmp/static.out"
cat "$tmp/static.out"
test "$(sha256sum "$tmp/static.out" | cut -d' ' -f1)" = 7663d313a14789143a895596bc4188d6814a4ad8818fd6ad9a1569a9da04b456
compiler="$(printf '%s:' "$deps"/{kotlin-compiler-embeddable-2.0.21,kotlin-daemon-embeddable-2.0.21,kotlin-reflect-1.6.10,kotlin-script-runtime-2.0.21,kotlin-stdlib-2.0.21,kotlinx-coroutines-core-jvm-1.6.4,trove4j-1.0.20200330,annotations-13.0}.jar)"
compiler="${compiler%:}"
rcp="$deps/kotlin-stdlib-2.0.21.jar:$deps/annotations-13.0.jar:$deps/junit-4.13.2.jar:$deps/hamcrest-core-1.3.jar"
actual=("$src/mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/"{CareTasks,CareJournal,CareReminders,FollowWorkspace}.kt "$src/mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt")
old=("$src/mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/"{CareContractTest,CareJournalTest,FollowWorkspaceTest}.kt)
compile(){
 java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$rcp" -d "$1" "${@:2}"
}
compile "$tmp/red.jar" "${actual[@]}" "$testdir/B1ReadOnlyTypes.kt" "$here/RedWorkspace.kt" "$here/PureProbe.kt"
set +e
java -cp "$tmp/red.jar:$rcp" org.healthdesk.preview.PureProbeKt >"$tmp/red.out" 2>"$tmp/red.err";red=$?
set -e
test "$red" = 1
grep -Fx 'B1 F1 pure assertions=70 failed=32' "$tmp/red.out"
test "$(sha256sum "$tmp/red.err" | cut -d' ' -f1)" = 1665d39b7374384fc8c9037c60dd14af06b23db56637026e8a9aa1e3a91b9b99
compile "$tmp/green.jar" "${actual[@]}" "${old[@]}" "$testdir/B1ReadOnlyTypes.kt" "$testdir/B1ReadOnlyWorkspace.kt" "$here/PureProbe.kt"
java -cp "$tmp/green.jar:$rcp" org.healthdesk.preview.PureProbeKt >"$tmp/green.out"
grep -Fx 'B1 F1 pure assertions=70 failed=0' "$tmp/green.out"
java -cp "$tmp/green.jar:$rcp" org.junit.runner.JUnitCore org.healthdesk.care.CareContractTest org.healthdesk.care.CareJournalTest org.healthdesk.care.FollowWorkspaceTest >"$tmp/old-junit.out"
grep -Fx 'OK (20 tests)' "$tmp/old-junit.out"
# The new native test source is type checked against explicit non-executable signatures,
# the actual Care model, and JUnit ONLY. Do not ever run this JAR's instrumented tests.
compile "$tmp/native-signature-only.jar" "${actual[@]}" "$testdir/B1ReadOnlyTypes.kt" "$testdir/B1ReadOnlyWorkspace.kt" "$testdir/M6B1NativeCandidateTest.kt" "$here/signature-only/"*.kt >"$tmp/native-type.out" 2>"$tmp/native-type.err"
python - "$tmp/native-signature-only.jar" <<'PY'
import sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as z:
 for c in ('org/healthdesk/preview/M6B1NativeCandidateTest.class','org/healthdesk/preview/B1ReadOnlyWorkspace.class'):
  assert c in z.namelist()
  print(c)
PY
printf 'Kotlin instrumentation source signature-only compile exit=0; no Android build/runner execution\n' >>"$tmp/native-type.out"
test ! -s "$tmp/native-type.err"
cat "$tmp/native-type.out"
for f in static.out red.err red.out green.out native-type.out;do cmp "$tmp/$f" "$here/evidence/$f";done
sha256sum "$tmp/"{static.out,red.err,red.out,green.out,native-type.out}
echo 'Pure JVM evidence only; old JUnit regression separate, three native tests NOT RUN; no actual MemberGate, backup or production.'
