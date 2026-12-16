/*
 * The CPU clocks of cputime.c, through __nonos_syscall as a program reaches
 * them: clock_gettime of CLOCK_PROCESS_CPUTIME_ID and CLOCK_THREAD_CPUTIME_ID,
 * getrusage and times advance across a busy loop and ask the kernel for the
 * process or the thread as each should, and turn its nanoseconds into their
 * units; clock_getres gives them 1 ns; an unknown clock or who is EINVAL, a
 * null rusage EFAULT, and a refusal of the kernel comes back as it is.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/times.h>
#include <time.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

static long sc(long n, long a, long b) { return __nonos_syscall(n, a, b, 0, 0, 0, 0); }

static long ns_of(struct timespec ts) { return ts.tv_sec * 1000000000L + ts.tv_nsec; }

/* About 30 ms of this CPU, by the clock of the host. */
static void busy(void)
{
	struct timespec t0, t;
	volatile unsigned long spin = 0;
	clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t0);
	do {
		for (int i = 0; i < 100000; i++) spin++;
		clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t);
	} while (ns_of(t) - ns_of(t0) < 30000000L);
}

/* clock_gettime of `clk` before and after a busy loop, and the selector it asked. */
static int clock_advances(clockid_t clk, long selector)
{
	struct timespec a, b;
	fake_cpu_asked = -1;
	CHECK(sc(SYS_clock_gettime, clk, (long)&a) == 0, "clock %d refused", (int)clk);
	CHECK(fake_cpu_asked == selector, "clock %d asked for %ld, not %ld", (int)clk, fake_cpu_asked, selector);
	busy();
	CHECK(sc(SYS_clock_gettime, clk, (long)&b) == 0, "clock %d refused after", (int)clk);
	CHECK(a.tv_nsec < 1000000000L && b.tv_nsec < 1000000000L, "a nanosecond field past a second");
	CHECK(ns_of(b) - ns_of(a) >= 20000000L, "clock %d moved %ld ns across the loop", (int)clk, ns_of(b) - ns_of(a));
	return 0;
}

/* getrusage of `who` before and after a busy loop, and the selector it asked. */
static int rusage_advances(int who, long selector)
{
	struct rusage a, b;
	fake_cpu_asked = -1;
	CHECK(sc(SYS_getrusage, who, (long)&a) == 0, "getrusage %d refused", who);
	CHECK(fake_cpu_asked == selector, "getrusage %d asked for %ld, not %ld", who, fake_cpu_asked, selector);
	busy();
	CHECK(sc(SYS_getrusage, who, (long)&b) == 0, "getrusage %d refused after", who);
	CHECK(b.ru_utime.tv_usec < 1000000, "%ld microseconds in the field", (long)b.ru_utime.tv_usec);
	long usec = (b.ru_utime.tv_sec - a.ru_utime.tv_sec) * 1000000L + b.ru_utime.tv_usec - a.ru_utime.tv_usec;
	CHECK(usec >= 20000, "getrusage %d moved %ld usec across the loop", who, usec);
	CHECK(!b.ru_stime.tv_sec && !b.ru_stime.tv_usec && !b.ru_maxrss, "a field the kernel does not keep is set");
	return 0;
}

int cpu_time_advances(void)
{
	struct timespec res;
	struct tms t0, t1;
	if (clock_advances(CLOCK_PROCESS_CPUTIME_ID, 1) || clock_advances(CLOCK_THREAD_CPUTIME_ID, 0)) return 1;
	if (rusage_advances(RUSAGE_SELF, 1) || rusage_advances(RUSAGE_THREAD, 0)) return 1;
	CHECK(sc(SYS_clock_getres, CLOCK_PROCESS_CPUTIME_ID, (long)&res) == 0 && res.tv_nsec == 1, "process clock resolution");
	CHECK(sc(SYS_clock_getres, CLOCK_MONOTONIC, (long)&res) == 0 && res.tv_nsec == 1000000, "monotonic resolution");
	long r0 = sc(SYS_times, (long)&t0, 0);
	busy(), busy();
	long r1 = sc(SYS_times, (long)&t1, 0);
	CHECK(r0 >= 0 && r1 >= r0, "times answered %ld then %ld", r0, r1);
	CHECK(t1.tms_utime - t0.tms_utime >= 4 && t1.tms_utime - t0.tms_utime < 100, "%ld ticks across 60 ms",
	      (long)(t1.tms_utime - t0.tms_utime));
	CHECK(!t1.tms_stime && !t1.tms_cutime && !t1.tms_cstime, "a time the kernel does not keep is set");
	return 0;
}

/* One answer of the kernel in each unit: 2.500000123 s. */
int cpu_time_units(void)
{
	struct timespec ts;
	struct rusage ru;
	struct tms t;
	fake_cpu_answer = 2500000123L;
	long clock = sc(SYS_clock_gettime, CLOCK_PROCESS_CPUTIME_ID, (long)&ts);
	long rusage = sc(SYS_getrusage, RUSAGE_SELF, (long)&ru);
	long times = sc(SYS_times, (long)&t, 0);
	fake_cpu_answer = 0;
	CHECK(clock == 0 && ts.tv_sec == 2 && ts.tv_nsec == 500000123, "clock_gettime %ld.%09ld", (long)ts.tv_sec, ts.tv_nsec);
	CHECK(rusage == 0 && ru.ru_utime.tv_sec == 2 && ru.ru_utime.tv_usec == 500000,
	      "getrusage %ld.%06ld", (long)ru.ru_utime.tv_sec, (long)ru.ru_utime.tv_usec);
	CHECK(times >= 0 && t.tms_utime == 250, "times %ld ticks", (long)t.tms_utime);
	return 0;
}

int cpu_time_refusals(void)
{
	struct timespec ts = { 7, 7 };
	struct rusage ru;
	struct tms t;
	fake_cpu_asked = -1;
	CHECK(sc(SYS_clock_gettime, 99, (long)&ts) == -EINVAL, "an unknown clock");
	CHECK(sc(SYS_clock_getres, 99, (long)&ts) == -EINVAL, "the resolution of an unknown clock");
	CHECK(sc(SYS_getrusage, 5, (long)&ru) == -EINVAL, "an unknown who");
	CHECK(sc(SYS_getrusage, RUSAGE_SELF, 0) == -EFAULT, "a null rusage");
	CHECK(sc(SYS_getrusage, RUSAGE_CHILDREN, (long)&ru) == 0 && !ru.ru_utime.tv_sec && !ru.ru_utime.tv_usec, "children");
	CHECK(fake_cpu_asked == -1, "the kernel was asked (%ld) for a call refused or kept here", fake_cpu_asked);
	fake_cpu_answer = -EPERM;
	long clock = sc(SYS_clock_gettime, CLOCK_THREAD_CPUTIME_ID, (long)&ts);
	long rusage = sc(SYS_getrusage, RUSAGE_SELF, (long)&ru);
	long times = sc(SYS_times, (long)&t, 0);
	fake_cpu_answer = 0;
	CHECK(clock == -EPERM && ts.tv_sec == 7 && ts.tv_nsec == 7, "clock_gettime gave %ld over a refusal", clock);
	CHECK(rusage == -EPERM, "getrusage gave %ld over a refusal", rusage);
	CHECK(times == -EPERM, "times gave %ld over a refusal", times);
	return 0;
}
