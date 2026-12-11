/* The futex of the fake kernel (fake_futex.c). */
#ifndef FAKE_FUTEX_H
#define FAKE_FUTEX_H

/* MK_FUTEX_WAIT and MK_FUTEX_WAKE, as fake.c hands them over. */
long fake_futex(long n, long a, long b, long c);
/* MK_FUTEX_WAIT calls: a wait woken at once makes one. */
extern long fake_futex_waits;
/* Run once, by the next MK_FUTEX_WAIT, after the library made the call and
 * before the caller sleeps: what another thread does in that gap. */
extern void (*fake_before_futex_wait)(void);
/* Run by every MK_FUTEX_WAKE, after it woke the waiters on word and before
 * the waker goes on: what a waiter does while the waker is held there. */
extern void (*fake_after_futex_wake)(void *word);

#endif
