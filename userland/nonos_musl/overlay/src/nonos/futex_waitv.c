/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * futex_waitv: a wait on up to 128 words at once, with the checks Linux
 * makes in the order it makes them. A waiter of sys.c sleeps on the wake
 * count of its word; one thread cannot sleep on several counts, so a
 * waiter here sleeps on one count of its own kind, waitv_gen, and says
 * which word counts it watches. A wake counts in its word (sys.c), then
 * looks for a watcher of that count and, finding one, counts in waitv_gen
 * and wakes it. No wake is lost: the waiter says it watches, reads the
 * counts and only then compares the words, and the wake counts before it
 * looks for a watcher, so the wake finds the watcher or the waiter finds
 * the count moved; and the kernel does not sleep on a waitv_gen that moved
 * since the waiter read it. A thread that ends wakes its clear-tid word
 * from registers alone and tells nobody here, so the counts are also read
 * every slice. Words that share a count share its wakes: a spurious return.
 */
#include <errno.h>
#include <limits.h>
#include <pthread.h>
#include <time.h>
#include "nonos.h"
#include "pthread_impl.h"
#include "futex2.h"

#define WAITV_MAX 128          /* FUTEX_WAITV_MAX */
#define WATCH_KEYS 256         /* the wake counts of sys.c, one key each */
static unsigned waitv_gen;
static unsigned watchers[WATCH_KEYS];

static unsigned *watch_of(const unsigned *slot)
{
	return &watchers[(uintptr_t)slot / sizeof *slot % WATCH_KEYS];
}

hidden long __nonos_waitv_woken(const unsigned *slot)
{
	unsigned n = __atomic_load_n(watch_of(slot), __ATOMIC_SEQ_CST);
	if (!n) return 0;
	__atomic_fetch_add(&waitv_gen, 1, __ATOMIC_SEQ_CST);
	__nonos_trap(MK_FUTEX_WAKE, (long)&waitv_gen, 0, 0, 0, 0, 0);
	return n;
}

/* Count the caller in (1) or out (-1) as a watcher of each count, once each. */
static void watch(unsigned **slot, unsigned nr, unsigned by)
{
	for (unsigned i = 0; i < nr; i++) {
		unsigned j = 0;
		while (j < i && slot[j] != slot[i]) j++;
		if (j == i) __atomic_fetch_add(watch_of(slot[i]), by, __ATOMIC_SEQ_CST);
	}
}

/* at on its clock as a monotonic ms deadline, rounded up; -1 for none. */
static long deadline_of(const struct timespec *at, long clockid)
{
	if (!at || at->tv_sec > LONG_MAX / 2000) return -1;
	long now = clockid == CLOCK_REALTIME ? __nonos_now_wall_ms() : __nonos_now_mono_ms();
	long ms = at->tv_sec * 1000 + (at->tv_nsec + 999999) / 1000000 - now;
	return __nonos_now_mono_ms() + (ms > 0 ? ms : 0);
}

/* Sleep until a count differs from what was seen: its index, -ETIMEDOUT at
 * deadline, -EINTR on a cancel. gen is read before each look at the counts. */
static long sleep_on(unsigned **slot, const unsigned *seen, unsigned nr, unsigned gen, long deadline)
{
	int last = 0;
	for (;;) {
		for (unsigned i = 0; i < nr; i++)
			if (__atomic_load_n(slot[i], __ATOMIC_SEQ_CST) != seen[i]) return i;
		if (last) return -ETIMEDOUT;
		long until = __nonos_now_mono_ms() + CANCEL_SLICE_MS;
		if (deadline >= 0 && deadline <= until) { until = deadline; last = 1; }
		long r = __nonos_futex_wait_until(&waitv_gen, gen, until, 1);
		if (r == -EINTR) return r;
		if (r != -ETIMEDOUT) last = 0;
		gen = __atomic_load_n(&waitv_gen, __ATOMIC_SEQ_CST);
	}
}

/* Each word in turn: EFAULT for no word, EAGAIN for another value. */
static long compare(const struct nonos_waitv *v, unsigned nr)
{
	for (unsigned i = 0; i < nr; i++) {
		const uint32_t *word = (const uint32_t *)(uintptr_t)v[i].uaddr;
		if (!word) return -EFAULT;
		if (__atomic_load_n(word, __ATOMIC_SEQ_CST) != (uint32_t)v[i].val) return -EAGAIN;
	}
	return 0;
}

hidden long __nonos_futex_waitv(const struct nonos_waitv *v, unsigned nr, unsigned flags,
                                const struct timespec *at, long clockid)
{
	unsigned *slot[WAITV_MAX], seen[WAITV_MAX];
	if (flags) return -EINVAL;
	if (!nr || nr > WAITV_MAX || !v) return -EINVAL;
	if (at && clockid != CLOCK_REALTIME && clockid != CLOCK_MONOTONIC) return -EINVAL;
	if (at && (at->tv_sec < 0 || at->tv_nsec < 0 || at->tv_nsec >= 1000000000)) return -EINVAL;
	for (unsigned i = 0; i < nr; i++) {
		if ((v[i].flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) || v[i].reserved) return -EINVAL;
		if ((v[i].flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (v[i].flags & FUTEX2_NUMA)) return -EINVAL;
		if (v[i].val >> 32) return -EINVAL;
	}
	for (unsigned i = 0; i < nr; i++) {
		if (v[i].uaddr & 3) return -EINVAL;
		slot[i] = __nonos_wake_slot((volatile int *)(uintptr_t)v[i].uaddr);
	}
	/* A watcher taken out of the call by an asynchronous cancel would stay
	 * counted for good: the cancel waits for the end of the call. */
	unsigned char async = __pthread_self()->cancelasync;
	__pthread_self()->cancelasync = 0;
	watch(slot, nr, 1);
	unsigned gen = __atomic_load_n(&waitv_gen, __ATOMIC_SEQ_CST);
	for (unsigned i = 0; i < nr; i++) seen[i] = __atomic_load_n(slot[i], __ATOMIC_SEQ_CST);
	long r = compare(v, nr);
	if (!r) r = sleep_on(slot, seen, nr, gen, deadline_of(at, clockid));
	watch(slot, nr, -1U);
	__pthread_self()->cancelasync = async;
	if (async) pthread_testcancel();
	return r;
}
