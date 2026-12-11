/*
 * The two orders that keep a wake from being lost in futex_waitv, each
 * with the wake put exactly where the other order would lose it. The
 * waiter compares its words last: a wake made as it reads a word (the word
 * is on a page that faults on its first read, and the fault makes the
 * wake) finds it watching and is answered at once. The waker counts in the
 * word before it tells the watchers: a waiter told is held to have looked
 * again before the waker goes on (fake_after_futex_wake), and it has the
 * count by then. A slice is two seconds here (run.sh).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <sys/mman.h>
#include "fake.h"
#include "futex_waitv_tests.h"

unsigned *__nonos_wake_slot(volatile int *uaddr);

static int first, second, *page;
static long woken, result, ended_at;

static void wake_on_fault(int sig)
{
	(void)sig;
	mprotect(page, 4096, PROT_READ | PROT_WRITE);
	woken = fwake(page, 1);
}

int futex_waitv_compare_last(void)
{
	page = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
	CHECK(page != MAP_FAILED, "no page for the word");
	struct waitv v[2] = { ENTRY(&first, 0, U32), ENTRY(page, 0, U32) };
	struct sigaction act = { .sa_handler = wake_on_fault }, was;
	struct timespec at = in_ms(CLOCK_MONOTONIC, 300);
	woken = -1;
	sigaction(SIGSEGV, &act, &was);
	mprotect(page, 4096, PROT_NONE);
	long r = fwaitv(v, 2, 0, &at, CLOCK_MONOTONIC);
	sigaction(SIGSEGV, &was, 0);
	CHECK(woken == 1, "the wake made as the word was read found %ld watchers", woken);
	CHECK(r == 1, "the wait answered %ld, not the word woken as it was read", r);
	return 0;
}

static void *waiter(void *p)
{
	(void)p;
	struct waitv v[2] = { ENTRY(&first, 0, U32), ENTRY(&second, 0, U32) };
	result = fwaitv(v, 2, 0, 0, 0);
	__atomic_store_n(&ended_at, mono_ms(), __ATOMIC_SEQ_CST);
	return 0;
}

/* Hold the waker that told the watchers until the waiter sleeps again, or
 * 300 ms: the wake of the count of the word itself wakes no watcher. */
static void until_waiter_looked(void *word)
{
	if (word == __nonos_wake_slot(&second)) return;
	long before = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST), t0 = mono_ms();
	while (__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) == before && mono_ms() - t0 < 300) sched_yield();
}

int futex_waitv_count_first(void)
{
	pthread_t t;
	long before = __atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST);
	pthread_create(&t, 0, waiter, 0);
	while (__atomic_load_n(&fake_futex_waits, __ATOMIC_SEQ_CST) == before) sched_yield();
	nanosleep(&(struct timespec){ 0, 30000000 }, 0);
	__atomic_store_n(&fake_after_futex_wake, until_waiter_looked, __ATOMIC_SEQ_CST);
	long t0 = mono_ms(), r = fwake(&second, 1);
	__atomic_store_n(&fake_after_futex_wake, 0, __ATOMIC_SEQ_CST);
	pthread_join(t, 0);
	CHECK(r == 1 && result == 1, "%ld woken, the wait answered %ld", r, result);
	long took = __atomic_load_n(&ended_at, __ATOMIC_SEQ_CST) - t0;
	CHECK(took < 1000, "the waiter told before the count saw it after %ld ms: at its slice", took);
	return 0;
}
