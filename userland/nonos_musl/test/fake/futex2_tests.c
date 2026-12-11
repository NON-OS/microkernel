/*
 * futex_wait (futex2), through __nonos_syscall as a program reaches it
 * (sys.c dispatch), against the futex of the fake kernel: the checks Linux makes
 * and their order, a value that differs, an absolute time on either clock,
 * and a waiter that a futex_wake of its word ends.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <time.h>
#include "fake.h"
#include "futex2_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

int futex2_word;
long futex2_woke;

static long fwait(void *w, long val, long mask, long flags, struct timespec *at, long clk)
{
	return __nonos_syscall(SYS_futex_wait, (long)w, val, mask, flags, (long)at, clk);
}

static long mono_ms(void)
{
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

static struct timespec in_ms(clockid_t clk, long ms)
{
	struct timespec t;
	clock_gettime(clk, &t);
	t.tv_nsec += ms * 1000000;
	t.tv_sec += t.tv_nsec / 1000000000;
	t.tv_nsec %= 1000000000;
	return t;
}

int futex2_wait_checks(void)
{
	static int w;
	struct timespec past = { 0, 0 }, bad = { 0, 1000000000 };
	char *odd = (char *)&w + 1;
	w = 7;
	CHECK(fwait(&w, 7, 1, U32 | 8, 0, 0) == -EINVAL, "an unknown flag");
	CHECK(fwait(&w, 7, 1, 0, 0, 0) == -EINVAL, "an 8-bit word");
	CHECK(fwait(&w, 7, 1, U32 | 4, 0, 0) == -EINVAL, "a NUMA word");
	CHECK(fwait(&w, 1L << 32, 1, U32, 0, 0) == -EINVAL, "a value wider than the word");
	CHECK(fwait(&w, 7, 1L << 32, U32, 0, 0) == -EINVAL, "a mask wider than the word");
	CHECK(fwait(&w, 7, 1, U32, &past, CLOCK_BOOTTIME) == -EINVAL, "another clock");
	CHECK(fwait(&w, 7, 1, U32, &bad, CLOCK_MONOTONIC) == -EINVAL, "a time out of range");
	CHECK(fwait(&w, 7, 0, U32, 0, 0) == -EINVAL, "an empty mask");
	CHECK(fwait(odd, 7, 1, U32, 0, 0) == -EINVAL, "an unaligned word");
	CHECK(fwait(&w, 8, 1, U32 | PRIV, 0, 0) == -EAGAIN, "a value that differs");
	CHECK(fwait(&w, 7, 1, U32, &past, CLOCK_MONOTONIC) == -ETIMEDOUT, "a time gone by");
	long t0 = mono_ms();
	struct timespec soon = in_ms(CLOCK_MONOTONIC, 60);
	CHECK(fwait(&w, 7, 1, U32, &soon, CLOCK_MONOTONIC) == -ETIMEDOUT, "a monotonic time");
	soon = in_ms(CLOCK_REALTIME, 60);
	CHECK(fwait(&w, 7, 1, U32, &soon, CLOCK_REALTIME) == -ETIMEDOUT, "a realtime time");
	CHECK(mono_ms() - t0 >= 100, "the two timed waits slept %ld ms", mono_ms() - t0);
	return 0;
}

static void *waiter(void *p)
{
	(void)p;
	futex2_woke = fwait(&futex2_word, 0, 1, U32 | PRIV, 0, 0);
	return 0;
}

void futex2_start_waiter(pthread_t *t)
{
	futex2_word = 0;
	futex2_woke = 1;
	long before = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST);
	pthread_create(t, 0, waiter, 0);
	while (__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) == before) sched_yield();
}

int futex2_wait_woken(void)
{
	pthread_t t;
	futex2_start_waiter(&t);
	long r = __nonos_syscall(SYS_futex_wake, (long)&futex2_word, 1, 1, U32 | PRIV, 0, 0);
	pthread_join(t, 0);
	CHECK(r >= 0, "the wake answered %ld", r);
	CHECK(futex2_woke == 0, "the wait ended with %ld", futex2_woke);
	return 0;
}
