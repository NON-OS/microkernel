/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The CPU clock of a thread. NONOS reads the CPU time of the calling thread
 * alone (nonos/cputime.c), so another thread is ESRCH, as for a pid that
 * does not exist (time/clock_getcpuclockid.c), refused before the id is made.
 */
#include <errno.h>
#include <pthread.h>
#include "../nonos/nonos.h"

int pthread_getcpuclockid(pthread_t t, clockid_t *clockid)
{
	if (!pthread_equal(t, pthread_self())) return ESRCH;
	long tid = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	*clockid = (-tid - 1) * 8U + 6;
	return 0;
}
