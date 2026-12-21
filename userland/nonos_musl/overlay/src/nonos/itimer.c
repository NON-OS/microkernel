/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The real interval timer: setitimer and getitimer of ITIMER_REAL, alarm,
 * which musl makes of setitimer, and pause. NONOS delivers no signal to a
 * native process, so the timer is a deadline the library keeps for the
 * process on the monotonic clock. The first thread whose mask lets SIGALRM
 * through to find it passed, as its outermost library entry begins or
 * returns (sig_taken.h), takes SIGALRM as Linux would deliver it, and a
 * wait that thread is in ends with EINTR within a slice. A thread busy
 * outside the library takes it at its next call. ITIMER_VIRTUAL and
 * ITIMER_PROF count CPU time, which no wait here can watch: ENOSYS. The
 * resolution is a millisecond, rounded up.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include "lock.h"
#include "nonos.h"
#include "futex2.h"
#include "threads.h"

/* About 142 000 years: never reached, and far from overflow in a sum. */
#define NEVER_MS (1L << 52)

static volatile int itimer_lock[1];
static long due_ms;   /* the next expiry on the monotonic clock, 0 when disarmed */
static long every_ms; /* the interval, kept when disarmed, as Linux keeps it */

static long refused(int which)
{
	if (which == ITIMER_VIRTUAL || which == ITIMER_PROF) return -ENOSYS;
	return which == ITIMER_REAL ? 0 : -EINVAL;
}

/* The milliseconds of tv, rounded up; -EINVAL for a field Linux refuses. */
static long ms_of(const struct timeval *tv)
{
	if (tv->tv_sec < 0 || tv->tv_usec < 0 || tv->tv_usec >= 1000000) return -EINVAL;
	if (tv->tv_sec >= NEVER_MS / 1000) return NEVER_MS;
	return tv->tv_sec * 1000 + (tv->tv_usec + 999) / 1000;
}

static void tv_of(long ms, struct timeval *tv) { tv->tv_sec = ms / 1000, tv->tv_usec = ms % 1000 * 1000; }

/* Time to the next expiry at now, the lock held: one passed and not yet
 * taken is due at once, and the next of an interval follows it. */
static long left_at(long now)
{
	if (!due_ms) return 0;
	if (due_ms > now) return due_ms - now;
	return every_ms ? every_ms - (now - due_ms) % every_ms : 0;
}

static long set(int which, const struct itimerval *nv, struct itimerval *old)
{
	long value = 0, every = 0, r = refused(which);
	if (r) return r;
	/* A null new value disarms, as Linux takes it. */
	if (nv && ((value = ms_of(&nv->it_value)) < 0 || (every = ms_of(&nv->it_interval)) < 0)) return -EINVAL;
	long now = __nonos_now_mono_ms();
	LOCK(itimer_lock);
	long was_left = left_at(now), was_every = every_ms;
	every_ms = every;
	__atomic_store_n(&due_ms, value ? now + value : 0, __ATOMIC_RELEASE);
	UNLOCK(itimer_lock);
	if (old) tv_of(was_left, &old->it_value), tv_of(was_every, &old->it_interval);
	return 0;
}

static long get(int which, struct itimerval *cur)
{
	long r = refused(which);
	if (r || !cur) return r ? r : -EFAULT;
	long now = __nonos_now_mono_ms();
	LOCK(itimer_lock);
	long left = left_at(now), every = every_ms;
	UNLOCK(itimer_lock);
	tv_of(left, &cur->it_value);
	tv_of(every, &cur->it_interval);
	return 0;
}

hidden int __nonos_alarm_expired(void)
{
	long due = __atomic_load_n(&due_ms, __ATOMIC_ACQUIRE);
	return due && due <= __nonos_now_mono_ms();
}

/* 1 when the timer expired and the caller takes its signal; the timer then
 * waits for the first end of an interval after now, or stops. */
hidden int __nonos_alarm_take(void)
{
	if (!__atomic_load_n(&due_ms, __ATOMIC_ACQUIRE)) return 0;
	long now = __nonos_now_mono_ms();
	LOCK(itimer_lock);
	int took = due_ms && due_ms <= now;
	if (took) {
		long next = every_ms ? due_ms + every_ms * ((now - due_ms) / every_ms + 1) : 0;
		__atomic_store_n(&due_ms, next, __ATOMIC_RELEASE);
	}
	UNLOCK(itimer_lock);
	return took;
}

hidden long __nonos_itimer_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)d; (void)e; (void)f;
	*handled = 1;
	switch (n) {
	case SYS_setitimer: return set(a, (const struct itimerval *)b, (struct itimerval *)c);
	case SYS_getitimer: return get(a, (struct itimerval *)b);
#ifdef SYS_pause
	case SYS_pause:
		while (!__nonos_signal_ends_wait()) __nonos_sleep_ms(CANCEL_SLICE_MS), __nonos_end_if_exiting();
		return -EINTR;
#endif
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
