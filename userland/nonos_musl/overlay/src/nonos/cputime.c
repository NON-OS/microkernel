/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * CPU time, as MkCpuTime reads it (src/syscall/microkernel/time/cpu_time.rs):
 * the nanoseconds the calling thread, or its whole process, has run on a
 * CPU, measured by the kernel at each switch. clock_gettime of the two CPU
 * clocks, and of the clocks clock_getcpuclockid and pthread_getcpuclockid
 * make for the caller itself, getrusage, and times answer from it, and
 * clock() of musl reads the process clock, so all of them agree.
 *
 * The kernel does not split user from system time, so all of it is user
 * time and ru_stime and tms_stime are 0. The time of children is not kept:
 * RUSAGE_CHILDREN and the child fields of times are 0. A refusal of the
 * kernel comes back as it is from times too, where Linux fails only with
 * EFAULT.
 */
#include <errno.h>
#include <string.h>
#include <time.h>
#include <sys/resource.h>
#include <sys/times.h>
#include "nonos.h"

/* The selectors of MkCpuTime (cpu_time_rule.rs). */
#define CPU_TIME_THREAD  0
#define CPU_TIME_PROCESS 1
#define NS_PER_S 1000000000L
/* What sysconf(_SC_CLK_TCK) of musl answers. */
#define TICKS_PER_S 100

/* A clock of clock_getcpuclockid (pid, 0 for the caller) or
 * pthread_getcpuclockid (tid, with bit 2): ~clk >> 3 is the id, and the low
 * bits 2 name the scheduler clock. Only the caller itself is kept. */
static long of_id(int clk)
{
	if (clk >= 0 || (clk & 3) != 2) return -EINVAL;
	unsigned long id = (unsigned)~clk >> 3;
	if (!(clk & 4)) return !id || id == __nonos_pid ? CPU_TIME_PROCESS : -EINVAL;
	unsigned long tid = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	return id == tid ? CPU_TIME_THREAD : -EINVAL;
}

/* What clock_getres answers for a clock clock_gettime answered. */
hidden long __nonos_clock_res(int clk)
{
	return clk < 0 || clk == CLOCK_PROCESS_CPUTIME_ID || clk == CLOCK_THREAD_CPUTIME_ID ? 1 : 1000000;
}

hidden long __nonos_cpu_clock(int clk, struct timespec *ts)
{
	long which;
	switch (clk) {
	case CLOCK_PROCESS_CPUTIME_ID: which = CPU_TIME_PROCESS; break;
	case CLOCK_THREAD_CPUTIME_ID:  which = CPU_TIME_THREAD; break;
	default: which = of_id(clk); if (which < 0) return which;
	}
	long ns = __nonos_trap(MK_CPU_TIME, which, 0, 0, 0, 0, 0);
	if (ns < 0) return ns;
	ts->tv_sec = ns / NS_PER_S;
	ts->tv_nsec = ns % NS_PER_S;
	return 0;
}

hidden long __nonos_getrusage(int who, struct rusage *ru)
{
	long which;
	switch (who) {
	case RUSAGE_SELF:     which = CPU_TIME_PROCESS; break;
	case RUSAGE_THREAD:   which = CPU_TIME_THREAD; break;
	case RUSAGE_CHILDREN: which = -1; break;
	default: return -EINVAL;
	}
	if (!ru) return -EFAULT;
	long ns = which < 0 ? 0 : __nonos_trap(MK_CPU_TIME, which, 0, 0, 0, 0, 0);
	if (ns < 0) return ns;
	memset(ru, 0, sizeof *ru);
	ru->ru_utime.tv_sec = ns / NS_PER_S;
	ru->ru_utime.tv_usec = ns % NS_PER_S / 1000;
	return 0;
}

/* The answer is the monotonic clock in ticks, as Linux counts from a point
 * of its own; a program takes only differences of it. */
hidden long __nonos_times(struct tms *t)
{
	if (t) {
		long ns = __nonos_trap(MK_CPU_TIME, CPU_TIME_PROCESS, 0, 0, 0, 0, 0);
		if (ns < 0) return ns;
		memset(t, 0, sizeof *t);
		t->tms_utime = ns / (NS_PER_S / TICKS_PER_S);
	}
	return __nonos_now_mono_ms() / (1000 / TICKS_PER_S);
}
