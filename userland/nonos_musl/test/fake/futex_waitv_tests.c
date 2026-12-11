/*
 * futex_waitv, through __nonos_syscall as a program reaches it (sys.c
 * dispatch, futex_waitv.c): each refusal Linux makes, in the order Linux
 * makes it, and an absolute time on either clock, never answered before
 * it. Every refused call carries a time gone by, so a check taken out
 * answers at once.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include "fake.h"
#include "futex_waitv_tests.h"

static int a, b;
static struct timespec past = { 0, 0 };

static long two(struct waitv *v, long flags, struct timespec *at, long clk)
{
	return fwaitv(v, 2, flags, at, clk);
}

static int entry_checks(void)
{
	struct waitv v[2] = { ENTRY(&a, 5, U32), ENTRY(&b, 6, U32 | PRIV) }, was = v[1];
	v[1].flags = U32 | 8;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "an unknown flag in an entry");
	v[1] = was; v[1].reserved = 1;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "a reserved field set");
	v[1] = was; v[1].flags = 0;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "an 8-bit word");
	v[1] = was; v[1].flags = U32 | 4;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "a NUMA word");
	v[1] = was; v[1].val = 1UL << 32;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "a value wider than the word");
	/* The words are looked at after every entry: alignment of all of them,
	 * then each word in turn, then the time. */
	v[1] = was; v[1].uaddr += 1; v[0].val = 7;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "an unaligned word after one that differs");
	v[1] = was; v[1].uaddr = 0; v[0].val = 5;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EFAULT, "no word");
	v[1] = was; v[1].val = 9;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -EAGAIN, "a value that differs, before the time");
	v[1] = was;
	CHECK(two(v, 0, &past, CLOCK_MONOTONIC) == -ETIMEDOUT, "a time gone by");
	return 0;
}

int futex_waitv_checks(void)
{
	static struct waitv many[129];
	struct waitv v[2] = { ENTRY(&a, 5, U32), ENTRY(&b, 6, U32 | PRIV) };
	struct timespec bad = { 0, 1000000000 }, before = { -1, 0 };
	a = 5; b = 6;
	for (int i = 0; i < 129; i++) many[i] = v[0];
	CHECK(two(v, 1, &past, CLOCK_MONOTONIC) == -EINVAL, "flags not 0");
	CHECK(fwaitv(many, 129, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "129 entries");
	CHECK(fwaitv(many, 128, 0, &past, CLOCK_MONOTONIC) == -ETIMEDOUT, "128 entries are served");
	CHECK(fwaitv(v, 0, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "no entry");
	CHECK(fwaitv(0, 2, 0, &past, CLOCK_MONOTONIC) == -EINVAL, "no entries given");
	CHECK(two(v, 0, &past, CLOCK_BOOTTIME) == -EINVAL, "another clock");
	CHECK(two(v, 0, &bad, CLOCK_MONOTONIC) == -EINVAL, "a time out of range");
	CHECK(two(v, 0, &before, CLOCK_REALTIME) == -EINVAL, "a time before 0");
	if (entry_checks()) return 1;
	/* A call that ended watches no word: a wake finds nobody. */
	CHECK(fwake(&a, 1) == 0 && fwake(&b, 1) == 0, "a wake after the refusals found a waiter");
	return 0;
}

int futex_waitv_times(void)
{
	struct waitv v[2] = { ENTRY(&a, 5, U32), ENTRY(&b, 6, U32) };
	a = 5; b = 6;
	long t0 = mono_ms();
	struct timespec soon = in_ms(CLOCK_MONOTONIC, 60);
	CHECK(two(v, 0, &soon, CLOCK_MONOTONIC) == -ETIMEDOUT, "a monotonic time");
	CHECK(mono_ms() - t0 >= 60, "the monotonic wait slept %ld ms", mono_ms() - t0);
	t0 = mono_ms();
	soon = in_ms(CLOCK_REALTIME, 60);
	CHECK(two(v, 0, &soon, CLOCK_REALTIME) == -ETIMEDOUT, "a realtime time");
	CHECK(mono_ms() - t0 >= 59, "the realtime wait slept %ld ms", mono_ms() - t0);
	CHECK(mono_ms() - t0 < 1000, "the realtime wait slept %ld ms", mono_ms() - t0);
	/* The call the Zig std test futex2_waitv makes: three private words
	 * that hold their value and the monotonic time 2 ns, long gone by. */
	static int locks[3] = { 1, 1, 1 };
	struct waitv z[3] = { ENTRY(&locks[0], 1, U32 | PRIV), ENTRY(&locks[1], 1, U32 | PRIV), ENTRY(&locks[2], 1, U32 | PRIV) };
	struct timespec gone = { 0, 2 };
	CHECK(fwaitv(z, 3, 0, &gone, CLOCK_MONOTONIC) == -ETIMEDOUT, "three words and a time gone by");
	/* A realtime time further back than the monotonic clock is old is a
	 * time gone by, not a wait with no end. */
	CHECK(two(v, 0, &past, CLOCK_REALTIME) == -ETIMEDOUT, "a realtime time long gone by");
	/* A time within a millisecond is not answered before it: 20 waits to
	 * the last nanosecond of one, none of which ends early. */
	for (int i = 0; i < 20; i++) {
		struct timespec at = in_ms(CLOCK_MONOTONIC, 3), now;
		at.tv_nsec = at.tv_nsec / 1000000 * 1000000 + 999999;
		CHECK(two(v, 0, &at, CLOCK_MONOTONIC) == -ETIMEDOUT, "a time within a millisecond");
		clock_gettime(CLOCK_MONOTONIC, &now);
		CHECK(now.tv_sec > at.tv_sec || (now.tv_sec == at.tv_sec && now.tv_nsec >= at.tv_nsec),
		      "wait %d ended %ld ns before its time", i, (at.tv_sec - now.tv_sec) * 1000000000 + at.tv_nsec - now.tv_nsec);
	}
	return 0;
}
