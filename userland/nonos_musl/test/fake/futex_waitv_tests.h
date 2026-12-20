/* futex_waitv test helpers shared by the futex_waitv_*tests.c files. */
#ifndef FUTEX_WAITV_TESTS_H
#define FUTEX_WAITV_TESTS_H

#include <stdint.h>
#include <sys/syscall.h>
#include <time.h>
#include "futex2_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);
int __nonos_thread_reserve(unsigned *gen);
void __nonos_thread_named(int i, unsigned gen, uint32_t tid, uint32_t spawner);

/* The entry __clone gives a thread, for one these tests start with pthread. */
static inline void known_thread(uint32_t tid)
{
	unsigned gen;
	int i = __nonos_thread_reserve(&gen);
	if (i > 0) __nonos_thread_named(i, gen, tid, 0);
}

struct waitv { uint64_t val, uaddr; uint32_t flags, reserved; };
#define ENTRY(word, val, flags) { (val), (uintptr_t)(word), (flags), 0 }

static inline long fwaitv(struct waitv *v, long nr, long flags, struct timespec *at, long clk)
{
	return __nonos_syscall(SYS_futex_waitv, (long)v, nr, flags, (long)at, clk, 0);
}

/* futex_wake (futex2) of up to nr waiters on word: how many it ended. */
static inline long fwake(int *word, long nr)
{
	return __nonos_syscall(SYS_futex_wake, (long)word, 1, nr, U32 | PRIV, 0, 0);
}

static inline long mono_ms(void)
{
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

static inline struct timespec in_ms(clockid_t clk, long ms)
{
	struct timespec t;
	clock_gettime(clk, &t);
	t.tv_nsec += ms * 1000000;
	t.tv_sec += t.tv_nsec / 1000000000;
	t.tv_nsec %= 1000000000;
	return t;
}

int futex_waitv_checks(void), futex_waitv_times(void);            /* futex_waitv_tests.c */
int futex_waitv_woken(void), futex_waitv_shared_count(void);      /* futex_waitv_wake_tests.c */
int futex_waitv_cancelled(void);
int futex_waitv_gap_wake(void), futex_waitv_exit_wake(void);      /* futex_waitv_gap_tests.c */
int futex_waitv_wake_at_deadline(void);
int futex_waitv_races(void);                                      /* futex_waitv_race_tests.c */
int futex_waitv_compare_last(void), futex_waitv_count_first(void); /* futex_waitv_order_tests.c */
int futex_waitv_other_wake(void), futex_waitv_async_cancel(void); /* futex_waitv_stay_tests.c */

#define WAITV_TESTS \
	{ "futex_waitv_checks", futex_waitv_checks }, \
	{ "futex_waitv_times", futex_waitv_times }, \
	{ "futex_waitv_woken", futex_waitv_woken }, \
	{ "futex_waitv_shared_count", futex_waitv_shared_count }, \
	{ "futex_waitv_cancelled", futex_waitv_cancelled }, \
	{ "futex_waitv_gap_wake", futex_waitv_gap_wake }, \
	{ "futex_waitv_exit_wake", futex_waitv_exit_wake }, \
	{ "futex_waitv_wake_at_deadline", futex_waitv_wake_at_deadline }, \
	{ "futex_waitv_races", futex_waitv_races }, \
	{ "futex_waitv_compare_last", futex_waitv_compare_last }, \
	{ "futex_waitv_count_first", futex_waitv_count_first }, \
	{ "futex_waitv_other_wake", futex_waitv_other_wake }, \
	{ "futex_waitv_async_cancel", futex_waitv_async_cancel },

#endif
