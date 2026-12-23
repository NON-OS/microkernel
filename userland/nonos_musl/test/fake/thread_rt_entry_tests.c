/*
 * Real-time signals and the entries of the thread table: a thread that ends
 * with sends still queued leaves none to the next thread given its entry,
 * and four senders adding to one queue as its thread takes from it lose
 * none (ThreadSanitizer).
 */
#include <errno.h>
#include <pthread.h>
#include "thread_sig_tests.h"

#define RT 35

int thread_rt_entry_fresh(void)
{
	pthread_t th = busy_start(SIGBIT(RT), 0, 0);
	handle(RT, count_run);
	for (int i = 0; i < 3; i++) tsys(SYS_tkill, busy.tid, RT, 0);
	busy_stop(th);
	busy = (struct busy){ 0 };
	th = busy_start(0, 0, 0);
	handle(RT, count_run);
	long r = tsys(SYS_tkill, busy.tid, RT, 0);
	for (long spins = 0; !runs && spins < 2000000; spins++) sched_yield();
	busy_rounds(20);
	CHECK(r == 0 && busy_stop(th) == 1, "one send to a new thread gave %ld and %d runs", r, runs);
	return 0;
}

/* The senders start together behind a barrier and keep sending while the
 * thread takes: a send the full queue refuses (EAGAIN) is sent again, so
 * the sends meet the takes all through the run, which ThreadSanitizer then
 * sees every run, not most runs. Any other refusal is counted. */
#define SENDS 1000
static pthread_barrier_t go;

static void *fill(void *arg)
{
	(void)arg;
	pthread_barrier_wait(&go);
	for (int i = 0; i < SENDS;) {
		long r = tsys(SYS_tkill, busy.tid, RT, 0);
		if (!r) i++;
		else if (r == -EAGAIN) sched_yield();
		else { __atomic_fetch_add(&busy.loops, 1000000000L, __ATOMIC_SEQ_CST); break; }
	}
	return 0;
}

int thread_rt_senders(void)
{
	pthread_t th = busy_start(0, 0, 0), s[4];
	handle(RT, count_run);
	pthread_barrier_init(&go, 0, 4);
	for (int i = 0; i < 4; i++) pthread_create(&s[i], 0, fill, 0);
	for (int i = 0; i < 4; i++) pthread_join(s[i], 0);
	pthread_barrier_destroy(&go);
	int refused = __atomic_load_n(&busy.loops, __ATOMIC_SEQ_CST) >= 1000000000L;
	for (long spins = 0; __atomic_load_n(&runs, __ATOMIC_SEQ_CST) < 4 * SENDS && spins < 2000000; spins++) sched_yield();
	busy_rounds(10);
	CHECK(!refused && busy_stop(th) == 4 * SENDS, "four senders of %d gave %d runs, refused %d", SENDS, runs, refused);
	return 0;
}
