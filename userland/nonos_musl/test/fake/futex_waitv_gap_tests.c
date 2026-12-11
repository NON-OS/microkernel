/*
 * futex_waitv and a wake that lands in the gap between its last look at
 * the words and its sleep (fake_before_futex_wait), where a lost wake
 * would hide: a futex wake there ends the wait at once; the wake a thread
 * exit makes of its clear-tid word, which counts in the word and tells
 * nobody, ends it within a slice (two seconds here, run.sh); and such a
 * wake is answered rather than a time that ran out with it.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include "fake.h"
#include "futex_waitv_tests.h"

unsigned *__nonos_wake_slot(volatile int *uaddr);

static int words[2];
static long woken;

static void wake_second(void)
{
	words[1] = 1;
	woken = fwake(&words[1], 1);
}

/* What __nonos_exit_thread does (__nonos_clone_raw.s): clear the word,
 * count the wake, wake the count. */
static void exit_wakes_second(void)
{
	unsigned *count = __nonos_wake_slot(&words[1]);
	words[1] = 0;
	__atomic_fetch_add(count, 1, __ATOMIC_SEQ_CST);
	__nonos_trap(MK_FUTEX_WAKE, (long)count, 0, 0, 0, 0, 0);
}

static long wait_with(void (*gap)(void), int second, struct timespec *at, long *took)
{
	struct waitv v[2] = { ENTRY(&words[0], 0, U32), ENTRY(&words[1], second, U32) };
	words[0] = 0;
	words[1] = second;
	fake_before_futex_wait = gap;
	long t0 = mono_ms(), r = fwaitv(v, 2, 0, at, CLOCK_MONOTONIC);
	*took = mono_ms() - t0;
	return r;
}

int futex_waitv_gap_wake(void)
{
	long took, r = wait_with(wake_second, 0, 0, &took);
	CHECK(r == 1, "the wait answered %ld, not the second word", r);
	CHECK(woken == 1, "the wake counted %ld waiters", woken);
	CHECK(took < 1000, "the wake in the gap was seen after %ld ms: lost until the slice", took);
	return 0;
}

int futex_waitv_exit_wake(void)
{
	struct timespec at = in_ms(CLOCK_MONOTONIC, 6000);
	long took, r = wait_with(exit_wakes_second, 77, &at, &took);
	CHECK(r == 1, "the wait answered %ld, not the second word", r);
	CHECK(took < 4000, "the exit wake was seen after %ld ms, not within a slice", took);
	return 0;
}

int futex_waitv_wake_at_deadline(void)
{
	struct timespec at = in_ms(CLOCK_MONOTONIC, 60);
	long took, r = wait_with(exit_wakes_second, 77, &at, &took);
	CHECK(r == 1, "the wait answered %ld, not the word woken as its time ran out", r);
	return 0;
}
