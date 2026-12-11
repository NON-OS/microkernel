#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The halmos checks of the compiled bytecode that finish within seconds on
# halmos 0.3.3 default solver. Each must PASS; anything else fails. The
# split bounds and the slash coverage checks need bitwuzla and minutes to
# hours, and are run by hand (README, "Symbolic checks").
#
#   tools/run_halmos.sh   (from nox/vyper; halmos, forge on PATH)
set -euo pipefail
cd "$(dirname "$0")/../symbolic"
checks=(check_split_sum check_split_is_lean_parts check_cap_bounds check_cap_monotone
        check_cap_doubles check_slash_two_accounted check_slash_three_accounted
        check_harvest_two_covered check_harvest_two_accounted)
fail=0
for c in "${checks[@]}"; do
  out=$(halmos --function "$c" 2>&1 || true)
  line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
  echo "${line:-$c: no result}"
  grep -q "\[PASS\]" <<<"$line" || fail=1
done
out=$(halmos --function check_no_caller --storage-layout generic 2>&1 || true)
line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
echo "${line:-check_no_caller: no result}"
grep -q "\[PASS\]" <<<"$line" || fail=1
[ "$fail" -eq 0 ] && echo "halmos: all $(( ${#checks[@]} + 1 )) checks passed"
exit "$fail"
