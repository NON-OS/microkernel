#!/usr/bin/env bash
# ocaml-test on the build machine, plain and under the call probe;
# test/run.sh calls it:
#   userland/nonos_ocaml/test/host.sh OUT KEPT
# OUT is the x86_64 build of build.sh and suite/build.sh. ../suite/host.sh
# links the objects of ocaml-test with the stock musl and runs them:
# - plain, it gives the records of ocaml-test.expected, the Linux reference;
# - under the call probe of userland/nonos_lua/test/probe.sh, held to the
#   calls the NONOS C library has a case for, it leaves no call without a
#   case and meets only the refusals of refused.expected, and gives the
#   records of ocaml-test.expected but for the cases of threads.txt, which
#   fail with exit 2 there: they start a domain or a thread, which the
#   stock musl asks of Linux as the call clone, which the probe refuses as
#   the system-call table of the NONOS C library does (sys.c:730), while
#   pthread_create of the NONOS C library starts a thread with
#   MkThreadSpawn and never makes that call (overlay/src/thread/clone.c).
#   The probe cannot tell how those cases end on NONOS.
# The outputs and one summary line go to KEPT.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$(cd "$1" && pwd)" KEPT="$2"
fail() { echo "nonos_ocaml test: $*" >&2; exit 1; }

bash "$HERE/../suite/host.sh" "$OUT" > "$KEPT/ocaml-test" 2> "$KEPT/ocaml-test.err" ||
	{ tail -n 5 "$KEPT/ocaml-test.err" >&2; fail "ocaml-test did not end"; }
diff -u "$HERE/ocaml-test.expected" "$KEPT/ocaml-test" > "$KEPT/ocaml-test.diff" ||
	fail "ocaml-test is not ocaml-test.expected: $KEPT/ocaml-test.diff"

OCAML_TEST_PROBE=1 bash "$HERE/../suite/host.sh" "$OUT" > "$KEPT/probed" 2> "$KEPT/probed.err" ||
	{ tail -n 5 "$KEPT/probed.err" >&2; fail "ocaml-test under the probe did not end"; }
# The expected records with each case of threads.txt failing, and the
# summary counted again.
awk -v list="$HERE/threads.txt" '
	BEGIN { while ((getline n < list) > 0) if (n !~ /^#/ && n != "") t[n] = 1 }
	$1 == "PASS" && ($2 in t) { print "FAIL " $2 " (exit 2)"; moved++; next }
	$1 == "SUMMARY" { $5 -= moved; $7 += moved }
	{ print }' "$HERE/ocaml-test.expected" > "$KEPT/probed.expected"
diff -u "$KEPT/probed.expected" "$KEPT/probed" > "$KEPT/probed.diff" ||
	fail "ocaml-test under the probe is not ocaml-test.expected with threads.txt failing: $KEPT/probed.diff"
sed -n 's/^nonos_ocaml suite host: refused under the probe: //p' "$KEPT/probed.err" | tr ',' '\n' > "$KEPT/refused"
diff -u "$HERE/refused.expected" "$KEPT/refused" || fail "the refusals under the probe are not the recorded ones"

echo "ocaml-test: $(tail -n 1 "$KEPT/ocaml-test"); under the probe $(tail -n 1 "$KEPT/probed")," \
	"no call without a case, refused: $(paste -sd, "$KEPT/refused" | sed 's/,/, /g')" > "$KEPT/summary"
