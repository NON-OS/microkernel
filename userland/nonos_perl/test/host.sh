#!/usr/bin/env bash
# The chosen files of the Perl test suite on this Linux host, plain and
# under the call probe; test/run.sh calls it:
#   userland/nonos_perl/test/host.sh HOST_BUILD WORK KEPT
# HOST_BUILD is the build of host.sh, the same release over the stock musl
# the NONOS C library is made from. Each file of t/ named in records/ (one
# list for each of op/, re/ and uni/; README.md says which files are left
# out and why) runs from t/ as `./perl -I../lib FILE`, plain, the
# reference, and again under the call probe of
# userland/nonos_lua/test/probe.sh, held to the calls the NONOS C library
# has a case for and to its refusals. A file gives one record:
# `PASS FILE PLAN` when perl ends with 0 and every test of the plan is ok
# (a test with the todo directive, "# todo" in any case with its '#' not
# escaped as "\#", counts as ok, as TAP says), else
# `FAIL FILE ok N of PLAN exit CODE`. Both runs must give the records of
# records/, leave no call without a case and meet only the
# refusals of refused.expected. fork, system, qx, open -| and exec must
# fail with ENOSYS under the probe, as on NONOS. The outputs and one
# summary line go to KEPT.
set -euo pipefail
B="$(cd "$1" && pwd)" WORK="$2" KEPT="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
PROBE="$HERE/../../nonos_lua/test/probe.sh"
fail() { echo "nonos_perl test: $*" >&2; exit 1; }
[ -x "$B/perl" ] && [ -L "$B/t/perl" ] || fail "$B is not a build of host.sh"

record() { # FILE OUT CODE
	local plan ok bad
	plan="$(sed -n 's/^1\.\.\([0-9]*\).*/\1/p' "$2" | tail -n 1)"
	ok="$(grep -cE '^ok [0-9]+|^not ok [0-9]+.*[^\\]# [Tt][Oo][Dd][Oo]' "$2" || true)"
	bad="$(grep -E '^not ok [0-9]+' "$2" | grep -vcE '[^\\]# [Tt][Oo][Dd][Oo]' || true)"
	if [ "$3" = 0 ] && [ -n "$plan" ] && [ "$ok" = "$plan" ] && [ "$bad" = 0 ]; then
		echo "PASS $1 $plan"
	else
		echo "FAIL $1 ok $ok of ${plan:-none} exit $3"
	fi
}
run() { # MODE PREFIX...: every case, each with its output kept
	local mode="$1" name out code
	shift
	mkdir -p "$KEPT/$mode"
	awk '{print $2}' "$WORK/expected" | while read -r name; do
		out="$KEPT/$mode/${name//\//_}"
		code=0
		(cd "$B/t" && timeout 600 "$@" ./perl -I../lib "$name" < /dev/null > "$out" 2> "$out.err") || code=$?
		record "$name" "$out" "$code"
		if [ "$mode" = probe ]; then
			cat "$WORK/probe/unanswered" >> "$WORK/unanswered"
			awk '{print $1, $2}' "$WORK/probe/refused" >> "$WORK/refused"
		fi
	done > "$KEPT/records-$mode"
}

mkdir -p "$WORK/probe"
cat "$HERE"/records/*.expected > "$WORK/expected"
: > "$WORK/unanswered"
: > "$WORK/refused"
run plain
run probe bash "$PROBE" "$WORK/probe"
sort -u "$WORK/unanswered" > "$KEPT/unanswered"
sort -u "$WORK/refused" > "$KEPT/refused"
for mode in plain probe; do
	diff -u "$WORK/expected" "$KEPT/records-$mode" || fail "the records $mode are not the recorded ones"
done
[ ! -s "$KEPT/unanswered" ] || fail "calls the NONOS C library does not answer: $(paste -sd';' "$KEPT/unanswered")"
diff -u "$HERE/refused.expected" "$KEPT/refused" || fail "the refusals under the probe are not the recorded ones"

# What a Perl program meets on NONOS when it starts another: no fork and
# no execve. fork, system, qx, open with -| and exec each fail, with $!
# ENOSYS.
errno='print $! == ENOSYS ? "ENOSYS" : "errno $!", "\n";'
bash "$PROBE" "$WORK/probe" "$B/perl" -I"$B/lib" -MPOSIX=ENOSYS \
	-e "my \$p = fork; if (defined \$p) { exit 0 if !\$p; print qq(forked\n) } else { $errno }" \
	-e "system(q(true)) == -1 or print qq(system ran\n); $errno" \
	-e "defined(my \$o = qx(true)) and print qq(qx ran\n); $errno" \
	-e "open(my \$f, q(-|), q(true)) and print qq(open ran\n); $errno" \
	-e "exec(q(true)) or 1; $errno" > "$KEPT/fork"
printf 'ENOSYS\n%.0s' 1 2 3 4 5 | diff -u - "$KEPT/fork" ||
	fail "fork, system, qx, open -| and exec under the probe: $(paste -sd' ' "$KEPT/fork")"

cases="$(wc -l < "$WORK/expected")"
echo "$cases files of t/, plain and probed: $(grep -c '^PASS' "$WORK/expected") PASS," \
	"$(awk '$1 == "PASS" {n += $3} END {print n}' "$WORK/expected") tests;" \
	"no call without a case; refused under the probe: $(paste -sd, "$KEPT/refused" | sed 's/,/, /g');" \
	"fork, system, qx, open -| and exec: ENOSYS" > "$KEPT/summary"
