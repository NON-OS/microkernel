#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# runner.c around a fake table of three tests, the middle one flagged as
# filling memory (T_FILLS): the first run must stop its batch after that test
# with the next one marked, and a resume must run the last and give the
# summary. Then the same with the stop taken back out, which must fail: a
# test that passes either way proves nothing.
#
#     test/fake/runner_fills.sh WORKDIR
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
work="$1"
mkdir -p "$work"
CC="${CC:-gcc}"

cat > "$work/table.c" <<'C'
#include <stdlib.h>
static int ok(int c, char **v) { (void)c; (void)v; return 0; }
/* It fills, and it is on the known list, so it fails as the list says. */
static int fills(int c, char **v) { (void)c; (void)v; return malloc(64) != 0; }
const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[] = {
	{ "first", ok, 0 }, { "filler", fills, 2 }, { "last", ok, 0 }, { 0, 0, 0 } };
const char *t_skips[][2] = { { 0, 0 } };
const char *t_known[][2] = { { "filler", "a reason" }, { 0, 0 } };
volatile int t_status;
C

check() { # RUNNER.C LABEL
	local dir="$work/$2"
	mkdir -p "$dir"
	cp "$1" "$dir/runner.c"
	cp "$here"/runner_*.h "$dir/"
	"$CC" -O1 -D_GNU_SOURCE -DAT_FILE="\"$dir/at\"" -DDONE_FILE="\"$dir/done\"" \
		"$dir/runner.c" "$work/table.c" -o "$dir/runner" -lpthread
	rm -f "$dir/at" "$dir/done"
	"$dir/runner" resume > "$dir/out1.log" 2>&1 || return 1
	"$dir/runner" resume > "$dir/out2.log" 2>&1 || return 1
	grep -q '^BATCH stops after 1 filler' "$dir/out1.log" && grep -q '^KNOWN filler: a reason' "$dir/out1.log" &&
		! grep -q '^RUN 2 last' "$dir/out1.log" &&
		[ "$(grep -c '^RUN' "$dir/out2.log")" = 1 ] && grep -q '^RUN 2 last' "$dir/out2.log" &&
		grep -q '^SUMMARY total 3 pass 2 fail 0 known 1 crash 0 timeout 0' "$dir/out2.log"
}

fails=0
if check "$here/runner.c" as-is; then
	echo "PASS runner_fills: the batch ends after a filler, the resume finishes"
else
	echo "FAIL runner_fills"; cat "$work/as-is/out1.log" "$work/as-is/out2.log" 2>/dev/null; fails=1
fi
sed '/if (i + 1 < n && ((t_table\[i\].flags & T_FILLS) || lost_standard_streams())) {/,/^\t\t}$/d' "$here/runner.c" > "$work/reverted.c"
if cmp -s "$here/runner.c" "$work/reverted.c"; then
	echo "STALE runner_fills: the revert no longer applies"; fails=1
elif check "$work/reverted.c" reverted; then
	echo "NOT CAUGHT runner_fills: passes with the batch stop taken out"; fails=1
else
	echo "CAUGHT runner_fills: fails with the batch stop taken out"
fi
exit "$fails"
