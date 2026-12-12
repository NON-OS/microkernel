#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of php-test: the runner and the cases of the NONOS
# program, linked in the build of userland/nonos_php/host.sh (the same
# release over the stock musl the NONOS C library is made from) and run on
# this host, round after round until the summary:
#   bash userland/nonos_php/suite/host.sh [HOST_BUILD] > userland/nonos_php/test/php-test.expected
# HOST_BUILD defaults to target/nonos_php-host/build. The records (SKIP,
# PASS, FAIL, CRASH, SUMMARY; no RUN or BATCH) go to the standard output;
# how each round went, to the standard error. With PHP_TEST_PROBE=1 each
# round runs under the call probe of userland/nonos_lua/test/probe.sh, held
# to the calls the NONOS C library has a case for: a prediction of a booted
# run, never a reference; a call left without a case fails it, and the
# refusals met are said on the standard error.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HOST="$(cd "${1:-$ROOT/target/nonos_php-host/build}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_php suite host: $*" >&2; exit 1; }
[ -x "$HOST/sapi/cli/php" ] && [ -f "$HOST/.nonos-built" ] || fail "$HOST is not a build of userland/nonos_php/host.sh"
TREE="$(cd "$ROOT/tools" && python3 -m nonos_php "$ROOT/target/php" --cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
(cd "$ROOT/tools" && python3 -m nonos_php.pack "$WORK/php-test.pack" --tree "$TREE" --suite "$HERE") >&2
make -C "$HOST" -f Makefile -f "$HERE/php-test.mk" PHP_TEST_DIR="$WORK" "$WORK/php-test" > "$WORK/make.log" 2>&1 ||
	{ tail -n 20 "$WORK/make.log" >&2; fail "php-test did not link"; }
mkdir "$WORK/place"
export LANG=C PHP_TEST_ROOT="$WORK/place"
: > "$WORK/log"
how=0
probe=()
[ "${PHP_TEST_PROBE:-0}" != 1 ] || probe=(bash "$ROOT/userland/nonos_lua/test/probe.sh" "$WORK/probe")
mkdir "$WORK/probe"
: > "$WORK/unanswered"
: > "$WORK/refused"
for round in $(seq 1 40); do
	echo "nonos_php suite host: round $round, php-test $how" >&2
	"${probe[@]}" "$WORK/php-test" $how >> "$WORK/log" 2> "$WORK/err" || true
	if [ ${#probe[@]} != 0 ]; then
		cat "$WORK/probe/unanswered" >> "$WORK/unanswered"
		awk '{print $1, $2}' "$WORK/probe/refused" >> "$WORK/refused"
	fi
	[ ! -e "$WORK/place/php-test.done" ] || break
	how=resume
done
[ -e "$WORK/place/php-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
[ ! -s "$WORK/unanswered" ] || fail "calls the NONOS C library does not answer: $(sort -u "$WORK/unanswered" | paste -sd';')"
[ ${#probe[@]} = 0 ] || echo "nonos_php suite host: refused under the probe: $(sort -u "$WORK/refused" | paste -sd,)" >&2
grep -E '^(SKIP|PASS|FAIL|CRASH|SUMMARY) ' "$WORK/log"
