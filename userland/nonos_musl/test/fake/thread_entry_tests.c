/*
 * A signal sent while the target runs outside the library is taken as its
 * next library call begins, so a sleep it then starts runs its whole time,
 * as on Linux, where the handler runs before the call. Before the thread
 * pointer is set no call takes one, as TLS cannot be read then.
 */
#include <errno.h>
#include <time.h>
#include "libc.h"
#include "thread_sig_tests.h"

static uint32_t outside_tid;
static int go, runs_before;
static long slept;

static void *outside(void *arg)
{
	(void)arg;
	uint32_t me = join_table();
	mask_set(0);
	__atomic_store_n(&outside_tid, me, __ATOMIC_SEQ_CST);
	while (!__atomic_load_n(&go, __ATOMIC_SEQ_CST)) sched_yield();
	struct timespec ts = { 0, 300000000 };
	slept = tsys(SYS_nanosleep, (long)&ts, 0, 0);
	runs_before = runs;
	__atomic_store_n(&fake_libc_state.can_do_threads, 1, __ATOMIC_SEQ_CST);
	tsys(SYS_getpid, 0, 0, 0);
	return 0;
}

static int signal_after_sleep(int tls_set)
{
	fresh_process();
	outside_tid = 0, go = 0, runs_before = -1;
	pthread_t th;
	pthread_create(&th, 0, outside, 0);
	while (!__atomic_load_n(&outside_tid, __ATOMIC_SEQ_CST)) sched_yield();
	tsys(SYS_tkill, outside_tid, SIGUSR1, 0);
	__atomic_store_n(&fake_libc_state.can_do_threads, tls_set, __ATOMIC_SEQ_CST);
	__atomic_store_n(&go, 1, __ATOMIC_SEQ_CST);
	pthread_join(th, 0);
	return 0;
}

int thread_signal_taken_on_entry(void)
{
	signal_after_sleep(1);
	CHECK(slept == 0, "the sleep after the signal ended with %ld", slept);
	CHECK(runs == 1 && ran_on == outside_tid, "%d runs, last on %u", runs, ran_on);
	return 0;
}

int thread_signal_none_before_tls(void)
{
	signal_after_sleep(0);
	CHECK(runs_before == 0, "a call before the thread pointer took the signal: %d runs", runs_before);
	CHECK(runs == 1 && ran_on == outside_tid, "the first call after it did not: %d runs, last on %u", runs, ran_on);
	return 0;
}
