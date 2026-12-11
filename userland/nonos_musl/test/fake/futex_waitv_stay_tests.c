/*
 * What a futex_waitv waiter leaves alone and leaves behind. A wake that
 * ends another waiter moves the count every waiter sleeps on: a waiter it
 * was not for looks once and sleeps again, on the count as it is now, and
 * does not spin. And an asynchronous cancel that finds a thread in the
 * call does not take it out, which would leave it counted as a watcher of
 * its words for good: the cancel is deferred for the call, the wait ends
 * with EINTR, and the cancel is acted on once the call is over.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include "fake.h"
#include "sys_include/pthread_impl.h"
#include "futex_waitv_tests.h"

unsigned *__nonos_wake_slot(volatile int *uaddr);
void __nonos_thread_started(uint32_t, uint32_t);

static int words[2];
static long results[2], testcancels, async_after;

/* pthread_testcancel as futex_waitv.c calls it (sys_include/pthread_impl.h). */
void fake_testcancel(void) { __atomic_fetch_add(&testcancels, 1, __ATOMIC_SEQ_CST); }

static void *wait_on(void *p)
{
	long i = (long)p;
	struct waitv v[1] = { ENTRY(&words[i], 0, U32) };
	results[i] = fwaitv(v, 1, 0, 0, 0);
	return 0;
}

static void pause_ms(long ms)
{
	nanosleep(&(struct timespec){ 0, ms * 1000000 }, 0);
}

int futex_waitv_other_wake(void)
{
	pthread_t t[2];
	CHECK(__nonos_wake_slot(&words[0]) != __nonos_wake_slot(&words[1]), "the two words share a wake count");
	pthread_create(&t[0], 0, wait_on, (void *)0);
	pthread_create(&t[1], 0, wait_on, (void *)1);
	while (__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) < 2) sched_yield();
	pause_ms(30);
	CHECK(fwake(&words[1], 1) == 1, "the wake of the second word found no waiter");
	pthread_join(t[1], 0);
	pause_ms(50);
	long before = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST);
	pause_ms(200);
	long calls = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) - before;
	CHECK(fwake(&words[0], 1) == 1, "the first waiter did not stay");
	pthread_join(t[0], 0);
	/* It may still be on its way back to sleep, one call; a spin makes
	 * thousands. */
	CHECK(calls < 50, "the waiter a wake was not for made %ld wait calls in 200 ms: it spins", calls);
	CHECK(results[0] == 0 && results[1] == 0, "the waits answered %ld and %ld", results[0], results[1]);
	return 0;
}

/* What a cancel does to a thread the kernel redirect finds in the call
 * (__nonos_cancel_redirected): it ends the thread there when its
 * cancellation is asynchronous, and returns it where it was otherwise.
 * Then the wake of its wait that the cancel makes. */
static void cancelled_in_call(void)
{
	fake_self()->cancel = 1;
	if (fake_self()->cancelasync) pthread_exit(PTHREAD_CANCELED);
	fwake(&words[0], 1);
}

static void *async_waiter(void *p)
{
	struct fake_pthread *me = fake_self();
	me->tid = (int)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	__nonos_thread_started(me->tid, 0);
	me->cancelasync = 1;
	fake_before_futex_wait = cancelled_in_call;
	wait_on(p);
	async_after = me->cancelasync;
	return 0;
}

int futex_waitv_async_cancel(void)
{
	pthread_t t;
	fake_threads_alive = 1;
	__nonos_pid = 100;
	results[0] = -99;
	pthread_create(&t, 0, async_waiter, (void *)0);
	pthread_join(t, 0);
	CHECK(results[0] == -EINTR, "the cancelled wait answered %ld, not EINTR: the thread left the call", results[0]);
	CHECK(fwake(&words[0], 1) == 0, "the cancelled thread is still counted as a watcher");
	CHECK(async_after == 1, "the cancel type after the call is %ld, not asynchronous", async_after);
	CHECK(testcancels == 1, "the deferred cancel was looked for %ld times after the call", testcancels);
	return 0;
}
