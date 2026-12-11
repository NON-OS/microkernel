/*
 * epoll_wait and its forms: the set is copied, the library poll waits on
 * it, and what came ready is copied out, at most maxevents, starting where
 * the last wait stopped so no entry is starved by those before it. epoll
 * and poll bits have the same values on Linux, so they pass through.
 *
 * EPOLLET is taken and answered as level-triggered: an entry is reported
 * whenever it is ready, so no edge is ever lost, and a reader that does
 * not drain is told again. EPOLLONESHOT is kept: a fired entry reports
 * nothing more until EPOLL_CTL_MOD arms it again.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <poll.h>
#include <stdlib.h>
#include <time.h>
#include <sys/syscall.h>
#include "lock.h"
#include "nonos.h"
#include "epoll_set.h"

/* Linux: no more events than fit in INT_MAX bytes. */
#define EP_MAX_EVENTS ((int)(0x7fffffff / sizeof(struct epoll_event)))

/* Take the entry the copy names out of the set, if it is still there. */
static void drop(struct nonos_ofd *ep, const struct ep_entry *c)
{
	struct ep_entry *e = ep_entries(ep);
	for (size_t i = 0; i < ep->list_len; i++) {
		if (e[i].fd != c->fd || e[i].of != c->of) continue;
		for (size_t j = i + 1; j < ep->list_len; j++) e[j - 1] = e[j];
		ep->list_len--;
		return;
	}
}

static struct ep_entry *live(struct nonos_ofd *ep, const struct ep_entry *c)
{
	struct ep_entry *e = ep_entries(ep);
	for (size_t i = 0; i < ep->list_len; i++)
		if (e[i].fd == c->fd && e[i].of == c->of) return &e[i];
	return 0;
}

/* Report what came ready into out; the set is locked. */
static int collect(struct nonos_ofd *ep, struct ep_entry *c, struct pollfd *p,
                   const unsigned char *gone, size_t n, struct epoll_event *out, int max)
{
	int got = 0;
	size_t start = n ? ep->list_pos % n : 0;
	for (size_t k = 0; k < n; k++) {
		size_t i = (start + k) % n;
		if (gone[i]) { drop(ep, &c[i]); continue; }   /* closed or reused since */
		struct ep_entry *e = live(ep, &c[i]);
		if (!e || got == max) continue;
		uint32_t rev = p[i].revents & (e->events | EPOLLERR | EPOLLHUP) & EP_REPORT;
		if (!rev || !(e->events & EP_REPORT)) continue;
		out[got].events = rev;
		out[got].data.u64 = e->data;
		got++;
		if (e->events & EPOLLONESHOT) e->events &= EP_FLAGS;
		ep->list_pos = i + 1;
	}
	return got;
}

static long wait_once(struct nonos_ofd *ep, struct epoll_event *out, int max, long deadline)
{
	LOCK(ep->state_lock);
	size_t n = ep->list_len, room = n ? n : 1;
	struct ep_entry *c = malloc(room * sizeof *c);
	struct pollfd *p = malloc(room * sizeof *p);
	unsigned char *gone = malloc(room);
	if (c && p && gone) for (size_t i = 0; i < n; i++) c[i] = ep_entries(ep)[i];
	UNLOCK(ep->state_lock);
	if (!c || !p || !gone) { free(c); free(p); free(gone); return -ENOMEM; }
	for (size_t i = 0; i < n; i++) {
		struct nonos_ofd *now = __nonos_fd_get(c[i].fd);
		gone[i] = now != c[i].of;
		if (now) __nonos_ofd_put(now);
		int armed = !gone[i] && (c[i].events & EP_REPORT);
		p[i] = (struct pollfd){ armed ? c[i].fd : -1, (short)(c[i].events & EP_REPORT), 0 };
	}
	struct timespec ts, *tp = 0;
	if (deadline >= 0) {
		long left = deadline - __nonos_now_mono_ms();
		if (left < 0) left = 0;
		ts = (struct timespec){ left / 1000, left % 1000 * 1000000 };
		tp = &ts;
	}
	int h;
	long rc = __nonos_poll_syscall(SYS_ppoll, (long)p, n, (long)tp, 0, 8, 0, &h);
	if (rc >= 0) {
		LOCK(ep->state_lock);
		rc = collect(ep, c, p, gone, n, out, max);
		UNLOCK(ep->state_lock);
	}
	free(c);
	free(p);
	free(gone);
	return rc;
}

hidden long __nonos_epoll_wait(int epfd, struct epoll_event *out, int max, long deadline)
{
	if (max <= 0 || max > EP_MAX_EVENTS) return -EINVAL;
	if (!out) return -EFAULT;
	struct nonos_ofd *ep = __nonos_fd_get(epfd);
	if (!ep) return -EBADF;
	long rc = -EINVAL;
	while (ep->kind == K_EPOLL) {
		rc = wait_once(ep, out, max, deadline);
		/* Ready entries all gone between the poll and the copy: wait on. */
		if (rc != 0 || (deadline >= 0 && __nonos_now_mono_ms() >= deadline)) break;
	}
	__nonos_ofd_put(ep);
	return rc;
}
