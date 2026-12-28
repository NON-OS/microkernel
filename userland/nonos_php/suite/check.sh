#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of php-test held to fixture/ on the build machine: the runner
# linked in the build of userland/nonos_php/host.sh with the pack of the
# fixture tests in place of the suite, then run as a booted run would run
# it:
#   bash userland/nonos_php/suite/check.sh [HOST_BUILD]
# Each verdict (EXPECT, EXPECTF, EXPECTREGEX, a failure, a skip of SKIPIF
# and one of the list, INI settings, CLEAN, a fatal error, exit with its
# shutdown function, output on STDOUT and STDERR, a shebang line, output
# over the limit, a pattern that matches only a part); the first script
# of the process, a SKIPIF, leaving the descriptors of the C library open
# for the FILE after it; a case that closes its descriptors and changes
# directory, environment and mask followed by one that starts clean, in a
# new engine, on an empty input, not that of the runner; a case that ends
# the process (the hard memory limit) resumed as a CRASH; the summary, the
# exit code and the done mark; a start from a case, a batch stop, refused
# starts, a case that cannot be set up and output no memory can hold.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HOST="$(cd "${1:-$ROOT/target/nonos_php-host/build}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_php suite check: $*" >&2; exit 1; }
FIX="$HERE/fixture"
(cd "$ROOT/tools" && python3 -m nonos_php.pack "$WORK/php-test.pack" --tree "$FIX" --suite "$FIX") > /dev/null
make -C "$HOST" -f Makefile -f "$HERE/php-test.mk" PHP_TEST_DIR="$WORK" "$WORK/php-test" > "$WORK/make.log" 2>&1 ||
	{ tail -n 20 "$WORK/make.log" >&2; fail "php-test did not link"; }
umask 022
export LANG=C
# Input of the runner no case may read.
echo "the input of the runner" > "$WORK/input"
run() { # ROOT EXPECTED-CODE ARGS...: the records of one run in $WORK/out
	local root="$1" want="$2" code=0
	shift 2
	(cd "$WORK" && PHP_TEST_ROOT="$root" ./php-test "$@" > "$WORK/out" 2> "$WORK/err" < "$WORK/input") || code=$?
	[ "$code" = "$want" ] || fail "php-test $* ended $code, not $want: $(tail -n 3 "$WORK/out" | paste -sd'|')"
}
has() { grep -qxF "$1" "$WORK/out" || fail "no line '$1' in: $(grep -v '^$' "$WORK/out" | paste -sd'|')"; }
hasnt() { ! grep -q "$1" "$WORK/out" || fail "a line '$1' in: $(grep -v '^$' "$WORK/out" | paste -sd'|')"; }
T=Zend/tests

mkdir "$WORK/a"
run "$WORK/a" 137
for c in a_pass b_expectf c_regex f_ini g_clean h_fatal i_exit j_stdout k_starts_clean m_shebang; do has "PASS $T/$c"; done
has "FAIL $T/d_fail (the output differs from EXPECT at line 1)"
has "FAIL $T/l_big (its output passed 8388608 bytes)"
has "FAIL $T/o_partial (the output does not match EXPECTF or EXPECTREGEX)"
has "SKIP $T/e_skipif: not on this machine"
has "SKIP $T/n_exec: starts another process"
has "RUN 14 $T/y_crash"
hasnt "SUMMARY"
for f in g_clean.tmp g_clean.php g_clean.skip.php g_clean.clean.php a_pass.php a_pass.skip.php; do
	[ ! -e "$WORK/a/php-test/$T/$f" ] || fail "$T/$f is left after its case"
done
# The cases stay in memory (held.h): written out, the 6936 of the suite
# pass the names the vfs lets one client create, and the unpack is ENOSPC.
[ -z "$(find "$WORK/a/php-test" -name '*.case')" ] || fail "a case was written out"
[ -f "$WORK/a/php-test/cases.txt" ] || fail "the files beside the cases were not written"
run "$WORK/a" 1 resume
has "CRASH $T/y_crash (it ended the process or was stopped)"
has "PASS $T/z_after"
has "SUMMARY total 17 pass 11 fail 3 crash 1 timeout 0 skip 2"
hasnt "SKIP $T/n_exec"
[ -e "$WORK/a/php-test.done" ] || fail "no done mark after the summary"
run "$WORK/a" 0 resume
has "SUMMARY total 17 pass 11 fail 3 crash 1 timeout 0 skip 2"
run "$WORK/a" 0 15
has "RUN 15 $T/z_after"
hasnt "RUN 14"
has "SUMMARY total 17 pass 1 fail 0 crash 0 timeout 0 skip 1"

mkdir "$WORK/b"
PHP_TEST_BATCH=0 run "$WORK/b" 0
has "BATCH stops before 1 $T/b_expectf: run php-test resume"
PHP_TEST_BATCH=0 run "$WORK/b" 0 resume
has "PASS $T/b_expectf"
hasnt "a_pass"

for bad in 17 -1 x "1 2"; do
	# shellcheck disable=SC2086
	run "$WORK/b" 2 $bad
	has "php-test: usage: php-test [resume | N], N from 0 to 16"
done
mkdir -p "$WORK/c/php-test.at"
run "$WORK/c" 2
grep -q "^php-test: the place file .* is not writable" "$WORK/out" || fail "a place file not writable was taken"
mkdir -p "$WORK/d/php-test/php-test.out"
run "$WORK/d" 1 15
grep -q "^FAIL $T/z_after (cannot run: " "$WORK/out" || fail "a case not set up was not a failure"
# Output no memory holds fails with the reason, never read as a pass or a
# skip, nor a SKIPIF so read taken as no skip: the address space limit
# falls a MiB at a time until the 8 MiB the output of the SKIPIF of l_big
# (case 11) needs no longer fits. Lower limits end the engine itself.
mkdir "$WORK/e"
lost="FAIL $T/l_big (cannot run: the output of $T/l_big.skip.php not set up or read back: Out of memory)"
for mib in $(seq 64 -1 4); do
	(ulimit -v $((mib << 10)) && cd "$WORK" && PHP_TEST_ROOT="$WORK/e" PHP_TEST_BATCH=0 ./php-test 11 \
		> "$WORK/out" 2> "$WORK/err" < "$WORK/input") 2> /dev/null || true
	! grep -qxF "$lost" "$WORK/out" || break
done
has "$lost"
echo "nonos_php suite check: every check held"
