/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A condition wait that a signal ends, for the calls Linux interrupts: a
 * read or write of a pipe, and poll. A signal from another thread wakes no
 * condition here (adr/0007-thread-signals.md), so the wait looks every
 * slice for one that should end the call.
 */
#include <errno.h>
#include <pthread.h>
#include <time.h>
#include "nonos.h"
#include "fd.h"
#include "futex2.h"
#include "threads.h"

/* Wait on c, under m, for at most ms (-1: no limit): 0 once woken,
 * ETIMEDOUT at ms, or EINTR once a signal sent here should end the call.
 * restarts names a call SA_RESTART restarts, which a signal caught with
 * that flag does not end. */
hidden int __nonos_cond_wait_ms(pthread_cond_t *c, pthread_mutex_t *m, long ms, int restarts)
{
	long end = ms < 0 ? -1 : __nonos_now_mono_ms() + ms;
	for (;;) {
		if (restarts ? __nonos_signal_ends_call() : __nonos_signal_ends_wait()) return EINTR;
		long slice = CANCEL_SLICE_MS;
		if (end >= 0) {
			long left = end - __nonos_now_mono_ms();
			if (left <= 0) return ETIMEDOUT;
			if (left < slice) slice = left;
		}
		struct timespec until;
		clock_gettime(CLOCK_REALTIME, &until);
		until.tv_sec += slice / 1000;
		until.tv_nsec += slice % 1000 * 1000000;
		if (until.tv_nsec >= 1000000000) { until.tv_sec++; until.tv_nsec -= 1000000000; }
		if (__nonos_cond_wait(c, m, &until) != ETIMEDOUT) return 0;
	}
}
