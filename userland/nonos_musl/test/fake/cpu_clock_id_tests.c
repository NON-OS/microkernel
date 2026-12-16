/*
 * The clocks clock_getcpuclockid and pthread_getcpuclockid of musl make,
 * through __nonos_syscall as a program reaches them: the clock of the
 * caller's own pid (or pid 0) reads the process time and that of its own
 * tid the thread time, each at 1 ns; another pid or tid, a clock other
 * than the scheduler one, or a clock id that is not negative, is EINVAL and
 * asks the kernel nothing. The overlay makes those ids for the caller alone:
 * another pid, one the id would alias to its own, or another thread, is
 * ESRCH.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <time.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

static long sc(long n, long a, long b) { return __nonos_syscall(n, a, b, 0, 0, 0, 0); }

/* As musl makes them: clock_getcpuclockid and pthread_getcpuclockid. */
static long of_pid(long pid) { return (int)((-pid - 1) * 8U + 2); }
static long of_tid(long tid) { return (int)((-tid - 1) * 8U + 6); }

/* clock_gettime of `clk`: its answer, and the selector the kernel was asked. */
static long asked(long clk, long *selector)
{
	struct timespec ts;
	fake_cpu_asked = -1;
	long r = sc(SYS_clock_gettime, clk, (long)&ts);
	*selector = fake_cpu_asked;
	return r;
}

int cpu_clock_ids(void)
{
	__nonos_pid = 100;   /* as the kernel starts a process: not 0, which names the caller */
	long pid = sc(SYS_getpid, 0, 0), tid = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0), which;
	struct timespec res;
	CHECK(asked(of_pid(pid), &which) == 0 && which == 1, "the own pid clock asked %ld", which);
	CHECK(asked(of_pid(0), &which) == 0 && which == 1, "the pid 0 clock asked %ld", which);
	CHECK(asked(of_tid(tid), &which) == 0 && which == 0, "the own tid clock asked %ld", which);
	CHECK(sc(SYS_clock_getres, of_pid(pid), (long)&res) == 0 && res.tv_nsec == 1, "the own pid clock resolution");
	CHECK(asked(of_pid(pid + 1), &which) == -EINVAL && which == -1, "another pid gave the kernel %ld", which);
	CHECK(asked(of_tid(tid + 1), &which) == -EINVAL && which == -1, "another tid gave the kernel %ld", which);
	CHECK(asked(of_pid(pid) - 1, &which) == -EINVAL && which == -1, "a clock not the scheduler one");
	__nonos_pid = (unsigned)~10 >> 3;   /* the pid clock 10 would name, were it negative */
	CHECK(asked(10, &which) == -EINVAL && which == -1, "the clock id 10 gave the kernel %ld", which);
	__nonos_pid = 100;
	return 0;
}

static int held;

static void *hold(void *unused)
{
	(void)unused;
	while (__atomic_load_n(&held, __ATOMIC_SEQ_CST)) sched_yield();
	return 0;
}

int cpu_clock_id_made(void)
{
	clockid_t id;
	pthread_t other;
	long which;
	__nonos_pid = 100;
	CHECK(clock_getcpuclockid(100, &id) == 0 && id == of_pid(100), "the own pid");
	CHECK(clock_getcpuclockid(0, &id) == 0 && id == of_pid(0), "pid 0");
	CHECK(clock_getcpuclockid(101, &id) == ESRCH, "another pid");
	CHECK(clock_getcpuclockid(100 + (1 << 29), &id) == ESRCH, "a pid the id aliases to the own");
	CHECK(pthread_getcpuclockid(pthread_self(), &id) == 0 && asked(id, &which) == 0 && which == 0, "the own thread");
	__atomic_store_n(&held, 1, __ATOMIC_SEQ_CST);
	if (pthread_create(&other, 0, hold, 0)) return 1;
	int r = pthread_getcpuclockid(other, &id);
	__atomic_store_n(&held, 0, __ATOMIC_SEQ_CST);
	pthread_join(other, 0);
	CHECK(r == ESRCH, "another thread gave %d", r);
	return 0;
}
