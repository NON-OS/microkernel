#!/usr/bin/env bash
# The checks of this port, checked against what they must refuse and what
# they must read:
#   self.sh NONOS_MUSL_OUT ARCH WORK [PROBE_OUT]
# trap.c traps into the kernel by itself, so check-traps.sh has to refuse
# its object and check-elf.sh the program linked from it. probe-cases.awk
# has to read probe-cases.sample, a switch in the shape of the NONOS C
# library, as probe-cases.expected. With PROBE_OUT (probe-libc.sh made it,
# x86_64 only) probe_check.c is built on the probe C library and run on
# this host: its output has to be probe_check.expected, and stderr has to
# name fork as refused and acct as unanswered.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
MUSL="$1" ARCH="$2" WORK="$3" PROBE="${4:-}"
fail() { echo "nonos_node self test: $*" >&2; exit 1; }
mkdir -p "$WORK"

"$MUSL/nonos-cc" -c -O1 "$HERE/trap.c" -o "$WORK/trap.o"
"$MUSL/nonos-cc" "$WORK/trap.o" -o "$WORK/trap"
if bash "$HERE/../check-traps.sh" "$ARCH" "$WORK/trap.o" 2> "$WORK/trap-object.err"; then
	fail "check-traps.sh let an object that traps through"
fi
grep -q 'traps into the kernel itself in:.*main' "$WORK/trap-object.err" || fail "check-traps.sh did not name main"
if bash "$HERE/check-elf.sh" "$WORK/trap" "$MUSL" "$ARCH" > /dev/null 2> "$WORK/trap-program.err"; then
	fail "check-elf.sh let a program that traps through"
fi
grep -q 'traps outside the NONOS C library: main' "$WORK/trap-program.err" || fail "check-elf.sh did not name main"

awk -f "$HERE/probe-cases.awk" "$HERE/probe-cases.sample" | diff -u "$HERE/probe-cases.expected" - > "$WORK/cases.diff" ||
	fail "probe-cases.awk reads the sample otherwise ($WORK/cases.diff)"

checks=3
if [ -n "$PROBE" ]; then
	nr() { awk -v name="__NR_$1" '$1 == "#define" && $2 == name {print $3}' "$PROBE/sysroot/include/bits/syscall.h"; }
	"$PROBE/probe-cc" -O1 "$HERE/probe_check.c" -o "$WORK/probe_check"
	"$WORK/probe_check" > "$WORK/probe_check.out" 2> "$WORK/probe_check.err" || fail "probe_check did not run"
	diff -u "$HERE/probe_check.expected" "$WORK/probe_check.out" > "$WORK/probe_check.diff" ||
		fail "the probe C library answers otherwise ($WORK/probe_check.diff)"
	grep -qx "refused $(nr fork)" "$WORK/probe_check.err" || fail "the probe did not name fork as refused"
	grep -qx "unanswered $(nr acct)" "$WORK/probe_check.err" || fail "the probe did not name acct as unanswered"
	checks=6
fi
echo "$checks"
