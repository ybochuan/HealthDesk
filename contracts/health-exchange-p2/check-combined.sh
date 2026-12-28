#!/usr/bin/env bash
# Synthetic six-kind candidate; no platform or device operations.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
: "${KOTLIN_DEPS:?provide P1 SHA-verified Kotlin jars}"
: "${FROZEN_BRIDGE_ROOT:?provide P1b frozen source exports}"
r0root="${R0_ORACLE_ROOT:-$repo}"
bash "$here/check.sh"
bash "$here/next/check.sh"
bash "$here/../health-exchange-p1/check.sh"
bash "$here/../health-exchange-p1/bridge/check.sh"
python3 "$r0root/p0/verify_mobile_contract.py"
