/*
 * cancel_async.c against its own small fake kernel: the handler is set
 * once and only then are threads marked; a refused set leaves every
 * cancellation deferred and is not asked again; and a redirected thread
 * is cancelled only when its cancellation is enabled and asynchronous,
 * and otherwise returned to where it was.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sys_include/pthread_impl.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define RESUMED ((void *)0x5e5)

long __nonos_cancel_async(uint32_t tid);
_Noreturn void __nonos_cancel_redirected(uint32_t tid);

static long sets, marks, set_answer, mark_answer, handler;
static __thread struct fake_pthread me;
struct fake_pthread *fake_self(void) { return &me; }

long __nonos_trap(long n, long a, long b, long c, long d, long e, long f)
{
	(void)c; (void)d; (void)e; (void)f;
	if (n != MK_THREAD_REDIRECT) return -ENOSYS;
	if (a == 0) { sets++; handler = b; return set_answer; }
	if (a == 1) { marks++; return mark_answer; }
	pthread_exit(RESUMED);
}

_Noreturn void __nonos_exit_group(int code) { (void)code; pthread_exit(0); }

static void *redirected(void *flags)
{
	int f = (int)(intptr_t)flags;
	me.cancel = f & 1;
	me.canceldisable = (f >> 1) & 1;
	me.cancelasync = (f >> 2) & 1;
	__nonos_cancel_redirected(9);
}

static void *outcome(int flags)
{
	pthread_t t;
	void *got = 0;
	pthread_create(&t, 0, redirected, (void *)(intptr_t)flags);
	pthread_join(t, &got);
	return got;
}

int async_set_once_and_marks(void)
{
	CHECK(__nonos_cancel_async(7) == 0, "the first mark was refused");
	mark_answer = -EBUSY;
	CHECK(__nonos_cancel_async(7) == 0, "a thread already marked is not marked");
	CHECK(sets == 1, "the handler was set %ld times", sets);
	CHECK(handler == (long)__nonos_cancel_redirected, "the handler is not the library one");
	CHECK(marks == 2, "%ld marks, not two", marks);
	return 0;
}

int async_refused_stays_deferred(void)
{
	set_answer = -EPERM;
	CHECK(__nonos_cancel_async(7) == -EPERM, "a refused set did not say so");
	CHECK(__nonos_cancel_async(7) == -EPERM, "the second cancel was not refused");
	CHECK(sets == 1 && marks == 0, "%ld sets and %ld marks without the right", sets, marks);
	return 0;
}

int async_redirected_cancels(void)
{
	CHECK(outcome(1 | 4) == PTHREAD_CANCELED, "an async cancelled thread was not cancelled");
	return 0;
}

int async_redirected_resumes_others(void)
{
	CHECK(outcome(1) == RESUMED, "a deferred cancel was acted on at a tick");
	CHECK(outcome(1 | 2 | 4) == RESUMED, "a disabled cancel was acted on");
	CHECK(outcome(4) == RESUMED, "an uncancelled thread was ended");
	return 0;
}

static const struct { const char *name; int (*fn)(void); } tests[] = {
	{ "async_set_once_and_marks", async_set_once_and_marks },
	{ "async_refused_stays_deferred", async_refused_stays_deferred },
	{ "async_redirected_cancels", async_redirected_cancels },
	{ "async_redirected_resumes_others", async_redirected_resumes_others },
	{ 0, 0 },
};

int main(int argc, char **argv)
{
	for (int i = 0; tests[i].name; i++) {
		if (argc < 2 || strcmp(argv[1], tests[i].name)) continue;
		int r = tests[i].fn();
		printf("%s %s\n", r ? "FAIL" : "PASS", tests[i].name);
		return r;
	}
	return 2;
}
