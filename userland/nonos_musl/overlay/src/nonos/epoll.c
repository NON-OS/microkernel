/*
 * epoll on NONOS: the set is kept in this process and a wait is answered by
 * the library poll (epoll_wait.c), so a set watches what poll can: pipes,
 * Unix and network sockets, timerfds, eventfds, the console. A regular file, a
 * directory or a memory device has no readiness to watch and is refused
 * with EPERM, as Linux refuses a file without a poll operation; so is
 * another epoll set, which this set cannot look inside. The refusals come
 * in the order Linux checks them: the event, then each descriptor, then
 * the kind of each, then the operation.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include "lock.h"
#include "nonos.h"
#include "epoll_set.h"

hidden long __nonos_ep_create(int flags)
{
	if (flags & ~EPOLL_CLOEXEC) return -EINVAL;
	struct nonos_ofd *o = __nonos_ofd_new(K_EPOLL);
	if (!o) return -ENOMEM;
	o->flags = O_RDWR;
	long rc = __nonos_fd_install(o, 0, flags & EPOLL_CLOEXEC);
	if (rc < 0) __nonos_ofd_put(o);
	return rc;
}

static int watchable(int kind)
{
	return kind != K_FILE && kind != K_DIR && kind != K_NULL && kind != K_EPOLL;
}

/* EPOLLEXCLUSIVE goes with these alone, and never on a change. */
#define EXCLUSIVE_OK (EPOLLIN | EPOLLOUT | EPOLLERR | EPOLLHUP | EPOLLWAKEUP | EPOLLET | EPOLLEXCLUSIVE)

static long ep_apply(struct nonos_ofd *ep, int op, int fd, struct nonos_ofd *t, const struct epoll_event *ev)
{
	struct ep_entry *e = ep_entries(ep);
	size_t i, n = ep->list_len;
	for (i = 0; i < n && !(e[i].fd == fd && e[i].of == t); i++);
	switch (op) {
	case EPOLL_CTL_ADD: {
		if (i < n) return -EEXIST;
		struct ep_entry *g = realloc(e, (n + 1) * sizeof *e);
		if (!g) return -ENOMEM;
		g[n] = (struct ep_entry){ fd, ev->events & (EP_REPORT | EP_FLAGS), ev->data.u64, t };
		ep->list = (unsigned char *)g;
		ep->list_len = n + 1;
		return 0;
	}
	case EPOLL_CTL_MOD:
		if (i == n) return -ENOENT;
		if (e[i].events & EPOLLEXCLUSIVE) return -EINVAL;
		e[i].events = ev->events & (EP_REPORT | EP_FLAGS);
		e[i].data = ev->data.u64;
		return 0;
	case EPOLL_CTL_DEL:
		if (i == n) return -ENOENT;
		memmove(e + i, e + i + 1, (n - i - 1) * sizeof *e);
		ep->list_len = n - 1;
		return 0;
	}
	return -EINVAL;
}

hidden long __nonos_ep_ctl(int epfd, int op, int fd, const struct epoll_event *ev)
{
	if (op != EPOLL_CTL_DEL && !ev) return -EFAULT;
	struct nonos_ofd *ep = __nonos_fd_get(epfd);
	if (!ep) return -EBADF;
	struct nonos_ofd *t = __nonos_fd_get(fd);
	long rc;
	if (!t) rc = -EBADF;
	else if (!watchable(t->kind) && !(t->kind == K_EPOLL && epfd == fd)) rc = -EPERM;
	else if (ep->kind != K_EPOLL || epfd == fd) rc = -EINVAL;
	else if (op == EPOLL_CTL_MOD && (ev->events & EPOLLEXCLUSIVE)) rc = -EINVAL;
	else if (op == EPOLL_CTL_ADD && (ev->events & EPOLLEXCLUSIVE) && (ev->events & ~EXCLUSIVE_OK))
		rc = -EINVAL;
	else {
		LOCK(ep->state_lock);
		rc = ep_apply(ep, op, fd, t, ev);
		UNLOCK(ep->state_lock);
	}
	if (t) __nonos_ofd_put(t);
	__nonos_ofd_put(ep);
	return rc;
}
