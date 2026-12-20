/*
 * A signal from another thread ends a futex wait at once, or a sleep within
 * a slice, of the outermost library entry with EINTR, the time left
 * reported, and runs as that entry returns; an ignored or blocked one ends
 * nothing. Four senders at once lose no signal.
 */
#include <errno.h>
#include <linux/futex.h>
#include <time.h>
#include "thread_sig_tests.h"

static struct {
	int sleep, ignore;
	uint64_t mask;
	volatile int ready;
	uint32_t tid;
	long result, ms;
	struct timespec left;
} w;
static int word;

static long now_ms(void)
{
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

static void *waiter(void *arg)
{
	(void)arg;
	w.tid = join_table();
	mask_set(w.mask);
	__atomic_store_n(&w.ready, 1, __ATOMIC_SEQ_CST);
	struct timespec ts = { 5, 0 }, timed = { w.mask || w.ignore ? 0 : 5, w.mask || w.ignore ? 300000000 : 0 };
	if (w.sleep) w.result = tsys(SYS_nanosleep, (long)&ts, (long)&w.left, 0);
	else w.result = __nonos_syscall(SYS_futex, (long)&word, FUTEX_WAIT, 0, (long)&timed, 0, 0);
	__nonos_thread_ended();
	return 0;
}

/* Send sig to a waiter once it waits; how its wait ended. */
static long wait_sent(int sleep, int sig, uint64_t mask)
{
	fresh_process();
	w.sleep = sleep, w.mask = mask, w.ready = 0;
	long waits = fake_futex_waits;
	pthread_t th;
	pthread_create(&th, 0, waiter, 0);
	while (!w.ready || (!sleep && fake_futex_waits == waits)) sched_yield();
	long sent = now_ms();
	tsys(SYS_tkill, w.tid, sig, 0);
	pthread_join(th, 0);
	w.ms = now_ms() - sent;
	return w.result;
}

int thread_signal_ends_futex(void)
{
	long r = wait_sent(0, SIGUSR1, 0);
	CHECK(r == -EINTR && w.ms < 1000, "the wait ended with %ld after %ld ms", r, w.ms);
	CHECK(runs == 1 && ran_on == w.tid, "%d runs, last on %u", runs, ran_on);
	return 0;
}

int thread_signal_ends_sleep(void)
{
	long r = wait_sent(1, SIGUSR1, 0);
	CHECK(r == -EINTR, "the sleep ended with %ld", r);
	CHECK(w.left.tv_sec >= 2, "%ld s left of 5", (long)w.left.tv_sec);
	CHECK(runs == 1 && ran_on == w.tid, "%d runs, last on %u", runs, ran_on);
	return 0;
}

int thread_signal_ignored(void)
{
	fresh_process();
	handle(SIGUSR2, SIG_IGN);
	w.ignore = 1;
	long r = wait_sent(0, SIGUSR2, 0);
	CHECK(r == -ETIMEDOUT, "an ignored signal ended the wait: %ld", r);
	r = wait_sent(0, SIGUSR1, SIGBIT(SIGUSR1));
	CHECK(r == -ETIMEDOUT && !runs, "a blocked signal ended the wait (%ld, %d runs)", r, runs);
	return 0;
}

static uint32_t target_tid;
static int stop_target, refused;

static void *target(void *arg)
{
	(void)arg;
	uint32_t me = join_table();
	mask_set(0);
	__atomic_store_n(&target_tid, me, __ATOMIC_SEQ_CST);
	while (!__atomic_load_n(&stop_target, __ATOMIC_SEQ_CST)) tsys(SYS_getpid, 0, 0, 0);
	return 0;
}

static void *sender(void *arg)
{
	for (int i = 0; i < 200; i++)
		if (tsys(SYS_tkill, __atomic_load_n(&target_tid, __ATOMIC_SEQ_CST), (int)(intptr_t)arg, 0))
			__atomic_store_n(&refused, 1, __ATOMIC_SEQ_CST);
	return 0;
}

int thread_signal_senders(void)
{
	fresh_process();
	handle(SIGUSR2, count_run);
	pthread_t th, s[4];
	pthread_create(&th, 0, target, 0);
	while (!__atomic_load_n(&target_tid, __ATOMIC_SEQ_CST)) sched_yield();
	for (int i = 0; i < 4; i++) pthread_create(&s[i], 0, sender, (void *)(intptr_t)(i & 1 ? SIGUSR2 : SIGUSR1));
	for (int i = 0; i < 4; i++) pthread_join(s[i], 0);
	uint64_t both = SIGBIT(SIGUSR1) | SIGBIT(SIGUSR2);
	while ((__atomic_load_n(&ran_sigs, __ATOMIC_SEQ_CST) & both) != both) sched_yield();
	__atomic_store_n(&stop_target, 1, __ATOMIC_SEQ_CST);
	pthread_join(th, 0);
	CHECK(!refused && ran_on == target_tid, "%d runs, refused %d", runs, refused);
	return 0;
}
