/*
 * Delivery of a signal from another thread: it runs in the thread it was
 * sent to, the main thread included, and waits while blocked, shown in
 * sigpending. The busy thread the tests of thread_hold_tests.c use too.
 */
#include <errno.h>
#include <pthread.h>
#include "thread_sig_tests.h"

struct busy busy;

/* Calls into the library until told to stop, as a busy thread would. */
static void *busy_loop(void *arg)
{
	(void)arg;
	busy.tid = join_table();
	if (!busy.no_mask) mask_set(busy.mask);
	if (busy.nested) __nonos_enter();
	__atomic_store_n(&busy.ready, 1, __ATOMIC_SEQ_CST);
	while (!__atomic_load_n(&busy.stop, __ATOMIC_SEQ_CST)) {
		uint64_t p = 0;
		tsys(SYS_rt_sigpending, (long)&p, 8, 0);
		busy.pending = p;
		if (__atomic_exchange_n(&busy.unblock, 0, __ATOMIC_SEQ_CST)) mask_set(0);
		if (__atomic_exchange_n(&busy.unnest, 0, __ATOMIC_SEQ_CST)) __nonos_leave();
		__atomic_fetch_add(&busy.loops, 1, __ATOMIC_SEQ_CST);
		sched_yield();
	}
	__nonos_thread_ended();
	return 0;
}

pthread_t busy_start(uint64_t mask, int no_mask, int nested)
{
	fresh_process();
	busy.mask = mask, busy.no_mask = no_mask, busy.nested = nested;
	pthread_t th;
	pthread_create(&th, 0, busy_loop, 0);
	while (!__atomic_load_n(&busy.ready, __ATOMIC_SEQ_CST)) sched_yield();
	return th;
}

/* Let the target go round its loop n more times. */
void busy_rounds(long n)
{
	long end = __atomic_load_n(&busy.loops, __ATOMIC_SEQ_CST) + n;
	while (__atomic_load_n(&busy.loops, __ATOMIC_SEQ_CST) < end) sched_yield();
}

int busy_stop(pthread_t th) { __atomic_store_n(&busy.stop, 1, __ATOMIC_SEQ_CST); pthread_join(th, 0); return runs; }

int thread_signal_in_target(void)
{
	pthread_t th = busy_start(0, 0, 0);
	long r = tsys(SYS_tkill, busy.tid, SIGUSR1, 0);
	while (!runs && busy.loops < 100000) sched_yield();
	busy_rounds(10);
	CHECK(r == 0, "tkill gave %ld", r);
	CHECK(busy_stop(th) == 1 && ran_on == busy.tid, "%d runs, last on %u, not once on %u", runs, ran_on, busy.tid);
	return 0;
}

static long sent;
static void *send_main(void *arg) { (void)arg; sent = tsys(SYS_tkill, 100, SIGUSR1, 0); return 0; }

int thread_signal_to_main(void)
{
	fresh_process();
	pthread_t th;
	pthread_create(&th, 0, send_main, 0);
	pthread_join(th, 0);
	tsys(SYS_getpid, 0, 0, 0);
	CHECK(sent == 0, "tkill of the main thread gave %ld", sent);
	CHECK(runs == 1 && ran_on == 100, "%d runs, last on %u", runs, ran_on);
	return 0;
}

static uint32_t quiet_tid;
static volatile int go;
static uint64_t seen;

/* Sets no mask, so it takes nothing, and waits outside the library. */
static void *quiet(void *arg)
{
	(void)arg;
	__atomic_store_n(&quiet_tid, join_table(), __ATOMIC_SEQ_CST);
	while (!go) sched_yield();
	tsys(SYS_rt_sigpending, (long)&seen, 8, 0);
	return 0;
}

/* sigpending shows a signal sent before the first mask. */
static int pending_at_once(void)
{
	pthread_t th;
	pthread_create(&th, 0, quiet, 0);
	while (!__atomic_load_n(&quiet_tid, __ATOMIC_SEQ_CST)) sched_yield();
	tsys(SYS_tkill, quiet_tid, SIGUSR1, 0);
	go = 1;
	pthread_join(th, 0);
	return !!(seen & SIGBIT(SIGUSR1));
}

int thread_signal_blocked(void)
{
	pthread_t th = busy_start(SIGBIT(SIGUSR1), 0, 0);
	tsys(SYS_tkill, busy.tid, SIGUSR1, 0);
	while (!(busy.pending & SIGBIT(SIGUSR1)) && busy.loops < 100000) sched_yield();
	busy_rounds(10);
	int early = runs, shown = !!(busy.pending & SIGBIT(SIGUSR1));
	busy.unblock = 1;
	busy_rounds(10);
	CHECK(shown && !early, "blocked: pending %d, %d runs", shown, early);
	CHECK(busy_stop(th) == 1 && ran_on == busy.tid, "unblocked: %d runs", runs);
	CHECK(pending_at_once(), "not pending before the first mask");
	return 0;
}
