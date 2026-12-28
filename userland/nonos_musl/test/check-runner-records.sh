#!/usr/bin/env bash
# Keep genuine conformance records readable across testcase output and resume.
set -euo pipefail
ulimit -c 0

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cat > "$work/table.c" <<'CASE'
#include <errno.h>
#include <stdlib.h>
#include <unistd.h>

ssize_t record_test_write(int fd, const void *buf, size_t count)
{
	static int interrupted_once;
	if (!interrupted_once) {
		interrupted_once = 1;
		errno = EINTR;
		return -1;
	}
	if (getenv("FAIL_RECORD_WRITE")) {
		errno = EIO;
		return -1;
	}
	return write(fd, buf, count > 7 ? 7 : count);
}

static int fragment(int argc, char **argv)
{
	(void)argc; (void)argv;
	return write(STDOUT_FILENO, "fragment", 8) != 8;
}

static int interrupted(int argc, char **argv)
{
	(void)argc; (void)argv;
	if (write(STDOUT_FILENO, "before crash", 12) != 12) return 1;
	abort();
}

static int close_streams(int argc, char **argv)
{
	(void)argc; (void)argv;
	int failed = close(STDIN_FILENO);
	failed |= close(STDOUT_FILENO);
	failed |= close(STDERR_FILENO);
	return failed != 0;
}

static int after_resume(int argc, char **argv)
{
	(void)argc; (void)argv;
	return write(STDOUT_FILENO, "visible\n", 8) != 8;
}

const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[] = {
	{ "fragment", fragment, 0 }, { "interrupted", interrupted, 0 },
	{ "close-streams", close_streams, 0 }, { "after-resume", after_resume, 0 },
	{ 0, 0, 0 }
};
const char *t_skips[][2] = { { 0, 0 } };
const char *t_known[][2] = { { 0, 0 } };
volatile int t_status;
CASE

${CC:-cc} -O1 -D_GNU_SOURCE -D_DARWIN_C_SOURCE -DAT_FILE="\"$work/at\"" \
	-DDONE_FILE="\"$work/done\"" -Dwrite=record_test_write -c "$here/runner.c" -o "$work/runner.o"
${CC:-cc} -O1 "$work/runner.o" "$work/table.c" -lpthread -o "$work/runner"
code=0
"$work/runner" resume >> "$work/log" 2>&1 || code=$?
test "$code" -eq 134
"$work/runner" resume >> "$work/log" 2>&1
code=0
"$work/runner" resume >> "$work/log" 2>&1 || code=$?
test "$code" -eq 1

# A resume after the run finished says its summary again, as the run said it.
"$work/runner" resume > "$work/again" 2>&1
grep -qx 'SUMMARY total 4 pass 3 fail 0 known 0 crash 1 timeout 0 skip 0' "$work/again"
# A done mark from before it held the summary still says the run is complete.
: > "$work/done"
"$work/runner" resume > "$work/again-empty" 2>&1
grep -qx 'SUMMARY already complete in this boot' "$work/again-empty"

code=0
FAIL_RECORD_WRITE=1 "$work/runner" resume > "$work/output-error" 2>&1 || code=$?
test "$code" -eq 2
test ! -s "$work/output-error"

cat > "$work/expected" <<'VERDICTS'
PASS fragment
CRASH interrupted
PASS close-streams
PASS after-resume
SUMMARY total 4 pass 3 fail 0 known 0 crash 1 timeout 0 skip 0
VERDICTS
grep -E '^(PASS|FAIL|CRASH|TIMEOUT|SUMMARY) ' "$work/log" > "$work/verdicts"
cmp "$work/expected" "$work/verdicts"
PYTHONPATH="$root/tools" python3 -m nonos_libc_compare --suite libcxx-test "$work/log" "$work/log"
