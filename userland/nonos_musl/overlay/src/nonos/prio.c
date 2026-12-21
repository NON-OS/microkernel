/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * getpriority and setpriority. The NONOS scheduler keeps no nice value, so
 * every process runs at the nice value 0 Linux starts one at: getpriority
 * of this process, its group (whose id is its pid) or its user (1000)
 * answers 0, as the kernel does, as 20 less the nice value. setpriority to
 * 0 changes nothing and succeeds; a higher priority is EACCES, as for a
 * user without CAP_SYS_NICE, and a lower one EPERM, as the scheduler has
 * nothing to lower. Anyone else is ESRCH, an unknown which EINVAL.
 */
#include <errno.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include "nonos.h"

static long priority(int set, int which, unsigned long who, int prio)
{
	unsigned long self;
	switch (which) {
	case PRIO_PROCESS: case PRIO_PGRP: self = __nonos_pid; break;
	case PRIO_USER: self = 1000; break;
	default: return -EINVAL;
	}
	if (who && (unsigned)who != self) return -ESRCH;
	if (!set) return 20;
	return prio < 0 ? -EACCES : prio > 0 ? -EPERM : 0;
}

hidden long __nonos_prio_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)d; (void)e; (void)f;
	*handled = n == SYS_getpriority || n == SYS_setpriority;
	return *handled ? priority(n == SYS_setpriority, a, b, c) : -ENOSYS;
}
