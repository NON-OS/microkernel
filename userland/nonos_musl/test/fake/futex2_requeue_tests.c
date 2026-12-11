/*
 * futex_requeue (futex2), through __nonos_syscall as a program reaches it
 * (sys.c dispatch): the checks Linux makes on its two entries and counts,
 * the value compared, and a waiter on the first word that it ends.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/syscall.h>
#include "fake.h"
#include "futex2_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

struct waitv { uint64_t val, uaddr; uint32_t flags, reserved; };

static int word, other;

static long frequeue(struct waitv *v, long flags, long nr_wake, long nr_requeue)
{
	return __nonos_syscall(SYS_futex_requeue, (long)v, flags, nr_wake, nr_requeue, 0, 0);
}

int futex2_requeue_checks(void)
{
	struct waitv v[2] = { { 0, (uintptr_t)&word, U32, 0 }, { 0, (uintptr_t)&other, U32, 0 } };
	word = 3;
	CHECK(frequeue(v, 1, 1, 0) == -EINVAL, "flags not 0");
	CHECK(frequeue(0, 0, 1, 0) == -EINVAL, "no entries");
	v[1].flags = 0;
	CHECK(frequeue(v, 0, 1, 0) == -EINVAL, "a second word of another size");
	v[1].flags = U32;
	v[0].reserved = 1;
	CHECK(frequeue(v, 0, 1, 0) == -EINVAL, "a reserved field set");
	v[0].reserved = 0;
	v[1].uaddr += 1;
	CHECK(frequeue(v, 0, 1, 0) == -EINVAL, "an unaligned second word");
	v[1].uaddr -= 1;
	v[0].val = 1UL << 32;
	CHECK(frequeue(v, 0, 1, 0) == -EINVAL, "a value wider than the word");
	v[0].val = 0;
	CHECK(frequeue(v, 0, -1, 0) == -EINVAL, "a negative wake count");
	CHECK(frequeue(v, 0, 1, -1) == -EINVAL, "a negative requeue count");
	CHECK(frequeue(v, 0, 1, 0) == -EAGAIN, "a value that differs");
	v[0].val = 3;
	long r = frequeue(v, 0, 0, 0);
	CHECK(r == 0, "nothing asked, %ld answered", r);
	return 0;
}

int futex2_requeue_wakes(void)
{
	pthread_t t;
	futex2_start_waiter(&t);
	struct waitv v[2] = { { 0, (uintptr_t)&futex2_word, U32 | PRIV, 0 }, { 0, (uintptr_t)&other, U32, 0 } };
	long r = frequeue(v, 0, 1, 1);
	pthread_join(t, 0);
	CHECK(r >= 0 && r <= 2, "the requeue answered %ld", r);
	CHECK(futex2_woke == 0, "the waiter ended with %ld", futex2_woke);
	return 0;
}

int futex2_requeue_capped(void)
{
	/* Nothing asked: the waiter is woken all the same (a spurious wake), and
	 * the count answered stays within what was asked. */
	pthread_t t;
	futex2_start_waiter(&t);
	struct waitv v[2] = { { 0, (uintptr_t)&futex2_word, U32, 0 }, { 0, (uintptr_t)&other, U32, 0 } };
	long r = frequeue(v, 0, 0, 0);
	pthread_join(t, 0);
	CHECK(r == 0, "nothing asked, %ld answered", r);
	return 0;
}
