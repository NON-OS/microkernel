/*
 * An exit() made by a thread that did not start the thread still sleeping:
 * the Erlang emulator halts from a scheduler while its main thread waits in
 * select with no end. The kernel lets a thread end only the threads it
 * started (sys.c exit_group), so the sleeper must see the exit under way at
 * its next slice and end itself with the same code.
 */
#define _GNU_SOURCE
#include <linux/futex.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

static volatile int never;
static volatile int woke;

static void *sleeper(void *unused)
{
	(void)unused;
	__nonos_syscall(SYS_futex, (long)&never, FUTEX_WAIT, 0, 0, 0, 0);
	woke = 1;
	return 0;
}

static void *exiter(void *unused)
{
	(void)unused;
	__nonos_syscall(SYS_exit_group, 7, 0, 0, 0, 0, 0);
	return 0;
}

int exit_ends_others(void)
{
	pthread_t s, e;
	CHECK(pthread_create(&s, 0, sleeper, 0) == 0, "no sleeper");
	usleep(100 * 1000);
	CHECK(pthread_create(&e, 0, exiter, 0) == 0 && pthread_join(e, 0) == 0, "no exiter");
	struct timespec until;
	clock_gettime(CLOCK_REALTIME, &until);
	until.tv_sec += 6;    /* past the two-second slice of run.sh */
	CHECK(pthread_timedjoin_np(s, 0, &until) == 0, "the sleeper outlived the exit");
	CHECK(!woke, "the sleeper went on past its wait");
	CHECK(fake_exits == 2 && fake_exit_code == 7, "%ld threads ended, the last with %ld", fake_exits, fake_exit_code);
	return 0;
}
