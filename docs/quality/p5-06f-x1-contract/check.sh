#!/usr/bin/env bash
set -euo pipefail
if [[ $# -lt 1 || $# -gt 2 || ( $# == 2 && "$2" != "--red" ) ]]; then
  echo "usage: bash check.sh /path/to/locked-dependency-jars [--red]" >&2
  exit 2
fi
HERE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
DEPS="$(cd "$1" && pwd)"
# Exact jar names only; no discovered/extra dependency on the classpath.
CP=""
while read -r hash filename; do
  [[ "$hash" =~ ^[0-9a-f]{64}$ && "$filename" =~ ^[a-zA-Z0-9._-]+\.jar$ ]]
  printf '%s  %s\n' "$hash" "$filename" | (cd "$DEPS"; sha256sum -c -)
  CP="$CP:$DEPS/$filename"
done < "$HERE/deps.sha256"
CP="${CP#:}"
(cd "$ROOT"; sha256sum -c "$HERE/source.sha256")
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
node --version; java -version
cd "$ROOT"
node --experimental-strip-types --test p1/web/tests/b2.test.mjs
node "$HERE/vectors.mjs" "$TMP/vectors.json"
node --experimental-strip-types "$HERE/oracle.mjs" "$TMP/vectors.json" "$TMP/ts-golden.json"
(cd "$TMP"; sha256sum -c "$HERE/golden.sha256")
CANDIDATE="$HERE/Candidate.kt"
if [[ $# == 2 ]]; then
  cp "$HERE/red-scaffold.kt.txt" "$TMP/Candidate.kt"
  CANDIDATE="$TMP/Candidate.kt"
fi
java -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler \
  -no-stdlib -no-reflect -jvm-target 17 -classpath "$CP" -d "$TMP/test.jar" \
  "$CANDIDATE" "$HERE/Harness.kt"
set +e
java -cp "$TMP/test.jar:$CP" healthdesk.b2.x1.synthetic.HarnessKt \
  "$ROOT/p1/web/src/b2-schema.json" "$TMP/vectors.json" "$TMP/ts-golden.json" > "$TMP/run.log" 2>&1
rc=$?
set -e
if [[ $# == 2 ]]; then
  [[ "$rc" == 1 ]]
  grep -F 'validation 350/469' "$TMP/run.log"
  grep -F 'stats 0/7' "$TMP/run.log"
  grep -F 'synthetic assertion failures=126' "$TMP/run.log"
  echo "RED no-op control correctly failed ($rc); not a product result"
else
  cat "$TMP/run.log"
  [[ "$rc" == 0 ]]
  grep -F 'validation 469/469' "$TMP/run.log"
  grep -F 'stats 7/7' "$TMP/run.log"
fi
