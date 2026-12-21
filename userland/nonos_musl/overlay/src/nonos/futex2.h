/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What the futex2 calls (futex2.c, futex_waitv.c) share with the futex of
 * sys.c: the flag bits, the futex_waitv entry, the wake count of a word and
 * the sleep on a count.
 */
#ifndef NONOS_FUTEX2_H
#define NONOS_FUTEX2_H

#include <stdint.h>
#include <time.h>

#ifndef FUTEX2_SIZE_MASK
#define FUTEX2_SIZE_MASK 3
#define FUTEX2_SIZE_U32 2
#define FUTEX2_NUMA 4
#define FUTEX2_PRIVATE 128
#endif

/* A sleep is a cancellation point: it is taken in slices of at most this,
 * so a cancelled thread wakes within one. The host tests make it longer,
 * to tell a wait the cancel woke from one its slice ended. */
#ifndef CANCEL_SLICE_MS
#define CANCEL_SLICE_MS 20
#endif

/* struct futex_waitv of Linux: a value, the address of its word, the flags
 * of the word, and a field that must be 0. */
struct nonos_waitv { uint64_t val, uaddr; uint32_t flags, reserved; };

/* sys.c: the count of wakes a word shares with the words of its slot; a
 * wake of a word, which answers how many waiters it ended, at most n; the
 * sleep on a count until it differs from seen (0), a monotonic ms deadline
 * (-ETIMEDOUT, -1 for none) or a cancel (-EINTR); and the futex call. */
hidden unsigned *__nonos_wake_slot(volatile int *uaddr);
hidden long __nonos_futex_wake(volatile int *uaddr, int n);
/* futex_wake_op.c: FUTEX_WAKE_OP, with the arguments of the futex call. */
hidden long __nonos_futex_wake_op(volatile int *uaddr, int nr, int nr2, volatile int *uaddr2, int encoded);
hidden long __nonos_futex_wait_until(unsigned *slot, unsigned seen, long deadline, int cancellable);
hidden long __nonos_do_futex(volatile int *uaddr, int op, int val, const struct timespec *to,
                             int *uaddr2, int val3);

/* futex2.c */
hidden long __nonos_futex2_wake(volatile int *uaddr, unsigned long mask, int nr, unsigned flags);
hidden long __nonos_futex2_wait(volatile int *uaddr, unsigned long val, unsigned long mask,
                                unsigned flags, const struct timespec *at, long clockid);
hidden long __nonos_futex2_requeue(const struct nonos_waitv *v, unsigned flags, int nr_wake, int nr_requeue);

/* futex_waitv.c: the call, and the futex_waitv waiters a wake counted in
 * slot ends, which the wake tells here after it counted. */
hidden long __nonos_futex_waitv(const struct nonos_waitv *v, unsigned nr, unsigned flags,
                                const struct timespec *at, long clockid);
hidden long __nonos_waitv_woken(const unsigned *slot);

#endif
