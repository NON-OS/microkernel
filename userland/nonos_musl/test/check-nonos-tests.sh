#!/usr/bin/env bash
# Check the tests of NONOS itself (nonos/): the build lists them first, the
# main stack test as one the runner calls on the main thread and the thread
# test as one it gives the worker; each passes against the C library of this
# host; the main stack test fails, without writing out of range, on the
# answer the NONOS C library gave before its fix: one page in its data; and
# the thread name test fails on the refusal it gave for another thread.
#   check-nonos-tests.sh <libc-test checkout>
# The build uses LIBC_TEST_CC as build-libc-test.sh does; CC builds the host
# programs.
set -euo pipefail

src="$(cd "${1:?name the pinned libc-test source directory}" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

bash "$here/build-libc-test.sh" "$src" "$out/build" > "$out/build.log"
printf 'nonos/main_stack t_nonos_main_stack 0\nnonos/thread_stack t_nonos_thread_stack 1\n' > "$out/first"
head -n 2 "$out/build/tests.txt" | cmp - "$out/first"

host() {
	"${CC:-cc}" -O1 -std=c99 -D_GNU_SOURCE -I"$src/src/common" "$@" "$src/src/common/print.c" -pthread
}
for t in main_stack thread_stack; do
	host "$here/nonos/$t.c" -o "$out/$t"
	"$out/$t" > "$out/$t.log"
	grep -q "^nonos/$t: [0-9]* frames written" "$out/$t.log"
done

# One page, as the library answered; pthread_attr_setstack refuses a size that
# small, so the stand-in answers pthread_attr_getstack too.
cat > "$out/stale.c" <<'STALE'
#include <pthread.h>
#include <stdint.h>
static char data[8 << 10];
int stale_getattr(pthread_t t, pthread_attr_t *a) { (void)t; return pthread_attr_init(a); }
int stale_getstack(const pthread_attr_t *a, void **low, size_t *size)
{
	(void)a;
	*low = (void *)(((uintptr_t)data + 4095) & ~(uintptr_t)4095);
	*size = 4096;
	return 0;
}
STALE
host -Dpthread_getattr_np=stale_getattr -Dpthread_attr_getstack=stale_getstack \
	"$here/nonos/main_stack.c" "$out/stale.c" -o "$out/stale"
if "$out/stale" > "$out/stale.log"; then
	echo "nonos/main_stack passed on a stack range in data" >&2
	exit 1
fi
grep -q "is not inside the reported stack" "$out/stale.log"
if grep -q "frames written" "$out/stale.log"; then
	echo "nonos/main_stack wrote below a range it should have refused" >&2
	exit 1
fi
# thread_title passes here, and fails on the answer the NONOS C library gave
# before the name moved into struct pthread: ENOENT for another thread, from
# the /proc/self/task file that NONOS does not have.
host "$here/nonos/thread_title.c" -o "$out/thread_title"
"$out/thread_title"
cat > "$out/noproc.c" <<'NOPROC'
#include <errno.h>
#include <pthread.h>
int noproc_set(pthread_t t, const char *n) { (void)t; (void)n; return ENOENT; }
int noproc_get(pthread_t t, char *n, size_t l) { (void)t; (void)n; (void)l; return ENOENT; }
NOPROC
host -Dpthread_setname_np=noproc_set -Dpthread_getname_np=noproc_get \
	"$here/nonos/thread_title.c" "$out/noproc.c" -o "$out/noproc"
if "$out/noproc" > "$out/noproc.log" 2>&1; then
	echo "nonos/thread_title passed with no name for another thread" >&2
	exit 1
fi
grep -q "pthread_getname_np of the thread failed with 2" "$out/noproc.log"
echo "nonos tests: listed first, 3 pass on this host, the stale answers caught"
