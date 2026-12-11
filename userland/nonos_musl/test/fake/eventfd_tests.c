/*
 * eventfd (overlay/src/nonos/eventfd.c): the counter a read takes and a
 * write adds to, the semaphore form, the refusals Linux gives, and the
 * wake of a reader, a poll and an epoll wait by a write from another
 * thread, as an event loop is woken through its eventfd.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <stdio.h>
#include <unistd.h>
#include <sys/eventfd.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"
#include "kstat.h"
#include "epoll_tests.h"

long __nonos_event_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

static long efd(long n, long initial, long flags)
{
	int handled = 0;
	return __nonos_event_syscall(n, initial, flags, 0, 0, 0, 0, &handled);
}

static long put(long fd, uint64_t v) { return fs(SYS_write, fd, (long)&v, sizeof v, 0); }
static long get(long fd, uint64_t *v) { return fs(SYS_read, fd, (long)v, sizeof *v, 0); }

int eventfd_counts(void)
{
	uint64_t v = 0;
	struct kstat k;
	long e = efd(SYS_eventfd2, 3, EFD_NONBLOCK | EFD_CLOEXEC);
	CHECK(e >= 0, "eventfd2: %ld", e);
	CHECK(fs(SYS_fcntl, e, F_GETFD, 0, 0) == FD_CLOEXEC, "EFD_CLOEXEC not kept");
	CHECK(fs(SYS_fcntl, e, F_GETFL, 0, 0) == (O_RDWR | O_NONBLOCK), "the flags of the description");
	CHECK(fs(SYS_fstat, e, (long)&k, 0, 0) == 0 && k.st_mode == 0600, "fstat");
	CHECK(get(e, &v) == 8 && v == 3, "the initial value: %llu", (unsigned long long)v);
	CHECK(get(e, &v) == -EAGAIN, "a read of 0 did not say EAGAIN");
	CHECK(put(e, 2) == 8 && put(e, 5) == 8, "write");
	CHECK(get(e, &v) == 8 && v == 7, "two writes read as %llu", (unsigned long long)v);
	CHECK(get(e, &v) == -EAGAIN, "a read left the counter above 0");
	CHECK(fs(SYS_read, e, (long)&v, 7, 0) == -EINVAL, "a read of 7 bytes");
	CHECK(fs(SYS_write, e, (long)&v, 7, 0) == -EINVAL, "a write of 7 bytes");
	CHECK(put(e, UINT64_MAX) == -EINVAL, "a write of 2^64-1");
	CHECK(put(e, UINT64_MAX - 1) == 8, "a write of the most a counter holds");
	CHECK(put(e, 1) == -EAGAIN, "a write past the most did not say EAGAIN");
	CHECK(put(e, 0) == 8, "a write of 0 to a full counter");
	CHECK(get(e, &v) == 8 && v == UINT64_MAX - 1, "the full counter");
	CHECK(efd(SYS_eventfd2, 0, 4) == -EINVAL, "an unknown flag");
	long old = efd(SYS_eventfd, 9, EFD_NONBLOCK);
	CHECK(old >= 0 && fs(SYS_fcntl, old, F_GETFL, 0, 0) == O_RDWR, "eventfd takes no flags");
	CHECK(fs(SYS_lseek, e, 0, SEEK_SET, 0) == -ESPIPE, "a seek");
	return 0;
}

int eventfd_semaphore(void)
{
	uint64_t v = 0;
	long e = efd(SYS_eventfd2, 2, EFD_SEMAPHORE | EFD_NONBLOCK);
	CHECK(e >= 0, "eventfd2: %ld", e);
	CHECK(get(e, &v) == 8 && v == 1, "the first read gave %llu", (unsigned long long)v);
	CHECK(get(e, &v) == 8 && v == 1, "the second read gave %llu", (unsigned long long)v);
	CHECK(get(e, &v) == -EAGAIN, "a third read of a count of 2");
	return 0;
}

static void *later(void *arg)
{
	usleep(20000);
	put(*(long *)arg, 4);
	return 0;
}

int eventfd_wakes(void)
{
	uint64_t v = 0;
	pthread_t t;
	struct epoll_event out[2];
	long e = efd(SYS_eventfd2, 0, 0), set = ep(SYS_epoll_create1, 0, 0, 0, 0, 0, 0);
	CHECK(e >= 0 && set >= 0, "setup");
	struct pollfd p = { e, POLLIN | POLLOUT, 0 };
	CHECK(sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0) == 1 && p.revents == POLLOUT, "an empty counter: %x", p.revents);
	pthread_create(&t, 0, later, &e);
	CHECK(get(e, &v) == 8 && v == 4, "a waiting read: %llu", (unsigned long long)v);
	pthread_join(t, 0);
	p.events = POLLIN;
	pthread_create(&t, 0, later, &e);
	CHECK(sk(SYS_poll, (long)&p, 1, 20000, 0, 0, 0) == 1 && p.revents == POLLIN, "a waiting poll: %x", p.revents);
	pthread_join(t, 0);
	CHECK(get(e, &v) == 8 && v == 4, "the count after the poll");
	CHECK(add(set, e, EPOLLIN, 6) == 0 && wait_ms(set, out, 2, 0) == 0, "an empty counter in a set");
	pthread_create(&t, 0, later, &e);
	CHECK(wait_ms(set, out, 2, -1) == 1 && out[0].events == EPOLLIN && out[0].data.u64 == 6, "a waiting set");
	pthread_join(t, 0);
	CHECK(put(e, UINT64_MAX - 5) == 8, "fill the counter");
	p.events = POLLIN | POLLOUT;
	CHECK(sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0) == 1 && p.revents == POLLIN, "a full counter: %x", p.revents);
	return 0;
}
