/*
 * epoll (overlay/src/nonos/epoll*.c): a timerfd watched with EPOLLET as the
 * Zig std "timer" test watches it, one-shot entries that stay quiet until
 * armed again, level reports and the turn taken between ready entries, a
 * descriptor closed and reused dropped from the set.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/syscall.h>
#include <sys/timerfd.h>
#include "fake.h"

#include "epoll_tests.h"

int epoll_timer(void)
{
	long e = ep(SYS_epoll_create1, 0, 0, 0, 0, 0, 0);
	CHECK(e >= 0, "epoll_create1: %ld", e);
	long t = ep(SYS_timerfd_create, CLOCK_MONOTONIC, 0, 0, 0, 0, 0);
	CHECK(t >= 0, "timerfd_create: %ld", t);
	struct itimerspec it = { { 0, 2000000 }, { 0, 2000000 } };
	CHECK(ep(SYS_timerfd_settime, t, 0, (long)&it, 0, 0, 0) == 0, "timerfd_settime");
	CHECK(add(e, t, EPOLLIN | EPOLLOUT | EPOLLET, 77) == 0, "add the timer");
	struct epoll_event out[8];
	long n = wait_ms(e, out, 8, -1);
	CHECK(n == 1 && (out[0].events & EPOLLIN) && out[0].data.u64 == 77, "wait: %ld", n);
	CHECK(!(out[0].events & EPOLLOUT), "a timer was reported writable");
	struct epoll_event once = { .events = EPOLLIN | EPOLLONESHOT, .data.u64 = 5 };
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_MOD, t, (long)&once, 0, 0) == 0, "mod to one-shot");
	CHECK(wait_ms(e, out, 8, -1) == 1 && out[0].data.u64 == 5, "the one shot");
	CHECK(wait_ms(e, out, 8, 30) == 0, "a fired one-shot reported again");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_MOD, t, (long)&once, 0, 0) == 0, "arm again");
	CHECK(wait_ms(e, out, 8, -1) == 1, "the one-shot armed again was not reported");
	CHECK(ep(SYS_close, t, 0, 0, 0, 0, 0) == 0 && ep(SYS_close, e, 0, 0, 0, 0, 0) == 0, "close");
	return 0;
}

int epoll_level_turns(void)
{
	int p[2], q[2];
	long e = ep(SYS_epoll_create, 1, 0, 0, 0, 0, 0);
	CHECK(e >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0 && fs(SYS_pipe2, (long)q, 0, 0, 0) == 0, "setup");
	CHECK(add(e, p[0], EPOLLIN, 1) == 0 && add(e, q[0], EPOLLIN, 2) == 0, "add both");
	struct epoll_event out[2];
	CHECK(wait_ms(e, out, 2, 0) == 0, "an empty pipe reported");
	CHECK(fs(SYS_write, p[1], (long)"a", 1, 0) == 1 && fs(SYS_write, q[1], (long)"b", 1, 0) == 1, "write");
	CHECK(wait_ms(e, out, 1, 0) == 1, "first");
	uint64_t first = out[0].data.u64;
	CHECK(wait_ms(e, out, 1, 0) == 1 && out[0].data.u64 != first, "the second ready entry waited behind the first");
	CHECK(wait_ms(e, out, 2, 0) == 2, "level: an unread pipe not reported again");
	return 0;
}

int epoll_closed_dropped(void)
{
	int p[2], q[2];
	long e = ep(SYS_epoll_create1, EPOLL_CLOEXEC, 0, 0, 0, 0, 0);
	CHECK(e >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	CHECK(add(e, p[0], EPOLLIN, 1) == 0, "add");
	CHECK(fs(SYS_close, p[0], 0, 0, 0) == 0 && fs(SYS_close, p[1], 0, 0, 0) == 0, "close");
	CHECK(fs(SYS_pipe2, (long)q, 0, 0, 0) == 0 && q[0] == p[0], "the number was not reused");
	CHECK(fs(SYS_write, q[1], (long)"x", 1, 0) == 1, "write");
	struct epoll_event out[2];
	CHECK(wait_ms(e, out, 2, 0) == 0, "a closed descriptor reported through its reused number");
	CHECK(add(e, q[0], EPOLLIN, 2) == 0, "the new description refused as already there");
	CHECK(wait_ms(e, out, 2, 0) == 1 && out[0].data.u64 == 2, "the new entry");
	return 0;
}
