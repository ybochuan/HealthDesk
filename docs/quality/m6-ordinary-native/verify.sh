#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
J=docs/quality/m6-ordinary-native
python -B "$J/audit.py"
python -B -m unittest discover -s "$J" -p test_results.py
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3,06d1,06d}-f1-local docs/quality/{06d1b-a,06c2b-a}-local; do
    python -B "$f/fence.py"
    echo "$f exit=0"
done
python -B -m unittest discover -s p0 -p test_android_ci_gate.py
git diff --check 73ab12170a05726531eb3572b20aec8b077dde5b
echo 'Local static checks exit=0. No Android execution.'
