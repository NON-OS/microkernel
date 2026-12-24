#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The side-by-side steps of nonos-ci/local-checks.sh (nonos-ci/gate_steps.sh)
# on stand-in steps: results print in the order the steps were named however
# they finish, a failing step fails the run with its own last lines, a step
# that dies before it leaves an exit status fails, notes of a passing step
# are kept, and two slow steps run at once.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
d="$(mktemp -d)"
trap 'rm -rf "$d"' EXIT
n=0

run() { # SCRIPT: the steps, sourced after gate_steps.sh; prints "fail=N"
    bash -c ". '$here/gate_steps.sh'; fail=0; $1
steps_finish; echo fail=\$fail" 2>&1
}
want() { # NAME TEXT OUTPUT
    [[ "$3" == *"$2"* ]] || { echo "gate-steps: $1: no '$2' in:"; sed 's/^/    /' <<< "$3"; exit 1; }
    n=$((n + 1))
}

out="$(run 'step slow sleep 0.6; step quick true')"
want order "local-checks: ok   slow
local-checks: ok   quick
fail=0" "$out"

out="$(run 'step good true; step bad sh -c "echo first; echo why it broke; exit 3"; step after true')"
want failure "local-checks: FAIL bad (exit 3)" "$out"
want failure-lines "    why it broke" "$out"
want failure-fails "fail=1" "$out"
want others-still "local-checks: ok   after" "$out"
want whole "local-checks: ok   good
local-checks: FAIL bad (exit 3)
    first
    why it broke
local-checks: ok   after
fail=1" "$out"

# The job's own shell is killed, so it never writes an exit status.
out="$(run 'gone() { kill -9 "$(cut -d" " -f4 /proc/$BASHPID/stat)"; }; step gone gone')"
want died "local-checks: FAIL gone (left no exit status)" "$out"
want died-fails "fail=1" "$out"

out="$(run 'step noted echo "unit-check: note long.rs is long"')"
want note "local-checks: ok   noted
    unit-check: note long.rs is long" "$out"

start="$(date +%s%N)"
out="$(run 'step a sleep 1; step b sleep 1; step c sleep 1')"
took=$((($(date +%s%N) - start) / 1000000))
want three "fail=0" "$out"
[ "$took" -lt 2500 ] || { echo "gate-steps: three steps of 1 s took $took ms, one after another"; exit 1; }
n=$((n + 1))

echo "gate-steps: steps run side by side and report in order, each on its own output ($n cases)"
