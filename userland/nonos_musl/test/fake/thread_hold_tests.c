/*
 * Where a signal from another thread is held: a new thread takes nothing
 * before its first change of mask, as musl gives it the mask of its creator
 * only then; a nested library entry holds it until the outermost returns,
 * and a handler runs outside the library, so a sleep in it ends with EINTR.
 * What tkill refuses: a thread no longer in the table, SIGKILL and the
 * real-time signals of one thread, and SIGSTOP. And the bounds of the table:
 * full past its size, a late name dropped, a failed clone freed.
 */
#include <errno.h>
#include <time.h>
#include "thread_sig_tests.h"

volatile uint32_t ran_on;
volatile int runs;
uint64_t ran_sigs;
void count_run(int sig)
{
	ran_on = self_tid();
	__atomic_fetch_or(&ran_sigs, SIGBIT(sig), __ATOMIC_SEQ_CST);
	__atomic_fetch_add(&runs, 1, __ATOMIC_SEQ_CST);
}

int thread_signal_new_waits(void)
{
	pthread_t th = busy_start(0, 1, 0);
	/* As if it had the id of a main thread that has ended. */
	__nonos_pid = busy.tid;
	tsys(SYS_tkill, busy.tid, SIGUSR1, 0);
	busy_rounds(200);
	int early = runs;
	busy.unblock = 1;
	busy_rounds(10);
	CHECK(!early, "taken before its first mask: %d runs", early);
	CHECK(busy_stop(th) == 1 && ran_on == busy.tid, "not taken after it: %d runs", runs);
	return 0;
}

int thread_signal_nested(void)
{
	pthread_t th = busy_start(0, 0, 1);
	tsys(SYS_tkill, busy.tid, SIGUSR1, 0);
	busy_rounds(200);
	int early = runs;
	busy.unnest = 1;
	busy_rounds(10);
	CHECK(!early, "taken inside a library entry: %d runs", early);
	CHECK(busy_stop(th) == 1 && ran_on == busy.tid, "not taken as it returned: %d runs", runs);
	return 0;
}

static volatile int sleeping;
static long slept;

static void sleeper(int sig)
{
	(void)sig;
	struct timespec ts = { 5, 0 };
	sleeping = 1;
	slept = tsys(SYS_nanosleep, (long)&ts, 0, 0);
}

int thread_signal_handler_waits(void)
{
	pthread_t th = busy_start(0, 0, 0);
	handle(SIGUSR2, sleeper);
	tsys(SYS_tkill, busy.tid, SIGUSR2, 0);
	while (!sleeping) sched_yield();
	tsys(SYS_tkill, busy.tid, SIGUSR1, 0);
	busy_rounds(1);
	CHECK(slept == -EINTR, "the sleep of a handler ended with %ld", slept);
	CHECK(busy_stop(th) == 1 && ran_on == busy.tid, "%d runs", runs);
	return 0;
}

int thread_signal_refusals(void)
{
	pthread_t th = busy_start(0, 0, 0);
	long kill = tsys(SYS_tkill, busy.tid, SIGKILL, 0);
	long rt = tsys(SYS_tkill, busy.tid, 34, 0);    /* SIGSYNCCALL of musl */
	long stop = tsys(SYS_tkill, busy.tid, SIGSTOP, 0);
	long other = tsys(SYS_tgkill, 7, busy.tid, SIGUSR1);
	busy_rounds(10);
	busy_stop(th);
	long gone = tsys(SYS_tkill, busy.tid, SIGUSR1, 0), probe = tsys(SYS_tkill, busy.tid, 0, 0);
	CHECK(kill == -ENOSYS && rt == -ENOSYS, "SIGKILL gave %ld, a signal musl keeps %ld", kill, rt);
	CHECK(stop == -EPERM, "SIGSTOP gave %ld", stop);
	CHECK(other == -ESRCH, "a thread of another process gave %ld", other);
	CHECK(gone == -ESRCH && probe == -ESRCH, "an ended thread gave %ld, probed %ld", gone, probe);
	CHECK(!runs, "%d runs", runs);
	return 0;
}

int thread_table_bounds(void)
{
	fresh_process();
	unsigned gen = 0, first_gen = 0;
	int first = __nonos_thread_reserve(&first_gen), n = 1;
	while (__nonos_thread_reserve(&gen) > 0) n++;
	CHECK(first > 0 && n == 4095, "%d entries past the main thread, the first %d", n, first);
	__nonos_thread_named(first, first_gen + 1, 0, 0);
	CHECK(__nonos_thread_reserve(&gen) == -EAGAIN, "a name of a stale reserve freed it");
	__nonos_thread_named(first, first_gen, 0, 0);
	CHECK(__nonos_thread_reserve(&gen) == first, "a failed clone kept its entry");
	return 0;
}

/* A signal whose default ends the process goes to the main thread, here
 * blocked so it stays pending there, and the worker goes on. */
int thread_signal_fatal_to_main(void)
{
	pthread_t th = busy_start(0, 0, 0);
	mask_set(SIGBIT(SIGTERM));
	long r = tsys(SYS_tkill, busy.tid, SIGTERM, 0);
	long end = busy.loops + 50;
	for (int i = 0; i < 1000000 && busy.loops < end; i++) sched_yield();
	uint64_t p = 0;
	tsys(SYS_rt_sigpending, (long)&p, 8, 0);
	CHECK(r == 0 && busy.loops >= end, "the worker stopped: tkill gave %ld", r);
	CHECK(p & SIGBIT(SIGTERM), "not pending in the main thread");
	busy_stop(th);
	return 0;
}
