#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The perl-test runner checked on this Linux host, over the cases of
# fixture/ in place of the suite:
#   bash userland/nonos_perl/suite/check.sh [HOST_BUILD]
# HOST_BUILD is the build of userland/nonos_perl/host.sh (default
# target/nonos_perl-host/build), the same release over the stock musl;
# perl-test is linked in it as build.sh links the NONOS one. Held: each
# verdict (a pass, a todo, a failure, an escaped or unspaced todo that
# stays a failure, a short plan, no plan, a die, a die in a BEGIN block
# with its END block run, an exit status, a skip_all plan as a skip), the
# skip of the list, a case that cannot be set up as a failure, a case
# that closes its output, changes directory, environment and mask with the
# next one started clean and not reading the standard input of the runner,
# a case that ends the process
# resumed as a CRASH with the counts carried over, the summary, the done
# mark, a start from a given case, a batch stop, a refused start, a place
# file that cannot be written and a case list that is not readable
# refused.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HOST="$(cd "${1:-$ROOT/target/nonos_perl-host/build}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "perl-test runner check: $*" >&2; exit 1; }
link() {
	make -C "$HOST" -f makefile -f "$HERE/perl-test.mk" PERL_TEST_DIR="$WORK" "$WORK/perl-test" > "$WORK/make.log" 2>&1 ||
		{ tail -n 20 "$WORK/make.log" >&2; fail "perl-test did not link"; }
}
cp -R "$HERE/fixture" "$WORK/suite"
(cd "$ROOT/tools" && python3 -m nonos_perl.pack "$WORK/perl-test.pack" --build "$WORK/suite" --suite "$WORK/suite") > /dev/null
link
mkdir "$WORK/place"
export PERL_TEST_ROOT="$WORK/place"
unset PERL_TEST_LEFT PERL_TEST_BATCH
umask 022
run() { # LOG ARGS...: false when perl-test exits with other than 0
	local log="$1"; shift
	printf 'a line no case reads\n' | "$WORK/perl-test" "$@" > "$WORK/$log" 2>&1
}
has() { grep -qxF "$1" "$WORK/$2" || { cat "$WORK/$2" >&2; fail "$2 lacks: $1"; }; }
at() { [ "$(tr -s ' ' < "$WORK/place/perl-test.at")" = "$1" ] || fail "the place is $(cat "$WORK/place/perl-test.at"), not $1"; }

# The first run ends inside case 11, before any summary.
if run one; then fail "the run did not end at case 11"; fi
has "SKIP op/left.t: a file the list leaves out" one
has "PASS op/passes.t (2 tests)" one
has "PASS op/todo.t (2 tests)" one
has "FAIL op/fails.t (ok 2 of 5, exit 0, not ok 2 - two)" one
has "FAIL op/short.t (ok 2 of 3, exit 0)" one
has "FAIL op/noplan.t (ok 1 of no plan, exit 0)" one
has "FAIL op/dies.t (ok 1 of 1, exit 255)" one
has "FAIL op/begin.t (ok 1 of 1, exit 255)" one
has "FAIL op/exits.t (ok 1 of 1, exit 3)" one
has "SKIP op/skipall.t: no such thing here" one
has "PASS op/changes.t (1 tests)" one
has "PASS op/after.t (5 tests)" one
has "RUN 11 op/ends.t" one
! grep -q SUMMARY "$WORK/one" || fail "a summary before the end"
at " 11 r 4 6 0 1"
# after.t passes only if changes.t left nothing behind. The resume names
# the crash and gives the summary, the counts carried over.
if run two resume; then fail "a run with failures exited 0"; fi
has "CRASH op/ends.t (it ended the process or was stopped)" two
has "SUMMARY total 13 pass 4 fail 6 crash 1 timeout 0 skip 2" two
! grep -q "^SKIP op/left.t" "$WORK/two" || fail "a resume named the skips of the list again"
[ -e "$WORK/place/perl-test.done" ] || fail "no done mark"
run three resume || fail "a finished run resumed with an error"
has "SUMMARY total 13 pass 4 fail 6 crash 1 timeout 0 skip 2" three
# A done mark that keeps no summary, as one an older runner left, says the run is complete.
: > "$WORK/place/perl-test.done"
run threeb resume || fail "a finished run with an empty mark resumed with an error"
has "SUMMARY already complete in this boot" threeb
# A start from a given case runs from there; one past the last case runs
# none and gives the summary; one past that, or a word, is refused.
PERL_TEST_BATCH=0 run four 10 || fail "case 10 failed"
has "PASS op/after.t (5 tests)" four
has "BATCH stops before 11 op/ends.t: run perl-test resume" four
! grep -q "^RUN [0-9] " "$WORK/four" || fail "a start from 10 ran an earlier case"
run five 12 || fail "a start past the last case failed"
has "SUMMARY total 13 pass 0 fail 0 crash 0 timeout 0 skip 1" five
! grep -q "^RUN" "$WORK/five" || fail "a start past the last case ran one"
for bad in 13 -1 two "1 2"; do
	# shellcheck disable=SC2086
	if run six $bad; then fail "a start from '$bad' was taken"; fi
	has "perl-test: usage: perl-test [resume | N], N from 0 to 12" six
done
# A batch of 0 s stops after one case, at a case boundary, and the resume
# goes on from there; a new run clears the done mark of the last.
PERL_TEST_BATCH=0 run seven 0 || fail "a batch stop is not an error"
has "BATCH stops before 1 op/todo.t: run perl-test resume" seven
at " 1 n 1 0 0 0"
[ ! -e "$WORK/place/perl-test.done" ] || fail "a new run kept the done mark of the last"
# A case that cannot be set up (its output file is a directory) fails
# with the reason, never a skip, and the run exits with an error.
rm "$WORK/place/perl-test/perl-test.out"
mkdir "$WORK/place/perl-test/perl-test.out"
if run nine 11; then fail "a run whose case could not be set up exited 0"; fi
has "FAIL op/ends.t (cannot run: Is a directory)" nine
has "SUMMARY total 13 pass 0 fail 1 crash 0 timeout 0 skip 1" nine
rmdir "$WORK/place/perl-test/perl-test.out"
# A place file that cannot be written refuses the run before any case.
rm "$WORK/place/perl-test.at"
mkdir "$WORK/place/perl-test.at"
if run ten 0; then fail "a run with no place file was taken"; fi
has "perl-test: the place file $WORK/place/perl-test.at is not writable: Is a directory" ten
! grep -q "^RUN" "$WORK/ten" || fail "a run with no place file ran a case"
rmdir "$WORK/place/perl-test.at"
# A list with a line of no known kind, a case the pack does not carry or a
# word past the name refuses the run. The pack is made here, past the
# checks of pack.py, which refuses the second itself.
for bad in "walk op/passes.t" "run op/missing.t" "run op/passes.t now"; do
	printf 'run op/passes.t\n%s\n' "$bad" > "$WORK/cases.txt"
	(cd "$ROOT/tools" && python3 -c 'import sys; from nonos_ruby.pack import pack
open(sys.argv[1], "wb").write(pack([("cases.txt", sys.argv[2]), ("t/op/passes.t", sys.argv[3])]))' \
		"$WORK/perl-test.pack" "$WORK/cases.txt" "$WORK/suite/t/op/passes.t")
	link
	rm -rf "$WORK/place/perl-test"
	if run eight; then fail "taken: $bad"; fi
	has "perl-test: the carried case list is not readable" eight
done
echo "perl-test runner check: verdicts, a clean start after each case, crash resumed, summary, done mark, start, batch, a case not set up, no place and a bad list held"
