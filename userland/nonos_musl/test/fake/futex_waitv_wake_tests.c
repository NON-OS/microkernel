/*
 * futex_waitv waiters and what ends them, against the futex of the fake
 * kernel: a wake of any of the words, by either wake call, answered with
 * the index of the word and counted by the wake; two entries on one word
 * counted once; a time past what a ms count holds; and a cancel, which
 * ends the wait at once with EINTR. A slice is two seconds here (run.sh),
 * so an end within one second is a wake and not a slice.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <limits.h>
#include <linux/futex.h>
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include "fake.h"
#include "sys_include/pthread_impl.h"
#include "futex_waitv_tests.h"

void __nonos_thread_started(uint32_t, uint32_t);

static int words[3];
static struct waiter {
	struct waitv v[3];
	long nr, result;
	struct timespec *at;
	int named;                       /* a thread the library knows, to cancel */
	struct fake_pthread *self;
} w;

static void *waiter(void *p)
{
	(void)p;
	if (w.named) {
		struct fake_pthread *me = fake_self();
		me->tid = (int)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
		__nonos_thread_started(me->tid, 0);
		__atomic_store_n(&w.self, me, __ATOMIC_SEQ_CST);
	}
	w.result = fwaitv(w.v, w.nr, 0, w.at, CLOCK_REALTIME);
	return 0;
}

/* Start a waiter on nr entries, the second on the first word when same,
 * and return once it sleeps in the fake kernel: 30 ms after it went in. */
static void start(pthread_t *t, long nr, int same, struct timespec *at, int named)
{
	struct waitv v[3] = { ENTRY(&words[0], 0, U32), ENTRY(&words[same ? 0 : 1], 0, U32 | PRIV), ENTRY(&words[2], 0, U32) };
	words[0] = words[1] = words[2] = 0;
	w = (struct waiter){ { v[0], v[1], v[2] }, nr, -99, at, named, 0 };
	long before = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST);
	pthread_create(t, 0, waiter, 0);
	while (__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) == before) sched_yield();
	nanosleep(&(struct timespec){ 0, 30000000 }, 0);
}

int futex_waitv_woken(void)
{
	pthread_t t;
	start(&t, 3, 0, 0, 0);
	long t0 = mono_ms(), r = fwake(&words[1], 1);
	pthread_join(t, 0);
	CHECK(r == 1, "the wake of the second word answered %ld", r);
	CHECK(w.result == 1, "the wait answered %ld, not the second word", w.result);
	CHECK(mono_ms() - t0 < 1000, "woken after %ld ms: by its slice", mono_ms() - t0);
	CHECK(fwake(&words[1], 1) == 0, "a wake with no waiter left found one");
	start(&t, 3, 0, 0, 0);
	t0 = mono_ms();
	r = __nonos_syscall(SYS_futex, (long)&words[2], FUTEX_WAKE, 1, 0, 0, 0);
	pthread_join(t, 0);
	CHECK(r == 1 && w.result == 2, "a FUTEX_WAKE of the third word: %ld woken, the wait answered %ld", r, w.result);
	CHECK(mono_ms() - t0 < 1000, "woken after %ld ms: by its slice", mono_ms() - t0);
	return 0;
}

int futex_waitv_shared_count(void)
{
	/* Two entries on one word are one waiter, and a time no ms count
	 * holds is no time limit. */
	pthread_t t;
	struct timespec never = { LONG_MAX, 0 };
	start(&t, 2, 1, &never, 0);
	long t0 = mono_ms(), r = fwake(&words[0], 5);
	pthread_join(t, 0);
	CHECK(r == 1, "one waiter with two entries on the word: %ld woken", r);
	CHECK(w.result == 0, "the wait answered %ld, not the first entry", w.result);
	CHECK(mono_ms() - t0 < 1000, "woken after %ld ms: by its slice", mono_ms() - t0);
	return 0;
}

int futex_waitv_cancelled(void)
{
	/* pthread_cancel as musl makes it: the flag, then SIGCANCEL. */
	pthread_t t;
	fake_threads_alive = 1;
	__nonos_pid = 100;
	start(&t, 3, 0, 0, 1);
	struct fake_pthread *self = __atomic_load_n(&w.self, __ATOMIC_SEQ_CST);
	self->cancel = 1;
	__nonos_syscall(SYS_tkill, self->tid, SIGCANCEL, 0, 0, 0, 0);
	struct timespec until = in_ms(CLOCK_REALTIME, 1000);
	int ended = pthread_timedjoin_np(t, 0, &until) == 0;
	if (!ended) {
		fwake(&words[0], 1);
		pthread_join(t, 0);
	}
	CHECK(ended, "a cancelled wait went on: not woken by the cancel");
	CHECK(w.result == -EINTR, "it ended with %ld, not EINTR", w.result);
	CHECK(fwake(&words[0], 1) == 0, "a wake after the cancel found a waiter");
	return 0;
}
