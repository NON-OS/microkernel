#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of erlang-test held to its fixture, on the Erlang of ../host.sh
# (HOST, default target/erlang-host):
#   bash userland/nonos_erlang/suite/check.sh [HOST]
# The modules of this directory run fixture/fixture_SUITE.erl by the list
# fixture/cases.txt in a work directory laid out as runner.c lays out
# its own: a first run, which a case ends; a resume, which records it as a
# CRASH and goes on to the summary; a resume after the summary; a start
# from a case; a start one past the last case, which gives the summary
# alone; and a batch of no time, which stops after one case. Each
# run gives the records of fixture/records.expected, in that order.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${1:-$ROOT/target/erlang-host}")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_erlang suite check: $*" >&2; exit 1; }
bash "$HERE/../test/pace_check.sh" "$HB/bin" || fail "records past the pace of the serial console"
W="$WORK/erlang-test"
mkdir -p "$W/suite" "$W/test"
"$HB/bin/erlc" -o "$W/suite" $(ls "$HERE"/*.erl | grep -v '/erlang_test_list\.erl$')
"$HB/bin/erlc" -o "$W/test" "$HERE/fixture/fixture_SUITE.erl"
cp -R "$HERE/fixture/fixture_SUITE_data" "$W/test/"
cp "$HERE/fixture/cases.txt" "$W/"
# One run of the runner as runner.c starts it, with no HOME, as the
# NONOS shell gives none: its records after a line that names the run,
# the status of the emulator after them.
run() { # NAME ARGS...
	local name="$1"; shift
	echo "== $name"
	(cd "$W" && env -u HOME ERLANG_TEST_ROOT="$WORK" "$HB/bin/erl" -home "$W" -noshell -noinput -pa "$W/suite" -pa "$W/test" \
		-run erlang_test main "$@" < /dev/null 2> /dev/null) | grep -v '^$' || echo "status $?"
}
{
	run first
	run resume resume
	run again resume
	run from 9
	run past 13
	ERLANG_TEST_BATCH=0 run batch
} > "$WORK/records"
diff "$HERE/fixture/records.expected" "$WORK/records" ||
	fail "the records are not fixture/records.expected"
# What the cases printed and what logger reported is in output.log of the
# work directory, and none of it among the records.
for said in "printed by the case" "reported_by_logger"; do
	grep -q "$said" "$W/output.log" || fail "output.log holds no '$said'"
	! grep -q "$said" "$WORK/records" || fail "'$said' is among the records"
done
echo "nonos_erlang suite check: $(grep -c '^== ' "$WORK/records") runs, the records of fixture/records.expected"
