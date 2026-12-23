#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of tokio-test held to its records, on the build machine:
#   bash userland/nonos_tokio/check.sh [OUT]
# runner-fixture (tests/fixture/cases.rs of the package) runs a first time,
# which a failed assertion ends after its FAIL record; resumes past an
# ignored test, a test that must panic and one that ends the process, which
# the next resume records as a CRASH; a panic on another thread; the
# summary, and the summary again; a start from a test, one past the last,
# a batch of no time, and two resumes from a place file that is not one,
# which start from the first test. Each run gives fixture/records.expected.
# Then tokio-test runs to its summary, resumed as a boot resumes it, and
# gives tokio-test.expected, the Linux reference.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:-$(mktemp -d)}"
BIN="$(bash "$HERE/host.sh" "$OUT")"
fail() { echo "nonos_tokio check: $*" >&2; exit 1; }
W="$OUT/root"
rm -rf "$W"
mkdir -p "$W"
run() { # PROGRAM NAME ARGS...
	local program="$1" name="$2"
	shift 2
	local status=0
	echo "== $name"
	{ (cd "$W" && TOKIO_TEST_ROOT="$W" "$BIN/$program" "$@" < /dev/null 2> /dev/null) || status=$?; } 2> /dev/null
	echo "status $status"
}
{
	run runner-fixture first
	run runner-fixture resume resume
	run runner-fixture resume resume
	run runner-fixture resume resume
	run runner-fixture again resume
	run runner-fixture from 5
	run runner-fixture past 7
	TOKIO_TEST_BATCH=0 run runner-fixture batch
	rm -f "$W/tokio-test.done"
	echo "3 x 0 0 0 0" > "$W/tokio-test.at"
	TOKIO_TEST_BATCH=0 run runner-fixture "bad state" resume
	echo "3 n 0 0 0 0 9" > "$W/tokio-test.at"
	TOKIO_TEST_BATCH=0 run runner-fixture "extra word" resume
} > "$OUT/records"
diff "$HERE/fixture/records.expected" "$OUT/records" || fail "the records are not fixture/records.expected"
rm -f "$W"/tokio-test.*
: > "$OUT/tokio-test.log"
for _ in $(seq 1 40); do
	(cd "$W" && TOKIO_TEST_ROOT="$W" timeout 300 "$BIN/tokio-test" resume < /dev/null >> "$OUT/tokio-test.log" 2> /dev/null) 2> /dev/null || true
	grep -q '^SUMMARY total' "$OUT/tokio-test.log" && break
done
diff "$HERE/tokio-test.expected" "$OUT/tokio-test.log" || fail "the tokio run is not tokio-test.expected"
echo "nonos_tokio check: the fixture records and $(tail -n 1 "$OUT/tokio-test.log")"
