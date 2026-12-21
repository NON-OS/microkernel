/*
 * The real interval timer of itimer.c, through __nonos_syscall: SIGALRM
 * runs once a one-shot timer passes and at each interval of a periodic one,
 * in a thread whose mask lets it through; it ends a sleep and pause unless
 * ignored; setitimer gives back the old timer, a null value disarms, and
 * a timer of CPU time, an unknown timer or a bad field are refused.
 */
#include <errno.h>
#include <sys/time.h>
#include <time.h>
#include "thread_sig_tests.h"

static long set_ms(long value, long every, struct itimerval *old)
{
	struct itimerval nv = { { every / 1000, every % 1000 * 1000 }, { value / 1000, value % 1000 * 1000 } };
	return tsys(SYS_setitimer, ITIMER_REAL, (long)&nv, (long)old);
}

/* Library calls for ms milliseconds of the host clock. */
static void calls_for(long ms)
{
	struct timespec t0, t;
	clock_gettime(CLOCK_MONOTONIC, &t0);
	do {
		tsys(SYS_getpid, 0, 0, 0);
		clock_gettime(CLOCK_MONOTONIC, &t);
	} while ((t.tv_sec - t0.tv_sec) * 1000 + (t.tv_nsec - t0.tv_nsec) / 1000000 < ms);
}

int itimer_runs(void)
{
	struct itimerval old, cur;
	fresh_process();
	handle(SIGALRM, count_run);
	CHECK(set_ms(30, 0, &old) == 0, "setitimer refused");
	CHECK(!old.it_value.tv_sec && !old.it_value.tv_usec, "a timer was armed before");
	CHECK(tsys(SYS_getitimer, ITIMER_REAL, (long)&cur, 0) == 0 && cur.it_value.tv_usec > 0, "not armed");
	calls_for(150);
	CHECK(runs == 1 && ran_on == 100 && ran_sigs == SIGBIT(SIGALRM), "%d runs, last on %u", runs, ran_on);
	CHECK(tsys(SYS_getitimer, ITIMER_REAL, (long)&cur, 0) == 0 && !cur.it_value.tv_usec, "a one-shot timer still armed");
	CHECK(set_ms(20, 20, 0) == 0, "setitimer of an interval refused");
	calls_for(110);
	CHECK(runs >= 2 && runs <= 7, "%d runs in 110 ms of a 20 ms interval", runs);
	CHECK(set_ms(10000, 0, &old) == 0 && old.it_interval.tv_usec == 20000, "interval given back as %ld us",
	      (long)old.it_interval.tv_usec);
	int was = runs;
	CHECK(set_ms(0, 0, 0) == 0, "disarm refused");
	calls_for(60);
	CHECK(runs == was, "%d runs after the timer was disarmed", runs - was);
	return 0;
}

/* Main blocks SIGALRM and calls after the expiry; a thread that blocks
 * nothing takes it. */
static volatile uint32_t taker;
static void *unmasked(void *arg)
{
	(void)arg;
	uint32_t t = join_table();
	mask_set(0);
	__atomic_store_n(&taker, t, __ATOMIC_SEQ_CST);
	return 0;
}

int itimer_other_thread(void)
{
	fresh_process();
	handle(SIGALRM, count_run);
	mask_set(SIGBIT(SIGALRM));
	CHECK(set_ms(10, 0, 0) == 0, "setitimer refused");
	struct timespec host = { 0, 40000000 };
	nanosleep(&host, 0);
	tsys(SYS_getpid, 0, 0, 0);
	CHECK(runs == 0, "SIGALRM ran in the thread that blocks it");
	pthread_t th;
	pthread_create(&th, 0, unmasked, 0);
	pthread_join(th, 0);
	mask_set(0);
	CHECK(runs == 1 && ran_on == taker, "%d runs, last on %u, not once on %u", runs, ran_on, taker);
	return 0;
}

int itimer_ends_waits(void)
{
	struct timespec req = { 3, 0 }, rem = { 9, 9 };
	fresh_process();
	handle(SIGALRM, count_run);
	set_ms(100, 0, 0);
	long r = tsys(SYS_nanosleep, (long)&req, (long)&rem, 0);
	CHECK(r == -EINTR && rem.tv_sec < 3, "the sleep ended with %ld, %ld s left", r, (long)rem.tv_sec);
	CHECK(runs == 1, "%d runs after the sleep", runs);
#ifdef SYS_pause
	set_ms(50, 0, 0);
	r = tsys(SYS_pause, 0, 0, 0);
	CHECK(r == -EINTR && runs == 2, "pause gave %ld, %d runs", r, runs);
#endif
	handle(SIGALRM, SIG_IGN);
	set_ms(50, 0, 0);
	req.tv_sec = 2, req.tv_nsec = 500000000;
	r = tsys(SYS_nanosleep, (long)&req, 0, 0);
	CHECK(r == 0, "an ignored SIGALRM ended the sleep: %ld", r);
	return 0;
}

int itimer_refusals(void)
{
	struct itimerval nv = { { 0, 0 }, { 1, 0 } }, old, cur;
	CHECK(tsys(SYS_setitimer, ITIMER_VIRTUAL, (long)&nv, 0) == -ENOSYS, "ITIMER_VIRTUAL");
	CHECK(tsys(SYS_getitimer, ITIMER_PROF, (long)&cur, 0) == -ENOSYS, "ITIMER_PROF");
	CHECK(tsys(SYS_setitimer, 5, (long)&nv, 0) == -EINVAL, "an unknown timer");
	CHECK(tsys(SYS_getitimer, ITIMER_REAL, 0, 0) == -EFAULT, "a null getitimer");
	nv.it_value.tv_usec = 1000000;
	CHECK(tsys(SYS_setitimer, ITIMER_REAL, (long)&nv, 0) == -EINVAL, "a microsecond field past a second");
	nv.it_value.tv_usec = 999999, nv.it_value.tv_sec = -1;
	CHECK(tsys(SYS_setitimer, ITIMER_REAL, (long)&nv, 0) == -EINVAL, "a negative second");
	nv.it_value.tv_sec = 1, nv.it_value.tv_usec = 0, nv.it_interval.tv_usec = 1500;
	CHECK(tsys(SYS_setitimer, ITIMER_REAL, (long)&nv, 0) == 0, "a good timer refused");
	CHECK(tsys(SYS_setitimer, ITIMER_REAL, 0, (long)&old) == 0, "a null value refused");
	long left = old.it_value.tv_sec * 1000000L + old.it_value.tv_usec;
	CHECK(left > 500000 && left <= 1000000, "%ld us left of 1 s", left);
	CHECK(old.it_interval.tv_usec == 2000, "1500 us of interval kept as %ld", (long)old.it_interval.tv_usec);
	CHECK(tsys(SYS_getitimer, ITIMER_REAL, (long)&cur, 0) == 0 && !cur.it_value.tv_sec && !cur.it_value.tv_usec,
	      "a null value left the timer armed");
	return 0;
}
