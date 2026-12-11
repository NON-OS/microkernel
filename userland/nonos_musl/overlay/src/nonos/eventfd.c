/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * eventfd: a 64-bit counter read and written as a descriptor, kept in this
 * process. NONOS has no kernel object for it and needs none: a spawned
 * program inherits no descriptor (fd.h), so every reader and writer of a
 * counter is a thread of this process. A write adds to the counter, a read
 * takes it all, or one at a time with EFD_SEMAPHORE, and each wakes the
 * other side and any poll asleep on the descriptor (poll.c).
 *
 * The answers are the ones Linux gives: a buffer under 8 bytes is EINVAL,
 * so is writing the value 2^64-1; the counter holds at most 2^64-2, and a
 * write past that waits for a read, or is EAGAIN on a non-blocking
 * descriptor, as is a read of a counter at 0.
 */
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <stdint.h>
#include <string.h>
#include <sys/eventfd.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"

/* One lock for every counter: a change wakes those waiting on any. */
static pthread_mutex_t event_m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t event_c = PTHREAD_COND_INITIALIZER;

/* The most a counter holds. */
#define EV_MAX (UINT64_MAX - 1)

static long ev_create(unsigned int initial, int flags)
{
	if (flags & ~(EFD_SEMAPHORE | EFD_NONBLOCK | EFD_CLOEXEC)) return -EINVAL;
	struct nonos_ofd *o = __nonos_ofd_new(K_EVENT);
	if (!o) return -ENOMEM;
	o->flags = O_RDWR | (flags & EFD_NONBLOCK ? O_NONBLOCK : 0);
	o->ev_count = initial;
	o->ev_sem = !!(flags & EFD_SEMAPHORE);
	long rc = __nonos_fd_install(o, 0, flags & EFD_CLOEXEC);
	if (rc < 0) __nonos_ofd_put(o);
	return rc;
}

/* Wait under event_m until the counter can move, or say EAGAIN. */
static long ev_wait(struct nonos_ofd *o)
{
	if (ofd_flags(o) & O_NONBLOCK) return -EAGAIN;
	__nonos_cond_wait(&event_c, &event_m, 0);
	return 0;
}

/* The change is made: wake the other side, then any poll asleep. */
static long ev_done(void)
{
	pthread_cond_broadcast(&event_c);
	pthread_mutex_unlock(&event_m);
	__nonos_ready_changed();
	return sizeof(uint64_t);
}

/* read(2): the counter as a u64 and the counter back to 0, or 1 and the
 * counter one lower with EFD_SEMAPHORE; waits while the counter is 0. */
hidden long __nonos_event_read(struct nonos_ofd *o, void *buf, size_t len)
{
	if (len < sizeof(uint64_t)) return -EINVAL;
	pthread_mutex_lock(&event_m);
	while (!o->ev_count) {
		long rc = ev_wait(o);
		if (rc) { pthread_mutex_unlock(&event_m); return rc; }
	}
	uint64_t got = o->ev_sem ? 1 : o->ev_count;
	o->ev_count -= got;
	memcpy(buf, &got, sizeof got);
	return ev_done();
}

/* write(2): add a u64 to the counter; waits while the sum does not fit. */
hidden long __nonos_event_write(struct nonos_ofd *o, const void *buf, size_t len)
{
	uint64_t add;
	if (len < sizeof add) return -EINVAL;
	memcpy(&add, buf, sizeof add);
	if (add == UINT64_MAX) return -EINVAL;
	pthread_mutex_lock(&event_m);
	while (add > EV_MAX - o->ev_count) {
		long rc = ev_wait(o);
		if (rc) { pthread_mutex_unlock(&event_m); return rc; }
	}
	o->ev_count += add;
	return ev_done();
}

/* For poll: readable above 0, writable while a write of 1 fits. */
hidden int __nonos_event_ready(struct nonos_ofd *o)
{
	pthread_mutex_lock(&event_m);
	uint64_t count = o->ev_count;
	pthread_mutex_unlock(&event_m);
	return (count ? POLLIN : 0) | (count < EV_MAX ? POLLOUT : 0);
}

hidden long __nonos_event_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)c; (void)d; (void)e; (void)f;
	*handled = 1;
	switch (n) {
#ifdef SYS_eventfd
	case SYS_eventfd:  return ev_create(a, 0);
#endif
	case SYS_eventfd2: return ev_create(a, b);
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
