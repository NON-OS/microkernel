#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of perl-test: the runner and the cases of the NONOS
# program, linked in the build of userland/nonos_perl/host.sh (the same
# release over the stock musl the NONOS C library is made from) and run on
# this host, with the files of that build tree carried, round after round
# until the summary:
#   bash userland/nonos_perl/suite/host.sh [HOST_BUILD] > userland/nonos_perl/test/perl-test.expected
# HOST_BUILD defaults to target/nonos_perl-host/build. The records (SKIP,
# PASS, FAIL, CRASH, SUMMARY; no RUN or BATCH) go to the standard output;
# how each round went, to the standard error. With PERL_TEST_PROBE=1 each
# round runs under the call probe of userland/nonos_lua/test/probe.sh, held
# to the calls the NONOS C library has a case for: a prediction of a booted
# run, never a reference; a call left without a case fails it, and the
# refusals met are said on the standard error.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HOST="$(cd "${1:-$ROOT/target/nonos_perl-host/build}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_perl suite host: $*" >&2; exit 1; }
[ -x "$HOST/perl" ] && [ -L "$HOST/t/perl" ] || fail "$HOST is not a build of userland/nonos_perl/host.sh"
(cd "$ROOT/tools" && python3 -m nonos_perl.pack "$WORK/perl-test.pack" --build "$HOST" --suite "$HERE") >&2
make -C "$HOST" -f makefile -f "$HERE/perl-test.mk" PERL_TEST_DIR="$WORK" "$WORK/perl-test" > "$WORK/make.log" 2>&1 ||
	{ tail -n 20 "$WORK/make.log" >&2; fail "perl-test did not link"; }
mkdir "$WORK/place"
export LANG=C PERL_TEST_ROOT="$WORK/place"
: > "$WORK/log"
how=0
probe=()
[ "${PERL_TEST_PROBE:-0}" != 1 ] || probe=(bash "$ROOT/userland/nonos_lua/test/probe.sh" "$WORK/probe")
mkdir "$WORK/probe"
: > "$WORK/unanswered"
: > "$WORK/refused"
for round in $(seq 1 40); do
	echo "nonos_perl suite host: round $round, perl-test $how" >&2
	"${probe[@]}" "$WORK/perl-test" $how >> "$WORK/log" 2> "$WORK/err" || true
	if [ ${#probe[@]} != 0 ]; then
		cat "$WORK/probe/unanswered" >> "$WORK/unanswered"
		awk '{print $1, $2}' "$WORK/probe/refused" >> "$WORK/refused"
	fi
	[ ! -e "$WORK/place/perl-test.done" ] || break
	how=resume
done
[ -e "$WORK/place/perl-test.done" ] || { tail -n 20 "$WORK/log" >&2; fail "no summary after $round rounds"; }
[ ! -s "$WORK/unanswered" ] || fail "calls the NONOS C library does not answer: $(sort -u "$WORK/unanswered" | paste -sd';')"
[ ${#probe[@]} = 0 ] || echo "nonos_perl suite host: refused under the probe: $(sort -u "$WORK/refused" | paste -sd,)" >&2
grep -E '^(SKIP|PASS|FAIL|CRASH|SUMMARY) ' "$WORK/log"
