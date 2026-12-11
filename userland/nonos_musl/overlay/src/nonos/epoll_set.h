/*
 * The interest list of an epoll set (epoll.c, epoll_wait.c).
 *
 * The set is a K_EPOLL description. Its entries live in the list buffer of
 * the description, list_len of them, under its state_lock, so its release
 * frees them as it frees a listing (fd.c, ofd_release). Each
 * entry names the descriptor and the description it held when added: a
 * descriptor closed or reused since no longer names that description, and
 * the entry is dropped at the next wait, as Linux drops the entry of a file
 * whose last reference is gone.
 */
#ifndef NONOS_EPOLL_SET_H
#define NONOS_EPOLL_SET_H

#include <stdint.h>
#include <sys/epoll.h>
#include "fd.h"

struct ep_entry {
	int fd;
	uint32_t events;          /* as asked; a fired one-shot keeps its flags alone */
	uint64_t data;
	struct nonos_ofd *of;     /* identity only: no reference is held */
};

static inline struct ep_entry *ep_entries(struct nonos_ofd *o)
{
	return (struct ep_entry *)o->list;
}

/* The epoll bits a wait reports, and those poll can be asked for. */
#define EP_REPORT (EPOLLIN | EPOLLOUT | EPOLLPRI | EPOLLERR | EPOLLHUP | EPOLLRDHUP \
		| EPOLLRDNORM | EPOLLRDBAND | EPOLLWRNORM | EPOLLWRBAND | EPOLLMSG)
#define EP_FLAGS (EPOLLET | EPOLLONESHOT | EPOLLWAKEUP | EPOLLEXCLUSIVE)

/* epoll.c: epoll_create1 and epoll_ctl. */
long __nonos_ep_create(int flags);
long __nonos_ep_ctl(int epfd, int op, int fd, const struct epoll_event *ev);

/* epoll_wait.c: wait on the set until deadline (ms of the monotonic clock,
 * -1 for none) and copy out at most max events. */
long __nonos_epoll_wait(int epfd, struct epoll_event *out, int max, long deadline);

#endif
