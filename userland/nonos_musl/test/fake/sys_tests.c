/*
 * sys.c cancellation of a futex wait, against the futex of the fake kernel,
 * built with a two-second CANCEL_SLICE_MS (run.sh) so a wake is told from a
 * slice: the SIGCANCEL of pthread_cancel ends the wait a cancelled thread is in
 * at once (well inside a slice) with EINTR, also while
 * cancellation is masked, as pthread_cond_wait masks it; a disabled one
 * never ends with EINTR; and a timed wait looks at the flag every slice,
 * so a cancel whose wake is missed ends it within one.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <linux/futex.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <time.h>
#include "fake.h"
#include "sys_include/pthread_impl.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define MASKED 2   /* musl PTHREAD_CANCEL_MASKED */

long __nonos_syscall(long, long, long, long, long, long, long);
int zig_calls_routed(void);   /* route_tests.c */
int futex2_wait_checks(void), futex2_wait_woken(void);         /* futex2_tests.c */
int futex2_requeue_checks(void), futex2_requeue_wakes(void), futex2_requeue_capped(void);
void __nonos_thread_started(uint32_t, uint32_t);

/* The thread exit (svc.c), which these tests never reach. */
_Noreturn void __nonos_exit_thread(int code) { (void)code; pthread_exit(0); }

static __thread struct fake_pthread me;
struct fake_pthread *fake_self(void) { return &me; }

static struct waiter {
	int disable;
	long ms;                     /* 0: no time limit */
	struct fake_pthread *self;
	volatile int ready;
	long result;
} w;
static int word;

static void *wait_on_word(void *p)
{
	(void)p;
	me.tid = (int)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	me.canceldisable = (unsigned char)w.disable;
	__nonos_thread_started(me.tid, 0);
	w.self = &me;
	struct timespec ts = { w.ms / 1000, w.ms % 1000 * 1000000 };
	__atomic_store_n(&w.ready, 1, __ATOMIC_SEQ_CST);
	w.result = __nonos_syscall(SYS_futex, (long)&word, FUTEX_WAIT, 0, w.ms ? (long)&ts : 0, 0, 0);
	return 0;
}

/* Start the waiter, let it sleep, cancel it (with SIGCANCEL when tkill):
 * whether it ended within limit_ms, waking it by hand if not. */
static int cancel_waiter(int disable, long ms, int tkill, long limit_ms)
{
	pthread_t t;
	memset(&w, 0, sizeof w);
	w.disable = disable;
	w.ms = ms;
	word = 0;
	fake_threads_alive = 1;
	__nonos_pid = 100;
	pthread_create(&t, 0, wait_on_word, 0);
	while (!__atomic_load_n(&w.ready, __ATOMIC_SEQ_CST) || !__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST))
		sched_yield();
	w.self->cancel = 1;
	if (tkill) __nonos_syscall(SYS_tkill, w.self->tid, SIGCANCEL, 0, 0, 0, 0);
	struct timespec until;
	clock_gettime(CLOCK_REALTIME, &until);
	until.tv_nsec += limit_ms * 1000000;
	until.tv_sec += until.tv_nsec / 1000000000;
	until.tv_nsec %= 1000000000;
	int ended = pthread_timedjoin_np(t, 0, &until) == 0;
	if (!ended) {
		__nonos_syscall(SYS_futex, (long)&word, FUTEX_WAKE, 1, 0, 0, 0);
		pthread_join(t, 0);
	}
	return ended;
}

int cancel_ends_wait(void)
{
	/* Within a second, where a slice here is two (run.sh). */
	CHECK(cancel_waiter(MASKED, 0, 1, 1000), "a masked cancelled wait went on: not woken by the cancel");
	CHECK(w.result == -EINTR, "it ended with %ld, not EINTR", w.result);
	return 0;
}

int cancel_disabled_sleeps(void)
{
	/* The wake of the cancel may end it as a spurious wake (0), never as a
	 * cancel (EINTR). */
	cancel_waiter(PTHREAD_CANCEL_DISABLE, 0, 1, 100);
	CHECK(w.result == 0, "a disabled cancel ended the wait with %ld", w.result);
	return 0;
}

int cancel_timed_slice(void)
{
	/* With no wake, the two-second slice (run.sh) ends it, not its 10 s. */
	CHECK(cancel_waiter(PTHREAD_CANCEL_ENABLE, 10000, 0, 5000), "a timed wait missed its cancel");
	CHECK(w.result == -EINTR, "it ended with %ld", w.result);
	return 0;
}

int cancel_marks_thread(void)
{
	/* SIGCANCEL to another thread also marks it for a redirect, once. */
	cancel_waiter(MASKED, 0, 1, 1000);
	CHECK(fake_redirect_marks == 1, "%ld marks, not one", fake_redirect_marks);
	CHECK(fake_redirect_tid == w.self->tid, "marked %ld, not the cancelled thread", fake_redirect_tid);
	return 0;
}

static const struct { const char *name; int (*fn)(void); } tests[] = {
	{ "cancel_ends_wait", cancel_ends_wait },
	{ "cancel_disabled_sleeps", cancel_disabled_sleeps },
	{ "cancel_timed_slice", cancel_timed_slice },
	{ "cancel_marks_thread", cancel_marks_thread },
	{ "zig_calls_routed", zig_calls_routed },
	{ "futex2_wait_checks", futex2_wait_checks },
	{ "futex2_wait_woken", futex2_wait_woken },
	{ "futex2_requeue_checks", futex2_requeue_checks },
	{ "futex2_requeue_wakes", futex2_requeue_wakes },
	{ "futex2_requeue_capped", futex2_requeue_capped },
	{ 0, 0 },
};

int main(int argc, char **argv)
{
	for (int i = 0; tests[i].name; i++) {
		if (argc < 2 || strcmp(argv[1], tests[i].name)) continue;
		fake_reset();
		int r = tests[i].fn();
		printf("%s %s\n", r ? "FAIL" : "PASS", tests[i].name);
		return r;
	}
	return 2;
}
