/*
 * The futex of the fake kernel, on the futex of this host: MK_FUTEX_WAIT
 * sleeps while the word holds the value (a, b) for at most c ms (0: no
 * end), MK_FUTEX_WAKE wakes every waiter on the word and answers how many.
 * A test can run code in the gap between the call and the sleep
 * (fake_before_futex_wait), where a wake must not be lost, and after each
 * wake (fake_after_futex_wake), before the waker goes on.
 */
#define _GNU_SOURCE
#include <limits.h>
#include <linux/futex.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>
#include "fake.h"

void (*fake_before_futex_wait)(void);
void (*fake_after_futex_wake)(void *word);

long fake_futex(long n, long a, long b, long c)
{
	if (n == MK_FUTEX_WAKE) {
		long woken = syscall(SYS_futex, (int *)a, FUTEX_WAKE_PRIVATE, INT_MAX, 0, 0, 0);
		void (*after)(void *) = __atomic_load_n(&fake_after_futex_wake, __ATOMIC_SEQ_CST);
		if (after) after((void *)a);
		return woken;
	}
	struct timespec ts = { c / 1000, c % 1000 * 1000000 };
	__atomic_fetch_add(&fake_futex_waits, 1, __ATOMIC_SEQ_CST);
	void (*gap)(void) = __atomic_exchange_n(&fake_before_futex_wait, 0, __ATOMIC_SEQ_CST);
	if (gap) gap();
	syscall(SYS_futex, (int *)a, FUTEX_WAIT_PRIVATE, (int)b, c ? &ts : 0, 0, 0);
	return 0;
}

/* The need_locks of musl, as include/lock.h reads it: 1, every LOCK takes
 * its lock, until a test plays the last thread but one leaving. */
volatile int fake_need_locks = 1;

/* The libc of musl, as include/libc.h names it: the thread pointer is set,
 * but in thread_signal_none_before_tls. */
#include "libc.h"
struct fake_libc_state fake_libc_state = { 1 };
