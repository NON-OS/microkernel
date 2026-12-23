/*
 * The sliced wait of sig_wait.c: a timed condition wait that ends as it is
 * woken may have taken the wake, so a slice that ends after a wake goes
 * back to the caller; sleeping on lost the write an eventfd poll waited
 * for. A slice with no wake sleeps on, so a missing wake still shows, and
 * a wait ends at its own time limit.
 */
#include <errno.h>
#include <poll.h>
#include <pthread.h>
#include <time.h>
#include <unistd.h>
#include "thread_sig_tests.h"
#include "../../overlay/src/nonos/futex2.h"
#include "../../overlay/src/nonos/threads.h"

static pthread_mutex_t other_m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t other_c = PTHREAD_COND_INITIALIZER;

static long host_ms(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

/* A wake this wait never sees, as one its timed wait took would be. */
static void *wake_other(void *arg)
{
	(void)arg;
	usleep(50000);
	pthread_mutex_lock(&other_m);
	__nonos_cond_wake(&other_c);
	pthread_mutex_unlock(&other_m);
	return 0;
}

int sig_wait_counts_wakes(void)
{
	pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
	pthread_cond_t c = PTHREAD_COND_INITIALIZER;
	pthread_t t;
	fresh_process();
	pthread_mutex_lock(&m);
	pthread_create(&t, 0, wake_other, 0);
	long start = host_ms();
	int r = __nonos_cond_wait_ms(&c, &m, -1, 0);
	long took = host_ms() - start;
	pthread_mutex_unlock(&m);
	pthread_join(t, 0);
	CHECK(r == 0 && took < 2 * CANCEL_SLICE_MS, "a wait after a wake gave %d after %ld ms", r, took);
	return 0;
}

int sig_wait_deadline(void)
{
	pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
	pthread_cond_t c = PTHREAD_COND_INITIALIZER;
	int p[2];
	fresh_process();
	pthread_mutex_lock(&m);
	long start = host_ms();
	int r = __nonos_cond_wait_ms(&c, &m, 50, 0);
	long took = host_ms() - start;
	pthread_mutex_unlock(&m);
	CHECK(r == ETIMEDOUT && took >= 50 && took < CANCEL_SLICE_MS, "a wait of 50 ms gave %d after %ld ms", r, took);
	CHECK(tsys(SYS_pipe2, (long)p, 0, 0) == 0, "pipe2 failed");
	struct pollfd q = { p[0], POLLIN, 0 };
	start = host_ms();
	for (int i = 0; i < 10; i++) CHECK(tsys(SYS_poll, (long)&q, 1, 1) == 0, "a poll of 1 ms");
	took = host_ms() - start;
	CHECK(took < CANCEL_SLICE_MS / 2, "ten polls of 1 ms took %ld ms", took);
	return 0;
}
