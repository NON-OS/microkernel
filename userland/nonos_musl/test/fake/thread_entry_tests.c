/*
 * A signal sent while the target runs outside the library is taken as its
 * next library call begins, so a sleep it then starts runs its whole time,
 * as on Linux, where the handler runs before the call.
 */
#include <errno.h>
#include <time.h>
#include "thread_sig_tests.h"

static uint32_t outside_tid;
static int go;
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
	return 0;
}

int thread_signal_taken_on_entry(void)
{
	fresh_process();
	pthread_t th;
	pthread_create(&th, 0, outside, 0);
	while (!__atomic_load_n(&outside_tid, __ATOMIC_SEQ_CST)) sched_yield();
	tsys(SYS_tkill, outside_tid, SIGUSR1, 0);
	__atomic_store_n(&go, 1, __ATOMIC_SEQ_CST);
	pthread_join(th, 0);
	CHECK(slept == 0, "the sleep after the signal ended with %ld", slept);
	CHECK(runs == 1 && ran_on == outside_tid, "%d runs, last on %u", runs, ran_on);
	return 0;
}
