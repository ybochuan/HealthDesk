#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 3 ]]; then
  echo "usage: bash check-rust.sh /path/to/verified-official-rust-tools /path/to/43-official-crate-archives /path/to/locked-kotlin-jars" >&2
  exit 2
fi
HERE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
X="$(cd "$HERE/.." && pwd)"
ROOT="$(cd "$X/../../.." && pwd)"
TOOLS="$(cd "$1" && pwd)"
ARCHIVES="$(cd "$2" && pwd)"
DEPS="$(cd "$3" && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
python3 "$HERE/verify_toolchain.py" --tools "$TOOLS"
(cd "$ROOT"; sha256sum -c "$X/source.sha256")
CP=""
while read -r hash filename; do
  [[ "$hash" =~ ^[0-9a-f]{64}$ && "$filename" =~ ^[a-zA-Z0-9._-]+\.jar$ ]]
  printf '%s  %s\n' "$hash" "$filename" | (cd "$DEPS"; sha256sum -c -)
  CP="$CP:$DEPS/$filename"
done < "$X/deps.sha256"
CP="${CP#:}"
mkdir -p "$TMP/crate/.cargo" "$TMP/cargo-home"
cp "$HERE/Cargo.toml" "$HERE/Cargo.lock" "$HERE/main.rs" "$TMP/crate/"
python3 "$HERE/prepare_vendor.py" --production-lock "$ROOT/p1/core/Cargo.lock" \
  --deps "$HERE/rust-locked-deps.tsv" --archives "$ARCHIVES" --vendor "$TMP/vendor"
python3 "$HERE/extract_actual.py" --repo "$ROOT" --crate "$TMP/crate"
(cd "$TMP/crate"; printf '%s  %s\n' \
  '04daf374de9c405a4e8de448edc4aacaae06da2499943e1e19089149fdcabf2b' 'Cargo.lock' \
  '5333e65f56bb6ba99ce8d43ffccf0f3441e1c4c4a273095dcf996bd26a55a26a' 'p1/core/src/private_space/sexual_health.rs'|sha256sum -c -)
printf '[source.crates-io]\nreplace-with = "verified-vendor"\n[source.verified-vendor]\ndirectory = "%s"\n' "$TMP/vendor" > "$TMP/crate/.cargo/config.toml"
export PATH="$TOOLS/prefix/bin:$PATH"
export RUSTC="$TOOLS/prefix/bin/rustc" CARGO_HOME="$TMP/cargo-home" CARGO_TARGET_DIR="$TMP/target" CARGO_NET_OFFLINE=true
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
"$RUSTC" -Vv
"$TOOLS/prefix/bin/cargo" -V
[[ "$("$RUSTC" --print sysroot)" == "$TOOLS/prefix" ]]
(cd "$TMP/crate"; "$TOOLS/prefix/bin/cargo" build --locked --offline)
node "$X/vectors.mjs" "$TMP/older.json"
# Preserve the previous golden, but do not rerun earlier Kotlin/TS as new work.
(cd "$TMP"; printf '%s  %s\n' '62b3d9709ac156a00b4adfac194843bd5fe4201b2d83db07182b17f14114f312' 'older.json' | sha256sum -c -)
node "$HERE/edge-vectors.mjs" "$TMP/edge.json"
"$TMP/target/debug/b2_x1_rust_oracle" "$TMP/older.json" > "$TMP/old-rust.tsv"
"$TMP/target/debug/b2_x1_rust_oracle" "$TMP/edge.json" > "$TMP/edge-rust.tsv"
java -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 17 \
  -classpath "$CP" -d "$TMP/edge-kotlin.jar" "$X/Candidate.kt" "$HERE/EdgeHarness.kt"
java -cp "$TMP/edge-kotlin.jar:$CP" healthdesk.b2.x1.synthetic.EdgeHarnessKt \
  "$ROOT/p1/web/src/b2-schema.json" "$TMP/edge.json" > "$TMP/edge-kotlin.tsv"
(cd "$TMP"; sha256sum -c "$HERE/output.sha256")
python3 "$HERE/compare.py" --old-vectors "$TMP/older.json" --old-rust "$TMP/old-rust.tsv" \
  --edge-vectors "$TMP/edge.json" --edge-rust "$TMP/edge-rust.tsv" --edge-kotlin "$TMP/edge-kotlin.tsv" \
  --divergences "$HERE/divergences.tsv"
