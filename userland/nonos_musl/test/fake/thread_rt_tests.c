/*
 * Real-time signals between threads (adr/0007-thread-signals-realtime.md):
 * each send is delivered once, up to RT_QUEUE_MAX of one signal and EAGAIN
 * past it; the standard ones run first, then the real-time ones by number;
 * one raised and one sent are both delivered; a new thread starts with none
 * queued; four senders lose none (ThreadSanitizer).
 */
#include <errno.h>
#include <pthread.h>
#include "thread_sig_tests.h"

#define RT 35
#define RT_MAX 32

static int order[8], ordered;

static void note(int sig)
{
	int i = __atomic_fetch_add(&ordered, 1, __ATOMIC_SEQ_CST);
	if (i < 8) order[i] = sig;
	count_run(sig);
}

static void await_runs(int n)
{
	for (long spins = 0; __atomic_load_n(&runs, __ATOMIC_SEQ_CST) < n && spins < 2000000; spins++) sched_yield();
	busy_rounds(10);
}

static pthread_t blocked_target(uint64_t blocked)
{
	pthread_t th = busy_start(blocked, 0, 0);
	handle(RT, count_run);
	handle(RT + 1, note);
	return th;
}

int thread_rt_each_queued(void)
{
	pthread_t th = blocked_target(SIGBIT(RT));
	long r = 0;
	for (int i = 0; i < 5; i++) r |= tsys(SYS_tkill, busy.tid, RT, 0);
	busy_rounds(10);
	int early = runs;
	busy.unblock = 1;
	await_runs(5);
	CHECK(!r && !early, "sends gave %ld, %d runs while blocked", r, early);
	CHECK(busy_stop(th) == 5 && ran_on == busy.tid, "five sends gave %d runs", runs);
	return 0;
}

int thread_rt_bounded(void)
{
	pthread_t th = blocked_target(SIGBIT(RT));
	long r = 0;
	for (int i = 0; i < RT_MAX; i++) r |= tsys(SYS_tkill, busy.tid, RT, 0);
	long past = tsys(SYS_tkill, busy.tid, RT, 0);
	busy.unblock = 1;
	await_runs(RT_MAX);
	CHECK(!r && past == -EAGAIN, "the queue gave %ld, one past it %ld", r, past);
	CHECK(busy_stop(th) == RT_MAX, "a full queue gave %d runs", runs);
	return 0;
}

int thread_rt_order(void)
{
	ordered = 0;
	pthread_t th = blocked_target(SIGBIT(RT + 1) | SIGBIT(RT) | SIGBIT(SIGUSR1));
	handle(RT, note);
	handle(SIGUSR1, note);
	int sent[] = { RT + 1, RT, SIGUSR1, RT + 1 };
	for (int i = 0; i < 4; i++) tsys(SYS_tkill, busy.tid, sent[i], 0);
	busy_rounds(10);
	busy.unblock = 1;
	await_runs(4);
	busy_stop(th);
	CHECK(ordered == 4 && order[0] == SIGUSR1 && order[1] == RT && order[2] == RT + 1 && order[3] == RT + 1,
	      "ran %d: %d %d %d %d", ordered, order[0], order[1], order[2], order[3]);
	return 0;
}

static void *send_main_twice(void *arg)
{
	(void)arg;
	tsys(SYS_tkill, 100, RT, 0);
	tsys(SYS_tkill, 100, RT, 0);
	return 0;
}

int thread_rt_raised_and_sent(void)
{
	fresh_process();
	handle(RT, count_run);
	mask_set(SIGBIT(RT));
	long r = 0;
	for (int i = 0; i < RT_MAX; i++) r |= tsys(SYS_tkill, self_tid(), RT, 0);
	long past = tsys(SYS_tkill, self_tid(), RT, 0);
	pthread_t th;
	pthread_create(&th, 0, send_main_twice, 0);
	pthread_join(th, 0);
	tsys(SYS_getpid, 0, 0, 0);
	mask_set(0);
	CHECK(!r && past == -EAGAIN, "raises gave %ld, one past the queue %ld", r, past);
	CHECK(runs == RT_MAX + 2, "%d raised and 2 sent gave %d runs", RT_MAX, runs);
	return 0;
}
