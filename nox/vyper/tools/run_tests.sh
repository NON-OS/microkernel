#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# Runs nox/vyper test suite one file per process. titanoboa keeps every
# contract a test deploys for the life of the process, and over the whole
# suite one process grows past 9 GB and is killed; each file alone stays
# under 1.5 GB. Every file report (with -rs, so each skip prints its
# reason) is appended to LOG, and the run fails if any file fails.
#
# Usage: tools/run_tests.sh [LOG]   (from nox/vyper; default LOG pytest.log)

set -uo pipefail
log=${1:-pytest.log}
: > "$log"
failed=0
for f in tests/test_*.py; do
  python3 -m pytest -q -p no:cacheprovider -rs "$f" >> "$log" 2>&1
  rc=$?
  # 5: no test collected in the file, which is not a failure.
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 5 ]; then
    echo "FAILED FILE $f (exit $rc)" | tee -a "$log"
    failed=1
  fi
done
passed=$(grep -oE '[0-9]+ passed' "$log" | awk '{s+=$1} END {print s+0}')
skipped=$(grep -oE '[0-9]+ skipped' "$log" | awk '{s+=$1} END {print s+0}')
echo "run_tests: $passed passed, $skipped skipped" | tee -a "$log"
exit "$failed"
