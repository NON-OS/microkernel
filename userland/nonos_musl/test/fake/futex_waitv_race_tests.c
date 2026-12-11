/*
 * futex_waitv against a waker that does not wait for it: 400 rounds of a
 * thread that waits on two words and a waker that changes the second and
 * wakes it once, at once in the even rounds and as the waiter goes to
 * sleep in the odd ones. Each wait ends with the second word woken or
 * found changed, and no round takes a slice (two seconds here, run.sh),
 * as a round whose wake was lost would. The rounds show no loss where
 * they happen to land; the two orders that rule a loss out are each tested
 * with the wake put in its gap (futex_waitv_order_tests.c).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include "fake.h"
#include "futex_waitv_tests.h"

#define ROUNDS 400

static int words[2];
static long result;

static void *waiter(void *p)
{
	(void)p;
	struct waitv v[2] = { ENTRY(&words[0], 0, U32), ENTRY(&words[1], 0, U32) };
	result = fwaitv(v, 2, 0, 0, 0);
	return 0;
}

int futex_waitv_races(void)
{
	long slept = 0;
	for (int round = 0; round < ROUNDS; round++) {
		pthread_t t;
		__atomic_store_n(&words[1], 0, __ATOMIC_SEQ_CST);
		long before = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST), t0 = mono_ms();
		pthread_create(&t, 0, waiter, 0);
		if (round & 1)
			while (__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) == before) sched_yield();
		__atomic_store_n(&words[1], 1, __ATOMIC_SEQ_CST);
		fwake(&words[1], 1);
		pthread_join(t, 0);
		CHECK(result == 1 || result == -EAGAIN, "round %d: the wait answered %ld", round, result);
		CHECK(mono_ms() - t0 < 1000, "round %d took %ld ms: its wake was lost until the slice", round, mono_ms() - t0);
		slept += result == 1;
	}
	CHECK(slept >= ROUNDS / 4, "only %ld of %d waits were woken: the rounds prove little", slept, ROUNDS);
	return 0;
}
