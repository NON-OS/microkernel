/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * futex_wake, futex_wait and futex_requeue (futex2) over the futex of
 * sys.c, with the checks Linux makes in the order it makes them. Only
 * 32-bit words are served, as on a kernel with no other futex2 size and no
 * NUMA futexes. futex_waitv is futex_waitv.c.
 */
#include <errno.h>
#include <limits.h>
#include <time.h>
#include "futex.h"
#include "nonos.h"
#include "futex2.h"

/* futex_wake (futex2): only 32-bit words, a mask that fits the word and is
 * not empty, an aligned word, as Linux checks them. Every waiter here waits
 * with all mask bits set (__nonos_do_futex refuses another WAIT_BITSET
 * mask), so a non-empty mask wakes any of them. FUTEX2_NUMA is refused, as
 * on a kernel before NUMA futexes. */
hidden long __nonos_futex2_wake(volatile int *uaddr, unsigned long mask, int nr, unsigned flags)
{
	if (flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) return -EINVAL;
	if ((flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (flags & FUTEX2_NUMA)) return -EINVAL;
	if (mask >> 32 || !mask || ((uintptr_t)uaddr & 3)) return -EINVAL;
	return nr <= 0 ? 0 : __nonos_futex_wake(uaddr, nr);
}

/* futex_wait (futex2): the futex_wake checks, a value and mask that fit
 * the word, and an absolute time on CLOCK_MONOTONIC or CLOCK_REALTIME, in
 * Linux order; then the FUTEX_WAIT_BITSET wait of sys.c. A waiter here is
 * woken by any wake of its word, whatever its mask: a spurious return,
 * which a futex wait allows. */
hidden long __nonos_futex2_wait(volatile int *uaddr, unsigned long val, unsigned long mask,
                                unsigned flags, const struct timespec *at, long clockid)
{
	if (flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) return -EINVAL;
	if ((flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (flags & FUTEX2_NUMA)) return -EINVAL;
	if (val >> 32 || mask >> 32) return -EINVAL;
	if (at && clockid != CLOCK_REALTIME && clockid != CLOCK_MONOTONIC) return -EINVAL;
	if (at && (at->tv_sec < 0 || at->tv_nsec < 0 || at->tv_nsec >= 1000000000)) return -EINVAL;
	if (!mask || ((uintptr_t)uaddr & 3)) return -EINVAL;
	int op = FUTEX_WAIT_BITSET | (at && clockid == CLOCK_REALTIME ? FUTEX_CLOCK_REALTIME : 0);
	return __nonos_do_futex(uaddr, op, (int)val, at, 0, -1);
}

/* futex_requeue (futex2): two futex_waitv entries, the word and the one to
 * move waiters onto, each a 32-bit word with no reserved bits, and flags 0.
 * The value is compared as FUTEX_CMP_REQUEUE does, then every waiter on the
 * word is woken, as that op is made in sys.c; the count answered is at most
 * nr_wake + nr_requeue. */
hidden long __nonos_futex2_requeue(const struct nonos_waitv *v, unsigned flags, int nr_wake, int nr_requeue)
{
	if (flags || !v) return -EINVAL;
	for (int i = 0; i < 2; i++) {
		if ((v[i].flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) || v[i].reserved) return -EINVAL;
		if ((v[i].flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (v[i].flags & FUTEX2_NUMA)) return -EINVAL;
		if (v[i].val >> 32 || (v[i].uaddr & 3)) return -EINVAL;
	}
	if (nr_wake < 0 || nr_requeue < 0) return -EINVAL;
	volatile int *word = (volatile int *)(uintptr_t)v[0].uaddr;
	if ((uint32_t)*word != (uint32_t)v[0].val) return -EAGAIN;
	long r = __nonos_futex_wake(word, INT_MAX), most = (long)nr_wake + nr_requeue;
	return r < most ? r : most;
}
