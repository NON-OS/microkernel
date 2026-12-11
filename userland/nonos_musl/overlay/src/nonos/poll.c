/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * poll, ppoll, select and pselect over the descriptors of the library.
 *
 * Each kind answers its own readiness: pipes and Unix sockets exactly, from
 * their buffers (pipe.c); files, directories and /dev/null are always ready,
 * as regular files are on Linux; stdout is always writable; stdin is ready
 * when a non-blocking read finds input, which the library keeps for the next
 * read (fd.c); a net.sockets descriptor asks the service (sock.c).
 *
 * The wait: every change to something in this process that a poll could be
 * waiting on (bytes into or out of a pipe, an end closed) announces itself
 * here, and a poll asleep on that wakes at once. The network announces
 * itself too where net.sockets has WATCH and ARM (the readiness design of
 * branch net-sockets-readiness-serve): a poll that has to wait on sockets has the service
 * ring its thread, and sleeps in its own inbox until a doorbell, the end
 * of its time, or a local change (sent to that inbox as well) wakes it.
 * The input of the console, the output of a child, a socket the service will not
 * watch, and every socket under a service with no WATCH have no such
 * announcement: while a poll waits on any of them it looks again every few
 * milliseconds, at most POLL_SLICE_MS.
 *
 * A doorbell lands in the inbox of the thread, and the kernel drops whatever
 * lands there while the thread waits on the reply of a call, so a poll that
 * has made calls since it last heard sends ARM(0) before it sleeps: the
 * service then hands back anything a lost doorbell carried.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <sys/select.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"

hidden int __nonos_sock_watch(struct nonos_ofd *, int, uint64_t, uint32_t, int *);
hidden void __nonos_sock_unwatch(struct nonos_ofd *);
hidden long __nonos_sock_arm(void *, size_t);
hidden int __nonos_sock_bits(struct nonos_ofd *, unsigned);

/* How long a poll watching the console or the network sleeps before it
 * looks again: the longest it can be late to see such a change. */
#define POLL_SLICE_MS 5

static pthread_mutex_t ready_m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t ready_c = PTHREAD_COND_INITIALIZER;
static unsigned long ready_seq;      /* changes so far, under ready_m */
static int pollers;                  /* polls between checking and sleeping */

/* Threads asleep in their own inbox (the watched wait below), under
 * ready_m: a change is sent to each, as the condition wakes the others.
 * One that finds no room here looks again every POLL_SLICE_MS instead. */
#define INBOX_SLEEPERS 32
static uint32_t inbox_sleeper[INBOX_SLEEPERS];
/* Whether a thread can send to the threads of its own process (MkIpcSendToPid
 * to the pid of a peer-listed capsule is refused): 0 not yet seen, 1 seen
 * to work, -1 refused. Until it is seen to work, a wait that a local
 * change should end looks again every POLL_SLICE_MS as well. */
static int wake_sends;

static const unsigned char wake_msg[4] = { 'N', 'W', 'A', 'K' };

/* Called after the change: a poll that checked before it sleeps until this
 * moves ready_seq; one that checks after sees the change itself. With no
 * poll asleep, the cost is one atomic load. */
hidden void __nonos_ready_changed(void)
{
	if (!__atomic_load_n(&pollers, __ATOMIC_SEQ_CST)) return;
	uint32_t to[INBOX_SLEEPERS];
	int n = 0;
	pthread_mutex_lock(&ready_m);
	ready_seq++;
	pthread_cond_broadcast(&ready_c);
	for (int i = 0; i < INBOX_SLEEPERS; i++)
		if (inbox_sleeper[i]) to[n++] = inbox_sleeper[i];
	pthread_mutex_unlock(&ready_m);
	/* A sleeper registered after the lock above saw ready_seq move and
	 * does not sleep; one registered before is sent this. */
	for (int i = 0; i < n; i++) {
		long r = __nonos_trap(MK_IPC_SEND_PID, to[i], (long)wake_msg, sizeof wake_msg, 0, 0, 0);
		if (r == 0) __atomic_store_n(&wake_sends, 1, __ATOMIC_RELAXED);
		else if (r == -EPERM || r == -EACCES) __atomic_store_n(&wake_sends, -1, __ATOMIC_RELAXED);
	}
}

/* What a check learned about waiting on what it checked (or-ed into
 * *remote): R_LOOK, something only looking again will see change; R_TOLD,
 * something whose change __nonos_ready_changed announces; R_CALLED, a
 * service call was made, which may have cost the thread a doorbell. */
enum { R_LOOK = 1, R_TOLD = 2, R_CALLED = 4 };

/* The soonest a timer among them is due, in ms (-1: none): a poll sleeps
 * no longer. */
static void due_min(long *due, long ms)
{
	if (ms >= 0 && (*due < 0 || ms < *due)) *due = ms;
}

/* Each descriptor events now, and how a wait on it learns of a change:
 * remote says how, *due when a timer among them next expires. */
static int ready(int fd, int events, int *remote, long *due)
{
	extern hidden int __nonos_sock_ready(struct nonos_ofd *);
	extern hidden int __nonos_console_ready(void);
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return POLLNVAL;
	int rev = 0;
	switch (o->kind) {
	case K_FILE: case K_DIR: case K_NULL:
		rev = POLLIN | POLLOUT;
		break;
	case K_STDOUT:
		rev = POLLOUT;
		break;
	case K_STDIN: case K_TTY:
		*remote |= R_LOOK;
		if (o->kind == K_TTY) rev = POLLOUT;
		if (events & POLLIN) {
			int r = __nonos_console_ready();
			if (r > 0) rev |= POLLIN;
			else if (r < 0) rev |= POLLIN | POLLHUP;  /* closed: a read ends at once */
		}
		break;
	case K_PIPE_R:
		*remote |= __nonos_pipe_remote(o->pipe) ? R_LOOK : R_TOLD;
		if (__nonos_pipe_readable(o->pipe)) rev |= POLLIN;
		if (__nonos_pipe_hung_up(o->pipe, 1)) rev |= POLLHUP;
		break;
	case K_PIPE_W:
		*remote |= __nonos_pipe_remote(o->pipe) ? R_LOOK : R_TOLD;
		if (__nonos_pipe_writable(o->pipe)) rev |= POLLOUT;
		if (__nonos_pipe_hung_up(o->pipe, 0)) rev |= POLLERR;
		break;
	case K_UNIX:
		*remote |= R_TOLD;
		if (!o->pipe) { rev = POLLOUT | POLLHUP; break; }   /* never connected */
		if (__atomic_load_n(&o->shut_rd, __ATOMIC_ACQUIRE) || __nonos_pipe_readable(o->pipe))
			rev |= POLLIN;
		if (__nonos_pipe_hung_up(o->pipe, 1)) rev |= POLLRDHUP;
		if (!__atomic_load_n(&o->shut_wr, __ATOMIC_ACQUIRE) && __nonos_pipe_writable(o->tx)) {
			if (__nonos_pipe_hung_up(o->tx, 0)) rev |= POLLERR;
			else rev |= POLLOUT;
		}
		if ((rev & POLLRDHUP) && __nonos_pipe_hung_up(o->tx, 0)) rev |= POLLHUP;
		break;
	case K_SOCKET:
		*remote |= R_LOOK | R_CALLED;
		rev = __nonos_sock_ready(o);
		break;
	case K_TIMER: {
		long ms = __nonos_timer_due(o);
		if (ms == 0) rev = POLLIN;
		else due_min(due, ms);
		break;
	}
	}
	__nonos_ofd_put(o);
	/* POLLHUP, POLLERR and POLLNVAL are reported whatever was asked. */
	return rev & (events | POLLHUP | POLLERR | POLLNVAL);
}

static int check(struct pollfd *fds, nfds_t n, int *remote, long *due)
{
	int count = 0;
	*due = -1;
	for (nfds_t i = 0; i < n; i++) {
		fds[i].revents = 0;
		if (fds[i].fd < 0) continue;     /* ignored, as POSIX says */
		int rev = ready(fds[i].fd, fds[i].events | POLLERR | POLLHUP, remote, due);
		/* What the caller asked for in the normal-data spellings too. */
		if (rev & POLLIN) rev |= fds[i].events & POLLRDNORM;
		if (rev & POLLOUT) rev |= fds[i].events & POLLWRNORM;
		fds[i].revents = rev;
		if (rev) count++;
	}
	return count;
}

/* ------------------------------------------------ the wait on doorbells */

/* The watch of one pollfd: the description held while net.sockets watches it
 * for this poll (0 when it does not), and the poll bits its level and the
 * the replies of the service have given it. */
struct watched {
	struct nonos_ofd *o;
	int told;
};

/* A token names the poll (a number no other poll in this process uses)
 * and the pollfd: what a reply names for an earlier poll is passed over. */
#define TOKEN_INDEX_BITS 16
static uint64_t poll_gen;

/* An ARM reply (net.sockets watch/doorbell.rs): magic "NRDY", version 1,
 * port u32, seq u64, count u16, more u8, pad u8, then count entries of
 * token u64 and bits u32. Each entry for this poll is or-ed into its
 * pollfd, and *news set when that adds a bit; returns 1 when the service
 * holds more than fitted, 0 when not, -1 when the reply is not one. */
static int take_reply(const unsigned char *m, long len, uint64_t gen,
                      struct watched *w, nfds_t n, int *news)
{
	enum { HEADER = 22, ENTRY = 12 };
	uint16_t ver, count;
	if (len < HEADER || memcmp(m, "NRDY", 4)) return -1;
	memcpy(&ver, m + 4, 2);
	memcpy(&count, m + 18, 2);
	if (ver != 1 || (size_t)len < HEADER + (size_t)count * ENTRY) return -1;
	for (size_t i = 0; i < count; i++) {
		const unsigned char *e = m + HEADER + i * ENTRY;
		uint64_t token;
		uint32_t bits;
		memcpy(&token, e, 8);
		memcpy(&bits, e + 8, 4);
		uint64_t at = token & ((1u << TOKEN_INDEX_BITS) - 1);
		if (token >> TOKEN_INDEX_BITS != gen || at >= n || !w[at].o) continue;
		int add = __nonos_sock_bits(w[at].o, bits) & ~w[at].told;
		if (add) { w[at].told |= add; *news = 1; }
	}
	return m[20] != 0;
}

/* ARM(0) until the service has told everything; 0, or -1 when a call or a
 * reply failed (the caller then looks again on a slice instead). */
static int arm_all(unsigned char *buf, size_t cap, uint64_t gen, struct watched *w, nfds_t n,
                   int *news)
{
	/* A reply carries at most 340 entries, and a thread watches at most
	 * NONOS_FD_MAX sockets, so a few rounds empty it. */
	for (int round = 0; round < 8; round++) {
		long k = __nonos_sock_arm(buf, cap);
		int more = k > 0 ? take_reply(buf, k, gen, w, n, news) : -1;
		if (more < 0) return -1;
		if (!more) return 0;
	}
	return -1;
}

/* The poll bits fds[i] has now: from its watch, or by checking it. */
static int bits_now(struct pollfd *p, struct watched *w, int *remote, long *due)
{
	if (p->fd < 0) return 0;
	int rev = w->o ? w->told & (p->events | POLLHUP | POLLERR)
	               : ready(p->fd, p->events | POLLERR | POLLHUP, remote, due);
	if (rev & POLLIN) rev |= p->events & POLLRDNORM;
	if (rev & POLLOUT) rev |= p->events & POLLWRNORM;
	return rev;
}

/* Have net.sockets watch each socket among fds that it will: how many it
 * watches. A socket the poll of another thread is watching (or that of this one, for
 * a socket listed twice) is left to be checked. */
static int watch_all(struct pollfd *fds, nfds_t n, struct watched *w, uint64_t gen, uint32_t me)
{
	int count = 0;
	for (nfds_t i = 0; i < n; i++) {
		if (fds[i].fd < 0) continue;
		struct nonos_ofd *o = __nonos_fd_get(fds[i].fd);
		if (!o) continue;
		uint32_t none = 0;
		int level;
		if (o->kind == K_SOCKET
		    && __atomic_compare_exchange_n(&o->watcher, &none, me, 0, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED)) {
			if (__nonos_sock_watch(o, fds[i].events, gen << TOKEN_INDEX_BITS | i, me, &level)) {
				w[i].o = o;
				w[i].told = __nonos_sock_bits(o, level);
				count++;
				continue;
			}
			__atomic_store_n(&o->watcher, 0, __ATOMIC_RELEASE);
		}
		__nonos_ofd_put(o);
	}
	return count;
}

static void unwatch_all(struct watched *w, nfds_t n)
{
	for (nfds_t i = 0; i < n; i++) {
		if (!w[i].o) continue;
		__nonos_sock_unwatch(w[i].o);
		__atomic_store_n(&w[i].o->watcher, 0, __ATOMIC_RELEASE);
		__nonos_ofd_put(w[i].o);
	}
}

static int sleeper_add(uint32_t me, unsigned long seen)
{
	int at = -1;
	pthread_mutex_lock(&ready_m);
	if (ready_seq == seen) {
		for (int i = 0; i < INBOX_SLEEPERS && at < 0; i++)
			if (!inbox_sleeper[i]) { inbox_sleeper[i] = me; at = i; }
	} else {
		at = -2;             /* changed since the check: look again */
	}
	pthread_mutex_unlock(&ready_m);
	return at;
}

static void sleeper_remove(int at)
{
	if (at < 0) return;
	pthread_mutex_lock(&ready_m);
	inbox_sleeper[at] = 0;
	pthread_mutex_unlock(&ready_m);
}

/* The wait when a socket is among what poll waits on and nothing was ready
 * at the first look (poll_ms): the sockets net.sockets will watch are told
 * by doorbell; the rest are checked as before. Returns the count ready (0
 * when the time ran out), or -EAGAIN when the service watched none of them
 * and the caller waits as before. */
static long watched_wait(struct pollfd *fds, nfds_t n, long timeout_ms, long deadline)
{
	enum { REPLY_CAP = 22 + 340 * 12, INBOX_CAP = 8192 };
	struct watched *w = calloc(n, sizeof *w);
	unsigned char *buf = malloc(REPLY_CAP > INBOX_CAP ? REPLY_CAP : INBOX_CAP);
	if (!w || !buf) { free(w); free(buf); return -EAGAIN; }
	uint32_t me = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	uint64_t gen = __atomic_add_fetch(&poll_gen, 1, __ATOMIC_RELAXED)
	               & (~0ull >> TOKEN_INDEX_BITS);
	if (!watch_all(fds, n, w, gen, me)) { free(w); free(buf); return -EAGAIN; }
	long r;
	int called = 1;              /* the WATCHes were calls */
	for (;;) {
		pthread_mutex_lock(&ready_m);
		unsigned long seen = ready_seq;
		pthread_mutex_unlock(&ready_m);
		int remote = 0;
		long due = -1;
		r = 0;
		for (nfds_t i = 0; i < n; i++)
			if ((fds[i].revents = bits_now(&fds[i], &w[i], &remote, &due))) r++;
		if (r) break;
		long now = __nonos_now_mono_ms();
		if (timeout_ms > 0 && now >= deadline) break;
		long nap = timeout_ms > 0 ? deadline - now : -1;
		due_min(&nap, due);
		/* Calls since the last ARM may have cost a doorbell: ARM(0)
		 * hands its bits back, and look again if it brought any. */
		if (called || (remote & R_CALLED)) {
			int news = 0;
			if (arm_all(buf, REPLY_CAP, gen, w, n, &news) < 0) remote |= R_LOOK;
			called = 0;
			if (news) continue;
		}
		int at = sleeper_add(me, seen);
		if (at == -2) continue;
		if ((remote & R_LOOK) || at < 0
		    || ((remote & R_TOLD) && __atomic_load_n(&wake_sends, __ATOMIC_RELAXED) != 1))
			if (nap < 0 || nap > POLL_SLICE_MS) nap = POLL_SLICE_MS;
		/* MkIpcRecvFrom on the inbox of the thread: 0 waits without end. */
		uint32_t from = 0;
		long k = __nonos_trap(MK_IPC_RECV_FROM, 0, (long)buf, INBOX_CAP,
		                      nap < 0 ? 0 : nap, (long)&from, 0);
		sleeper_remove(at);
		if (k >= 4 && !memcmp(buf, "NRDY", 4)) {
			/* A doorbell: what it carries comes back in the reply of ARM. */
			called = 1;
		} else if (k < 0 && k != -ETIMEDOUT && k != -EAGAIN && k != -EINTR) {
			/* No inbox to sleep in: sleep the slice and look again. */
			__nonos_sleep_ms(nap < 0 || nap > POLL_SLICE_MS ? POLL_SLICE_MS : nap);
		}
	}
	unwatch_all(w, n);
	free(w);
	free(buf);
	return r;
}

/* The common wait: until something is ready or `timeout_ms` passes (-1:
 * no limit, 0: just look). */
static long poll_ms(struct pollfd *fds, nfds_t n, long timeout_ms)
{
	if (n > NONOS_FD_MAX) return -EINVAL;
	long deadline = timeout_ms > 0 ? __nonos_now_mono_ms() + timeout_ms : 0;
	__atomic_fetch_add(&pollers, 1, __ATOMIC_SEQ_CST);
	long r;
	for (;;) {
		pthread_mutex_lock(&ready_m);
		unsigned long seen = ready_seq;
		pthread_mutex_unlock(&ready_m);
		int remote = 0;
		long due;
		r = check(fds, n, &remote, &due);
		if (r || !timeout_ms) break;
		long now = __nonos_now_mono_ms();
		if (timeout_ms > 0 && now >= deadline) { r = 0; break; }
		/* A socket among them: have the service ring when it changes,
		 * where it will. */
		if (remote & R_CALLED) {
			r = watched_wait(fds, n, timeout_ms, deadline);
			if (r != -EAGAIN) break;
		}
		long nap = timeout_ms > 0 ? deadline - now : -1;
		if ((remote & R_LOOK) && (nap < 0 || nap > POLL_SLICE_MS)) nap = POLL_SLICE_MS;
		due_min(&nap, due);
		pthread_mutex_lock(&ready_m);
		while (ready_seq == seen) {
			if (nap < 0) {
				__nonos_cond_wait(&ready_c, &ready_m, 0);
				continue;
			}
			struct timespec until;
			clock_gettime(CLOCK_REALTIME, &until);
			until.tv_sec += nap / 1000;
			until.tv_nsec += (nap % 1000) * 1000000;
			if (until.tv_nsec >= 1000000000) { until.tv_sec++; until.tv_nsec -= 1000000000; }
			if (__nonos_cond_wait(&ready_c, &ready_m, &until) == ETIMEDOUT) break;
		}
		pthread_mutex_unlock(&ready_m);
	}
	__atomic_fetch_sub(&pollers, 1, __ATOMIC_SEQ_CST);
	return r;
}

static long ts_ms(const struct timespec *ts)
{
	if (!ts) return -1;
	if (ts->tv_sec < 0 || ts->tv_nsec < 0 || ts->tv_nsec >= 1000000000) return -2;
	if (ts->tv_sec > 86400L * 365 * 100) return -1;   /* a century: no limit */
	/* Rounded up: a wait is never shorter than asked. */
	return ts->tv_sec * 1000 + (ts->tv_nsec + 999999) / 1000000;
}

/* the sets of the select, translated to and from a pollfd list. */
static long select_ms(int nfds, fd_set *rd, fd_set *wr, fd_set *ex, long timeout_ms)
{
	if (nfds < 0 || nfds > FD_SETSIZE) return -EINVAL;
	struct pollfd *p = calloc(nfds ? nfds : 1, sizeof *p);
	if (!p) return -ENOMEM;
	nfds_t n = 0;
	for (int fd = 0; fd < nfds; fd++) {
		short ev = 0;
		if (rd && FD_ISSET(fd, rd)) ev |= POLLIN;
		if (wr && FD_ISSET(fd, wr)) ev |= POLLOUT;
		if (ex && FD_ISSET(fd, ex)) ev |= POLLPRI;
		if (!ev) continue;
		p[n].fd = fd;
		p[n].events = ev;
		n++;
	}
	long r = poll_ms(p, n, timeout_ms);
	if (r < 0) { free(p); return r; }
	for (nfds_t i = 0; i < n; i++)
		if (p[i].revents & POLLNVAL) { free(p); return -EBADF; }
	if (rd) FD_ZERO(rd);
	if (wr) FD_ZERO(wr);
	if (ex) FD_ZERO(ex);
	long count = 0;
	for (nfds_t i = 0; i < n; i++) {
		int fd = p[i].fd, rev = p[i].revents;
		/* A hang-up or an error makes a descriptor readable and writable
		 * as select sees it: the call would not wait. */
		if (rd && (p[i].events & POLLIN) && (rev & (POLLIN | POLLHUP | POLLERR))) { FD_SET(fd, rd); count++; }
		if (wr && (p[i].events & POLLOUT) && (rev & (POLLOUT | POLLERR))) { FD_SET(fd, wr); count++; }
		if (ex && (p[i].events & POLLPRI) && (rev & POLLPRI)) { FD_SET(fd, ex); count++; }
	}
	free(p);
	return count;
}

hidden long __nonos_poll_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)f;
	*handled = 1;
	switch (n) {
#ifdef SYS_poll
	case SYS_poll:
		return poll_ms((struct pollfd *)a, b, c < 0 ? -1 : c);
#endif
	case SYS_ppoll: {
		/* The signal mask has nothing to change: no signal is delivered. */
		long ms = ts_ms((const struct timespec *)c);
		if (ms == -2) return -EINVAL;
		return poll_ms((struct pollfd *)a, b, ms);
	}
#ifdef SYS_select
	case SYS_select: {
		struct timeval *tv = (struct timeval *)e;
		long ms = -1;
		if (tv) {
			if (tv->tv_sec < 0 || tv->tv_usec < 0 || tv->tv_usec >= 1000000) return -EINVAL;
			ms = tv->tv_sec * 1000 + (tv->tv_usec + 999) / 1000;
		}
		long r = select_ms(a, (fd_set *)b, (fd_set *)c, (fd_set *)d, ms);
		/* Linux counts the time down in the timeval of a select; this leaves it
		 * at zero only when the whole time passed, as programs check. */
		if (r == 0 && tv) tv->tv_sec = tv->tv_usec = 0;
		return r;
	}
#endif
	case SYS_pselect6: {
		long ms = ts_ms((const struct timespec *)e);
		if (ms == -2) return -EINVAL;
		return select_ms(a, (fd_set *)b, (fd_set *)c, (fd_set *)d, ms);
	}
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
