/*
 * epoll (overlay/src/nonos/epoll.c, epoll_calls.c, epoll_wait.c): the
 * refusals Linux gives, in the order Linux checks them.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <sys/syscall.h>
#include "fake.h"
#include "epoll_tests.h"

int epoll_refusals(void)
{
	int p[2];
	struct epoll_event ev = { .events = EPOLLIN }, out[1];
	long e = ep(SYS_epoll_create1, 0, 0, 0, 0, 0, 0);
	fake_dir("/tmp");
	long f = fs(SYS_openat, AT_FDCWD, (long)"/tmp/e", O_RDWR | O_CREAT, 0644);
	CHECK(e >= 0 && f >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	CHECK(ep(SYS_epoll_create1, 1, 0, 0, 0, 0, 0) == -EINVAL, "an unknown create flag");
	CHECK(ep(SYS_epoll_create, 0, 0, 0, 0, 0, 0) == -EINVAL, "a size of 0");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_ADD, p[0], 0, 0, 0) == -EFAULT, "no event");
	CHECK(ep(SYS_epoll_ctl, 99, EPOLL_CTL_ADD, p[0], (long)&ev, 0, 0) == -EBADF, "a bad set");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_ADD, 98, (long)&ev, 0, 0) == -EBADF, "a bad target");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_ADD, f, (long)&ev, 0, 0) == -EPERM, "a regular file");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_ADD, e, (long)&ev, 0, 0) == -EINVAL, "a set in itself");
	CHECK(ep(SYS_epoll_ctl, p[1], EPOLL_CTL_ADD, p[0], (long)&ev, 0, 0) == -EINVAL, "not a set");
	CHECK(ep(SYS_epoll_ctl, e, 9, p[0], (long)&ev, 0, 0) == -EINVAL, "an unknown op");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_DEL, p[0], 0, 0, 0) == -ENOENT, "delete one not there");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_MOD, p[0], (long)&ev, 0, 0) == -ENOENT, "change one not there");
	CHECK(add(e, p[0], EPOLLIN, 0) == 0 && add(e, p[0], EPOLLIN, 0) == -EEXIST, "added twice");
	ev.events = EPOLLIN | EPOLLEXCLUSIVE;
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_MOD, p[0], (long)&ev, 0, 0) == -EINVAL, "exclusive on a change");
	CHECK(add(e, p[1], EPOLLOUT | EPOLLEXCLUSIVE | EPOLLONESHOT, 0) == -EINVAL, "exclusive with one-shot");
	CHECK(ep(SYS_epoll_ctl, e, EPOLL_CTL_DEL, p[0], 0, 0, 0) == 0, "delete");
	CHECK(wait_ms(e, out, 0, 0) == -EINVAL, "no room for an event");
	CHECK(ep(SYS_epoll_pwait, e, 0, 1, 0, 0, 8) == -EFAULT, "no buffer");
	CHECK(wait_ms(p[0], out, 1, 0) == -EINVAL, "wait on not a set");
	CHECK(wait_ms(97, out, 1, 0) == -EBADF, "wait on a bad descriptor");
	sigset_t mask;
	CHECK(ep(SYS_epoll_pwait, e, (long)out, 1, 0, (long)&mask, 4) == -EINVAL, "a mask of the wrong size");
	char c;
	CHECK(fs(SYS_read, e, (long)&c, 1, 0) == -EINVAL, "an epoll set read");
	return 0;
}
