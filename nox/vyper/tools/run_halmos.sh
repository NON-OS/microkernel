#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The halmos checks of the compiled bytecode that finish within seconds on
# halmos 0.3.3. Each must PASS; anything else fails. Most run on the
# default solver. The split bounds and the two-staker slash coverage check
# multiply and divide 256-bit words and run under tools/halmos_solver.sh,
# as do two controls: false claims the same solver command must not prove.
# The three-staker slash coverage check has no recorded pass on any solver
# and is run by hand (docs/verification.md).
#
#   tools/run_halmos.sh   (from nox/vyper; halmos, forge on PATH)
set -euo pipefail
cd "$(dirname "$0")/../symbolic"
checks=(check_split_sum check_split_is_lean_parts check_cap_bounds check_cap_monotone
        check_cap_doubles check_slash_two_accounted check_slash_three_accounted
        check_harvest_two_covered check_harvest_two_accounted check_slash_last_burns)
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
# NoxProofAnchor keeps the first anchoring of a triple: its nested map
# keyed by symbolic words needs the generic layout.
out=$(halmos --function check_first_anchor_kept --storage-layout generic 2>&1 || true)
line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
echo "${line:-check_first_anchor_kept: no result}"
grep -q "\[PASS\]" <<<"$line" || fail=1
# The equal shares of the proof bounty: storage keyed by symbolic recipients
# needs the generic layout, and three recipients a loop bound of 4.
shares=(check_shares_whole check_shares_equal check_shares_none)
for c in "${shares[@]}"; do
  out=$(halmos --function "$c" --storage-layout generic --loop 4 2>&1 || true)
  line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
  echo "${line:-$c: no result}"
  grep -q "\[PASS\]" <<<"$line" || fail=1
  grep -q "loop unrolling bound" <<<"$out" && { echo "$c: not fully explored"; fail=1; }
done
solver="$(cd ../tools && pwd)/halmos_solver.sh"
wide=(check_split_team check_split_creators check_split_work check_slash_two_covered)
for c in "${wide[@]}"; do
  out=$(halmos --function "$c" --solver-command "$solver" --solver-timeout-assertion 120000 2>&1 || true)
  line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
  echo "${line:-$c: no result}"
  grep -q "\[PASS\]" <<<"$line" || fail=1
done
# Controls. The work part is over half the fee by up to 1.5 wei, so the
# bound of 1.4 must be refuted with a counterexample. The strict slash
# bound is false and must not be proved.
out=$(halmos --function control_split_work_bound --solver-command "$solver" --solver-timeout-assertion 120000 2>&1 || true)
line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
echo "${line:-control_split_work_bound: no result}"
if ! grep -q "\[FAIL\]" <<<"$line" || ! grep -q "Counterexample" <<<"$out"; then
  echo "control_split_work_bound: a false bound was not refuted"; fail=1
fi
out=$(halmos --function control_slash_two_strict --solver-command "$solver" --solver-timeout-assertion 120000 2>&1 || true)
line=$(grep -E "\[(PASS|FAIL|TIMEOUT|ERROR)\]" <<<"$out" | sed 's/\x1b\[[0-9;]*m//g' || true)
echo "${line:-control_slash_two_strict: no result}"
if ! grep -qE "\[(FAIL|TIMEOUT)\]" <<<"$line"; then
  echo "control_slash_two_strict: a false bound was not left unproved"; fail=1
fi
[ "$fail" -eq 0 ] && echo "halmos: all $(( ${#checks[@]} + 2 + ${#shares[@]} + ${#wide[@]} )) checks passed, 2 controls held"
exit "$fail"
