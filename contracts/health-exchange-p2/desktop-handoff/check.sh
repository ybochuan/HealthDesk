#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
source_root="${FROZEN_DESKTOP_ROOT:-$(cd "$here/../../.." && pwd)}"
source_root="$(cd "$source_root" && pwd)"
(cd "$source_root" && sha256sum -c "$here/frozen-sources.sha256")
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
while read -r _ p; do
    mkdir -p "$tmp/$(dirname "$p")"
    cp "$source_root/$p" "$tmp/$p"
done < "$here/frozen-sources.sha256"
cp "$here/Cargo.toml" "$here/Cargo.lock" "$tmp/p1/core/"
cp "$here"/harness/*.rs "$tmp/p1/core/src/"
# No production Cargo.toml, SQLCipher/Tauri linkage, or app startup.
cargo test --offline --locked --manifest-path "$tmp/p1/core/Cargo.toml" -- --nocapture
