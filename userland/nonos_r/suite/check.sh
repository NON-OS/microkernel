#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner of r-test on its fixture, on the build machine:
#   bash userland/nonos_r/suite/check.sh [nonos_r-out] HOST-CC
# OUT (default target/nonos_r) is the build of build.sh; HOST-CC is the
# host-cc of userland/nonos_lua/test/host-musl.sh, over the stock musl.
# runner.c, embed.c and end.c of this directory and dynload.c of
# userland/nonos_r, compiled now, are linked with the objects of NONOS in
# OUT/R-nonos, that musl and test/refuse.c (every start refused, as on
# NONOS). The fixture (fixture/cases.txt and fixture/tests) is packed and
# run one process a case, r-test then r-test resume, as the steps file
# runs it, with OUT/R-nonos as R_HOME: a pass, a FAIL with the first
# differing line, a difference under the note rule, an R error (status 1),
# a skip line, q() in the middle of a file (its own verdict, the next file
# run), a shared object not linked refused and a linked package found, a
# case that ends the process (CRASH on resume), an R2 line and the
# SUMMARY. The records, BATCH lines left out, must be
# fixture/records.expected; a start past the end is refused with status 2.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
R1="$(cd "$HERE/.." && pwd)"
ROOT="$(cd "$R1/../.." && pwd)"
[ "$#" -eq 2 ] || { echo "usage: check.sh nonos_r-out HOST-CC" >&2; exit 2; }
OUT="$(cd "$1" && pwd)"
HCC="$2"
RB="$OUT/R-nonos"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
fail() { echo "nonos_r check: $*" >&2; exit 1; }
bash "$R1/test/first_diff_check.sh" || fail "a first difference not named"
[ -f "$RB/r-test.link" ] || fail "no $RB/r-test.link: run build.sh first"
[ -f "${NONOS_RT:-}" ] || fail "NONOS_RT must name the builtins archive"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# dynload.c as it is now, in a copy of libR.a.
read -r -a cflags < <(sed -n 's/^CFLAGS = //p' "$RB/Makeconf")
"$MUSL/nonos-cc" -I"$RB/src/include" -DHAVE_CONFIG_H "${cflags[@]}" -c "$R1/dynload.c" -o "$WORK/dynload.o" ||
	fail "dynload.c did not compile"
cp "$RB/lib/libR.a" "$WORK/libR.a"
llvm-ar r "$WORK/libR.a" "$WORK/dynload.o"
mapfile -t link < <(grep -vx -- -lm "$RB/r-test.link")
INC=(-I"$HERE" -I"$ROOT/userland/nonos_perl/suite" -I"$ROOT/userland/nonos_ruby/suite" -I"$RB/include")
"$HCC" -std=gnu11 -O2 -D_GNU_SOURCE "${INC[@]}" -o "$WORK/r-test" "$HERE/runner.c" "$HERE/embed.c" \
	"$HERE/end.c" "${link[@]/#$RB\/lib\/libR.a/$WORK/libR.a}" "$R1/test/refuse.c" "$NONOS_RT" ||
	fail "r-test over the stock musl did not link"
(cd "$ROOT/tools" && python3 -m nonos_r.pack "$WORK/fixture.pack" --tree "$HERE/fixture" \
	--cases "$HERE/fixture/cases.txt") > /dev/null || fail "the fixture did not pack"

mkdir -p "$WORK/root"
one() { # ARG...: one process of r-test, its records appended to WORK/log
	(cd "$WORK/root" && env -u LANG -u LC_ALL -u LANGUAGE R_TEST_ROOT="$WORK/root" \
		R_TEST_PACK="$WORK/fixture.pack" R_TEST_HOME="$RB" timeout 600 "$WORK/r-test" "$@") >> "$WORK/log" 2>&1
}
one || true
for _ in $(seq 1 20); do
	grep -q '^SUMMARY' "$WORK/log" && break
	one resume || true
done
grep -E '^(RUN|PASS|FAIL|CRASH|SKIP|SUMMARY) ' "$WORK/log" > "$WORK/records" || true
diff -u "$HERE/fixture/records.expected" "$WORK/records" > "$WORK/diff" ||
	{ cat "$WORK/diff" >&2; fail "the records of the fixture are not fixture/records.expected"; }
status=0
one 99 || status=$?
[ "$status" -eq 2 ] && tail -n 1 "$WORK/log" | grep -q '^r-test: usage' ||
	fail "a start past the end was not refused with status 2 (status $status)"
echo "nonos_r check: the fixture gives fixture/records.expected, $(tail -n 1 "$WORK/records");" \
	"a start past the end is refused"
