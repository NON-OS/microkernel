#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of elixir-test held to its fixture, on the Erlang of
# userland/nonos_erlang/host.sh (HOST, default target/erlang-host) and the
# Elixir ../build.sh compiles with it (OUT, default target/nonos_elixir):
#   bash userland/nonos_elixir/suite/check.sh [HOST [OUT]]
# The modules of this directory run the test files of fixture/lib/elixir/
# test/elixir by the list fixture/files.txt, in a work directory laid out
# as runner.c lays out its own, with a limit of 10 s a file: a first run,
# which a file ends; a resume, which records it as a CRASH and goes on to
# a file past its limit, a TIMEOUT that ends the run; a resume, which goes
# on to the summary; a resume after the summary; a start from a file; a
# start one past the last file, which gives the summary alone; and a batch
# of no time, which stops after one file. Each run gives the records of
# fixture/records.expected, in that order.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HB="$(bash "$ROOT/userland/nonos_erlang/host.sh" "${1:-$ROOT/target/erlang-host}")"
E="$(HOST="${1:-$ROOT/target/erlang-host}" bash "$ROOT/userland/nonos_elixir/build.sh" "${2:-$ROOT/target/nonos_elixir}")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_elixir suite check: $*" >&2; exit 1; }
W="$WORK/elixir-test"
mkdir -p "$W/suite"
cp -R "$HERE/fixture/lib" "$HERE/fixture/files.txt" "$W/"
"$HB/bin/erlc" -o "$W/suite" "$ROOT/userland/nonos_erlang/suite/erlang_test_sink.erl"
"$HB/bin/erl" -noshell -elixir_root "$E/lib" -pa "$E/lib/elixir/ebin" -s elixir start_cli -extra \
	+elixirc --warnings-as-errors -o "$W/suite" "$HERE"/*.ex > "$WORK/elixirc.log" 2>&1 < /dev/null ||
	{ cat "$WORK/elixirc.log" >&2; fail "the runner does not compile"; }
# One run of the runner as runner.c starts it, its records after a line
# that names the run; the status of the emulator after them.
run() { # NAME ARGS...
	local name="$1" status=0; shift
	echo "== $name"
	(cd "$W" && ELIXIR_TEST_ROOT="$WORK" ELIXIR_TEST_LIMIT=10 "$HB/bin/erl" -noshell -noinput -elixir_root "$E/lib" \
		-pa "$E/lib/elixir/ebin" -pa "$W/suite" -run elixir_test main "$@" < /dev/null 2> /dev/null) \
		> "$WORK/out" || status=$?
	grep -E '^(RUN|PASS|FAIL|SKIP|TIMEOUT|CRASH|BATCH|SUMMARY|elixir-test:) ' "$WORK/out" || true
	echo "status $status"
}
{
	run first
	run resume resume
	run timeout resume
	run again resume
	run from 4
	run past 8
	ELIXIR_TEST_BATCH=0 run batch
	run usage 9
} > "$WORK/records"
diff "$HERE/fixture/records.expected" "$WORK/records" ||
	fail "the records are not fixture/records.expected"
echo "nonos_elixir suite check: $(grep -c '^== ' "$WORK/records") runs, the records of fixture/records.expected"
