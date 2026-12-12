#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# run-parallel.js on runner/, one made test for each verdict, with the node
# of the build machine (NODE, default node on PATH):
#   userland/nonos_node/test/run-parallel-test.sh
# Each test has to get the verdict runner/expected.txt gives it (a pass, a
# throw, an exit code, the TAP skip line, a test that never ends, a flag
# taken by the Worker, a module), and a part of the list (FIRST and COUNT)
# has to run only that part.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
NODE="${NODE:-node}"
fail() { echo "run-parallel-test: $*" >&2; exit 1; }
run() { NODE_PARALLEL_TIMEOUT=2000 "$NODE" "$HERE/run-parallel.js" "$HERE/runner/list.txt" "$HERE/runner" "" "$@" |
	grep -v '^node-parallel:   '; }
diff -u "$HERE/runner/expected.txt" <(run) || fail "the verdicts differ from runner/expected.txt"
part="$(run 1 2)"
[ "$part" = "$(sed -n '2,3p' "$HERE/runner/expected.txt")
node-parallel: summary 2 run, 0 pass, 2 fail, 0 skip, 0 timeout" ] || fail "FIRST 1 COUNT 2 ran: $part"
echo "run-parallel-test: $(grep -c '^node-parallel: [A-Z]' "$HERE/runner/expected.txt") verdicts as expected," \
	"and a part of the list runs alone, on node $("$NODE" --version)"
