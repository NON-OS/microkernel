#!/usr/bin/env bash
# The php of the build machine under the call probe; test/run.sh calls it:
#   userland/nonos_php/test/host.sh HOST_BUILD WORK KEPT
# HOST_BUILD is the build of ../host.sh, the same release over the stock
# musl the NONOS C library is made from, run under the call probe of
# userland/nonos_lua/test/probe.sh, held to the calls the NONOS C library
# has a case for and to its refusals:
# - exec, shell_exec, system, popen and proc_open each fail, as on NONOS,
#   where there is no fork and no clone of a process;
# - php-test (../suite/host.sh with PHP_TEST_PROBE=1) gives the records of
#   php-test.expected, leaves no call without a case and meets only the
#   refusals of refused.expected.
# The outputs and one summary line go to KEPT.
set -euo pipefail
B="$(cd "$1" && pwd)" WORK="$2" KEPT="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
PROBE="$HERE/../../nonos_lua/test/probe.sh"
fail() { echo "nonos_php test: $*" >&2; exit 1; }
[ -x "$B/sapi/cli/php" ] && [ -f "$B/.nonos-built" ] || fail "$B is not a build of host.sh"

mkdir -p "$WORK/probe"
bash "$PROBE" "$WORK/probe" "$B/sapi/cli/php" -n -d error_reporting=0 -r '
	echo exec("true", $o, $c) === false && $c === -1 ? "exec fails\n" : "exec ran\n";
	echo shell_exec("true") === false ? "shell_exec fails\n" : "shell_exec ran\n";
	echo system("true") === false ? "system fails\n" : "system ran\n";
	echo popen("true", "r") === false ? "popen fails\n" : "popen ran\n";
	echo proc_open(["true"], [], $p) === false ? "proc_open fails\n" : "proc_open ran\n";' > "$KEPT/spawn"
printf '%s fails\n' exec shell_exec system popen proc_open | diff -u - "$KEPT/spawn" ||
	fail "a program started under the probe: $(paste -sd' ' "$KEPT/spawn")"
[ ! -s "$WORK/probe/unanswered" ] || fail "calls with no case on the way: $(paste -sd';' "$WORK/probe/unanswered")"
spawn="$(awk '{print $1, $2}' "$WORK/probe/refused" | sort -u | paste -sd, | sed 's/,/, /g')"

PHP_TEST_PROBE=1 bash "$HERE/../suite/host.sh" "$B" > "$KEPT/php-test" 2> "$KEPT/php-test.err" ||
	{ tail -n 5 "$KEPT/php-test.err" >&2; fail "php-test under the probe did not end"; }
diff -u "$HERE/php-test.expected" "$KEPT/php-test" > "$KEPT/php-test.diff" ||
	fail "php-test under the probe is not php-test.expected: $KEPT/php-test.diff"
sed -n 's/^nonos_php suite host: refused under the probe: //p' "$KEPT/php-test.err" | tr ',' '\n' > "$KEPT/refused"
diff -u "$HERE/refused.expected" "$KEPT/refused" || fail "the refusals under the probe are not the recorded ones"

echo "php-test probed: $(tail -n 1 "$KEPT/php-test"), the records of php-test.expected;" \
	"no call without a case; refused: $(paste -sd, "$KEPT/refused" | sed 's/,/, /g');" \
	"exec, shell_exec, system, popen and proc_open fail (refused on the way: $spawn)" > "$KEPT/summary"
