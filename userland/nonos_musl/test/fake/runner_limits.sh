#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# runner.c around a fake table of three tests, the middle one setting the
# limit of open files to 42 for both its values, as rlimit-open-files of
# libc-test does, and flagged by build-libc-test.sh as one that keeps what it
# takes: it must read 42 back for both, its batch must stop after it, and the
# last test, run by the resume in a fresh process, must find the hard limit
# the runner started with. Then the same with the soft-limit-only setrlimit
# the runner had before, which must fail: that one let the case read the old
# hard limit back.
#
#     test/fake/runner_limits.sh WORKDIR
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
work="$1"
mkdir -p "$work"
CC="${CC:-gcc}"

cat > "$work/table.c" <<'C'
#include <sys/resource.h>
int t_setrlimit(int r, const struct rlimit *rl);
static int ok(int c, char **v) { (void)c; (void)v; return 0; }
static int limits(int c, char **v)
{
	(void)c; (void)v;
	struct rlimit rl = { 42, 42 };
	if (t_setrlimit(RLIMIT_NOFILE, &rl) || getrlimit(RLIMIT_NOFILE, &rl)) return 1;
	return rl.rlim_cur != 42 || rl.rlim_max != 42;
}
static int fresh(int c, char **v)
{
	(void)c; (void)v;
	struct rlimit rl;
	return getrlimit(RLIMIT_NOFILE, &rl) || rl.rlim_max == 42;
}
const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[] = {
	{ "first", ok, 0 }, { "limits", limits, 2 }, { "fresh", fresh, 0 }, { 0, 0, 0 } };
const char *t_skips[][2] = { { 0, 0 } };
const char *t_known[][2] = { { 0, 0 } };
volatile int t_status;
C

check() { # RUNNER_SESSION.H LABEL
	local dir="$work/$2"
	mkdir -p "$dir"
	cp "$here/runner.c" "$here"/runner_*.h "$dir/"
	cp "$1" "$dir/runner_session.h"
	"$CC" -O1 -D_GNU_SOURCE -DAT_FILE="\"$dir/at\"" -DDONE_FILE="\"$dir/done\"" \
		"$dir/runner.c" "$work/table.c" -o "$dir/runner" -lpthread
	rm -f "$dir/at" "$dir/done"
	"$dir/runner" resume > "$dir/out1.log" 2>&1 || return 1
	"$dir/runner" resume > "$dir/out2.log" 2>&1 || return 1
	grep -q '^PASS limits' "$dir/out1.log" && grep -q '^BATCH stops after 1 limits' "$dir/out1.log" &&
		grep -q '^PASS fresh' "$dir/out2.log" &&
		grep -q '^SUMMARY total 3 pass 3 fail 0' "$dir/out2.log"
}

fails=0
# build-libc-test.sh flags a case that sets a limit as one that keeps it.
if ! grep -q 'grep -q "setrlimit" "$src" && flags=$((flags | 2))' "$here/build-libc-test.sh"; then
	echo "FAIL runner_limits: build-libc-test.sh no longer ends the batch of a case that sets a limit"; fails=1
fi
if check "$here/runner_session.h" as-is; then
	echo "PASS runner_limits: a case gets both limits, and the next starts with the runner ones"
else
	echo "FAIL runner_limits"; cat "$work/as-is/out1.log" "$work/as-is/out2.log" 2>/dev/null; fails=1
fi
sed 's|^\treturn setrlimit(r, rl);$|\tstruct rlimit cur;\n\tif (getrlimit(r, \&cur)) return -1;\n\tcur.rlim_cur = rl->rlim_cur;\n\treturn setrlimit(r, \&cur);|' \
	"$here/runner_session.h" > "$work/reverted.h"
if cmp -s "$here/runner_session.h" "$work/reverted.h"; then
	echo "STALE runner_limits: the revert no longer applies"; fails=1
elif check "$work/reverted.h" reverted; then
	echo "NOT CAUGHT runner_limits: passes with the soft limit alone set"; fails=1
else
	echo "CAUGHT runner_limits: fails with the soft limit alone set"
fi
exit "$fails"
