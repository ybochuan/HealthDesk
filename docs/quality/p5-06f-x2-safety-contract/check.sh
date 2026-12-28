#!/usr/bin/env bash
set -euo pipefail
if [[ $# -lt 2 || $# -gt 3 || ( $# == 3 && "$3" != "--guard-red" && "$3" != "--no-op-red" ) ]]; then
  echo "usage: bash check.sh /path/to/13-locked-jars /path/to/e5c9b84-X1-Candidate.kt [--guard-red|--no-op-red]" >&2
  exit 2
fi
HERE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
DEPS="$(cd "$1" && pwd)"
X1="$(realpath "$2")"
(cd "$ROOT"; sha256sum -c "$HERE/source.sha256")
printf '%s  %s\n' '2b0dc887b25eacfdedbb7fb7f6bfa4845b4b8efa1ffe79306a24286c68acd22d' "$X1"|sha256sum -c -
CP=""
while read -r hash filename; do
  [[ "$hash" =~ ^[0-9a-f]{64}$ && "$filename" =~ ^[a-zA-Z0-9._-]+\.jar$ ]]
  printf '%s  %s\n' "$hash" "$filename" | (cd "$DEPS"; sha256sum -c -)
  CP="$CP:$DEPS/$filename"
done < "$HERE/deps.sha256"
CP="${CP#:}"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
MODEL="$HERE/SafetyContract.kt"
if [[ $# == 3 && "$3" == "--guard-red" ]]; then
  python3 "$HERE/guard-negative.py" --source "$MODEL" --out "$TMP/SafetyContract.kt"
  MODEL="$TMP/SafetyContract.kt"
elif [[ $# == 3 && "$3" == "--no-op-red" ]]; then
  cp "$HERE/red-scaffold.kt.txt" "$TMP/SafetyContract.kt"
  MODEL="$TMP/SafetyContract.kt"
fi
P="$ROOT/mobile/android"
java -version
java -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 17 \
  -classpath "$CP" -d "$TMP/pure-tests.jar" \
  "$P/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt" \
  "$P/contract/src/main/kotlin/org/healthdesk/contract/CredentialWindow.kt" \
  "$P/app/src/main/kotlin/org/healthdesk/preview/ExperimentRevocations.kt" \
  "$P/contract/src/test/kotlin/org/healthdesk/contract/LeaseTest.kt" \
  "$P/contract/src/test/kotlin/org/healthdesk/contract/CredentialWindowTest.kt" \
  "$P/app/src/m7NativeTest/kotlin/org/healthdesk/preview/ExperimentRevocationsTest.kt" \
  "$X1" "$MODEL" "$HERE/SafetyContractTest.kt"
java -cp "$TMP/pure-tests.jar:$CP" org.junit.runner.JUnitCore org.healthdesk.contract.LeaseTest \
  org.healthdesk.contract.CredentialWindowTest org.healthdesk.preview.ExperimentRevocationsTest > "$TMP/original.log" 2>&1
cat "$TMP/original.log"; grep -F 'OK (13 tests)' "$TMP/original.log"
set +e
java -Dsynthetic.b2.schema="$ROOT/p1/web/src/b2-schema.json" -cp "$TMP/pure-tests.jar:$CP" \
  org.junit.runner.JUnitCore healthdesk.b2.x2.synthetic.SafetyContractTest > "$TMP/x2.log" 2>&1
rc=$?
set -e
if [[ $# == 3 && "$3" == "--guard-red" ]]; then
  [[ "$rc" == 1 ]]
  grep -F 'Tests run: 39,  Failures: 3' "$TMP/x2.log"
  grep -F 'recoveryRequiresActualSyntheticLedgerEmptyEvenIfFixtureClaimsEmpty' "$TMP/x2.log"
  grep -F 'recoveryManifestDigestMustMatchApprovedIntentEvenIfAllOtherFieldsAgree' "$TMP/x2.log"
  grep -F 'forgedMetadataReceiptWithAllSameFieldsCannotBeDelivered' "$TMP/x2.log"
  echo "Three guard-removal controls failed as expected (1)"
elif [[ $# == 3 && "$3" == "--no-op-red" ]]; then
  [[ "$rc" == 1 ]]
  grep -E 'Tests run: 39,  Failures: [1-9][0-9]*' "$TMP/x2.log"
  grep -F 'independent read challenge' "$TMP/x2.log"
  echo "No-op RED failed assertions as expected (1)"
else
  cat "$TMP/x2.log"
  [[ "$rc" == 0 ]]
  grep -F 'OK (39 tests)' "$TMP/x2.log"
fi
