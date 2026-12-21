/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The real-time signals other threads sent each thread of the table and it
 * has not yet delivered (adr/0007-thread-signals-realtime.md). The bit of a
 * signal in the incoming word of threads.c only says to look here: each
 * count here is one delivery, so a send the target takes late is delivered
 * once, not twice and not lost.
 */
#include <errno.h>
#include "nonos.h"
#include "threads.h"

static unsigned char queued[THREADS_MAX][RT_COUNT];

/* Under the lock of threads.c, as the send that calls it ORs in its bit. */
hidden long __nonos_rt_queue(int i, int sig)
{
	unsigned char *n = &queued[i][sig - RT_FIRST];
	if (__atomic_load_n(n, __ATOMIC_RELAXED) >= RT_QUEUE_MAX) return -EAGAIN;
	__atomic_fetch_add(n, 1, __ATOMIC_RELEASE);
	return 0;
}

/* One of sig taken for delivery: 2 when more are queued, 1 when it was the
 * last, 0 when none was left. Only the thread of entry i takes. */
hidden int __nonos_rt_dequeue(int i, int sig)
{
	unsigned char *n = &queued[i][sig - RT_FIRST];
	unsigned char seen = __atomic_load_n(n, __ATOMIC_ACQUIRE);
	while (seen && !__atomic_compare_exchange_n(n, &seen, seen - 1, 0, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE))
		;
	return seen > 1 ? 2 : seen;
}

/* Under the lock, as __clone reserves entry i for a new thread. */
hidden void __nonos_rt_clear(int i)
{
	for (int k = 0; k < RT_COUNT; k++) __atomic_store_n(&queued[i][k], 0, __ATOMIC_RELAXED);
}
