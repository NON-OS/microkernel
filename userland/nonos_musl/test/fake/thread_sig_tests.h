/* Signals one thread of the process sends another (overlay/src/nonos:
 * do_tkill of sys.c, threads.c, sig_taken.h), the tests of
 * thread_sig_tests.c, thread_hold_tests.c, thread_wait_tests.c and
 * thread_entry_tests.c for the table of sys_tests.c. */
#ifndef THREAD_SIG_TESTS_H
#define THREAD_SIG_TESTS_H

#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/syscall.h>
#include "fake.h"
#include "sys_include/pthread_impl.h"
#include "futex_waitv_tests.h"

#define SIGBIT(s) (1ULL << ((s) - 1))

void __nonos_enter(void), __nonos_leave(void), __nonos_thread_ended(void);

struct k_sigaction { void *handler; unsigned long flags; void *restorer; unsigned mask[2]; };

/* The thread the counting handler last ran on, and how often it ran. */
extern volatile uint32_t ran_on;
extern volatile int runs;
extern uint64_t ran_sigs;
void count_run(int sig);

static inline long tsys(long n, long a, long b, long c) { return __nonos_syscall(n, a, b, c, 0, 0, 0); }
static inline uint32_t self_tid(void) { return (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0); }

static inline void handle(int sig, void *handler)
{
	struct k_sigaction k = { handler, 0, 0, { 0, 0 } };
	__nonos_syscall(SYS_rt_sigaction, sig, (long)&k, 0, 8, 0, 0);
}

static inline void mask_set(uint64_t m) { __nonos_syscall(SYS_rt_sigprocmask, SIG_SETMASK, (long)&m, 0, 8, 0, 0); }

/* The process as these tests start it, with nothing yet run or sent. */
static inline void fresh_process(void)
{
	fake_threads_alive = 1;
	__nonos_pid = 100;
	runs = 0;
	ran_on = 0;
	ran_sigs = 0;
	handle(SIGUSR1, count_run);
}

/* This thread in the table, as __clone would put it, with its id where
 * the waits of sys.c read it. */
static inline uint32_t join_table(void)
{
	uint32_t t = self_tid();
	fake_self()->tid = (int)t;
	known_thread(t);
	return t;
}

/* A thread that calls into the library until told to stop, as a busy one
 * would (thread_sig_tests.c): the mask it sets first unless no_mask, an
 * entry it holds open while nested, the sigpending it last read. */
extern struct busy {
	uint64_t mask;
	int no_mask, nested;
	volatile int ready, unblock, unnest, stop;
	volatile long loops;
	volatile uint64_t pending;
	uint32_t tid;
} busy;
pthread_t busy_start(uint64_t mask, int no_mask, int nested);
void busy_rounds(long n);
int busy_stop(pthread_t th);

int thread_signal_in_target(void), thread_signal_to_main(void), thread_signal_blocked(void),
	thread_signal_new_waits(void), thread_signal_nested(void), thread_signal_refusals(void),
	thread_signal_ends_futex(void), thread_signal_ends_sleep(void), thread_signal_ignored(void),
	thread_table_bounds(void), thread_signal_senders(void), thread_signal_handler_waits(void),
	thread_signal_fatal_to_main(void), thread_signal_taken_on_entry(void), thread_signal_none_before_tls(void),
	thread_rt_each_queued(void), thread_rt_bounded(void), thread_rt_order(void), thread_rt_raised_and_sent(void),
	thread_rt_entry_fresh(void), thread_rt_senders(void);

#define THREAD_SIG_TESTS \
	{ "thread_signal_in_target", thread_signal_in_target }, \
	{ "thread_signal_to_main", thread_signal_to_main }, \
	{ "thread_signal_blocked", thread_signal_blocked }, \
	{ "thread_signal_new_waits", thread_signal_new_waits }, \
	{ "thread_signal_nested", thread_signal_nested }, \
	{ "thread_signal_handler_waits", thread_signal_handler_waits }, \
	{ "thread_signal_refusals", thread_signal_refusals }, \
	{ "thread_signal_fatal_to_main", thread_signal_fatal_to_main }, \
	{ "thread_signal_ends_futex", thread_signal_ends_futex }, \
	{ "thread_signal_ends_sleep", thread_signal_ends_sleep }, \
	{ "thread_signal_ignored", thread_signal_ignored }, \
	{ "thread_table_bounds", thread_table_bounds }, \
	{ "thread_signal_senders", thread_signal_senders }, \
	{ "thread_signal_taken_on_entry", thread_signal_taken_on_entry }, \
	{ "thread_signal_none_before_tls", thread_signal_none_before_tls }, \
	{ "thread_rt_each_queued", thread_rt_each_queued }, \
	{ "thread_rt_bounded", thread_rt_bounded }, \
	{ "thread_rt_order", thread_rt_order }, \
	{ "thread_rt_raised_and_sent", thread_rt_raised_and_sent }, \
	{ "thread_rt_entry_fresh", thread_rt_entry_fresh }, \
	{ "thread_rt_senders", thread_rt_senders },

#endif
