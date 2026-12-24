/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Pipes: a buffer in this process between a read end and a write end, as
 * pipe(2) gives, for threads of one process to talk through (a self-pipe,
 * os.pipe, a producer and a consumer). NONOS has no pipe object in the
 * kernel, so a pipe never crosses into another program by itself: one end
 * given to a spawned child (spawn.c) becomes the kernel's stream to it, the
 * parent's writes going to the child's stdin with MkProcInput, or the
 * parent's reads coming from the child's output with MkProcOutput. A Unix
 * socketpair is two pipes, one each way (unix.c).
 *
 * POSIX's rules, kept: a write of at most PIPE_BUF bytes is never split or
 * interleaved with another writer's; a read with nothing buffered waits
 * while a write end is open and is end of file once none is; a write with
 * no read end open fails with EPIPE (no SIGPIPE); O_NONBLOCK turns each
 * wait into EAGAIN, and a signal ends one with EINTR unless caught with
 * SA_RESTART. A change a waiter could want goes to __nonos_ready_changed.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <pthread.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"
#include "threads.h"

#define PIPE_CAP 65536
#define PIPE_PAGE 4096   /* F_SETPIPE_SZ rounds to whole pages of this */

struct nonos_pipe {
	pthread_mutex_t m;
	pthread_cond_t moved;    /* signalled when bytes go in or out, or an end closes */
	int readers, writers;    /* ends open on each side: end of file and EPIPE */
	int holds;               /* descriptions pointing here: the pipe goes at 0 */
	size_t head, len;        /* the bytes held: len of them, from head */
	uint32_t to_child;       /* writes go to this child's stdin (MkProcInput) */
	uint32_t from_child;     /* reads take this child's output (MkProcOutput) */
	int child_done;          /* from_child has ended and its output is all read */
	size_t cap;              /* how much it may hold: F_SETPIPE_SZ, at most PIPE_CAP */
	unsigned char buf[PIPE_CAP];
};

/* The kernel takes one message of at most this many bytes per MkProcInput
 * and hands back at most this many per MkProcOutput. */
#define CHILD_CHUNK 4096

hidden struct nonos_pipe *__nonos_pipe_alloc(void)
{
	struct nonos_pipe *p = calloc(1, sizeof *p);
	if (!p) return 0;
	pthread_mutex_init(&p->m, 0);
	pthread_cond_init(&p->moved, 0);
	p->readers = p->writers = 1;
	p->holds = 2;
	p->cap = PIPE_CAP;
	return p;
}

static void pipe_free(struct nonos_pipe *p)
{
	pthread_cond_destroy(&p->moved);
	pthread_mutex_destroy(&p->m);
	free(p);
}

/* One side closes its read end (reader) or its write end: the other side
 * sees end of file, or EPIPE. The memory stays while anyone holds it. */
hidden void __nonos_pipe_drop(struct nonos_pipe *p, int reader)
{
	pthread_mutex_lock(&p->m);
	if (reader) p->readers--;
	else if (!--p->writers && p->to_child)
		__nonos_trap(MK_PROC_INPUT, p->to_child, 0, 0, 0, 0, 0);   /* the child's stdin ends */
	__nonos_cond_wake(&p->moved);
	pthread_mutex_unlock(&p->m);
	__nonos_ready_changed();
}

/* A description that pointed here is gone; the last one frees the pipe.
 * No call can be in it then: each runs under a reference to its
 * description, and the description is released only after the last. */
hidden void __nonos_pipe_unhold(struct nonos_pipe *p)
{
	pthread_mutex_lock(&p->m);
	int gone = !--p->holds;
	pthread_mutex_unlock(&p->m);
	if (gone) pipe_free(p);
}

static void take(struct nonos_pipe *p, unsigned char *to, size_t n)
{
	size_t first = PIPE_CAP - p->head < n ? PIPE_CAP - p->head : n;
	if (to) {
		memcpy(to, p->buf + p->head, first);
		memcpy(to + first, p->buf, n - first);
	}
	p->head = (p->head + n) % PIPE_CAP;
	p->len -= n;
	if (!p->len) p->head = 0;
}

static void put(struct nonos_pipe *p, const unsigned char *from, size_t n)
{
	size_t tail = (p->head + p->len) % PIPE_CAP;
	size_t first = PIPE_CAP - tail < n ? PIPE_CAP - tail : n;
	memcpy(p->buf + tail, from, first);
	memcpy(p->buf, from + first, n - first);
	p->len += n;
}

/* Sleep on the pipe for at most ms, as a wait on something that announces
 * nothing must: 1 once a signal ends the wait. Under p->m. */
static int nap(struct nonos_pipe *p, unsigned long ms)
{
	return __nonos_cond_wait_ms(&p->moved, &p->m, (long)ms, 1) == EINTR;
}

/* Take what a child has written into the buffer: 1 when bytes came, 0 when
 * none yet, -1 once its output has ended and is all here. Under p->m. */
static int pull(struct nonos_pipe *p)
{
	unsigned char tmp[CHILD_CHUNK];
	if (!p->from_child || p->child_done) return -1;
	if (p->cap - p->len < sizeof tmp) return 0;      /* the reader takes first */
	long n = __nonos_trap(MK_PROC_OUTPUT, p->from_child, (long)tmp, sizeof tmp, 0, 0, 0);
	if (n == 0 && __nonos_trap(MK_PID_ALIVE, p->from_child, 0, 0, 0, 0, 0) <= 0)
		/* Gone: one last look, for what it wrote just before it ended. */
		n = __nonos_trap(MK_PROC_OUTPUT, p->from_child, (long)tmp, sizeof tmp, 0, 0, 0);
	else if (n == 0)
		return 0;
	if (n > 0) {
		put(p, tmp, n);
		return 1;
	}
	p->child_done = 1;
	return -1;
}

/* Wait while nothing is buffered and something could still write: 1 when
 * there is something to read, 0 at end of file, -EAGAIN for a non-blocking
 * caller, -EINTR once a signal ends the wait. A pipe fed by a child is at
 * its end once its output has ended and no write end is open here either.
 * Under p->m. */
static int wait_readable(struct nonos_pipe *p, int nonblock)
{
	unsigned long ms = 1;
	while (!p->len) {
		if (p->from_child && !p->child_done) {
			if (pull(p) > 0) continue;
			if (!p->child_done) {
				if (nonblock) return -EAGAIN;
				/* MkProcOutput announces nothing: look again shortly, less
				 * often the longer the child is quiet, up to 10 ms. */
				if (nap(p, ms)) return -EINTR;
				if (ms < 10) ms++;
				continue;
			}
		}
		if (!p->writers) return 0;
		if (nonblock) return -EAGAIN;
		if (__nonos_cond_wait_ms(&p->moved, &p->m, -1, 1) == EINTR) return -EINTR;
	}
	return 1;
}

/* Writes to a child's stdin: one MkProcInput message per CHILD_CHUNK,
 * waiting while the child's queue is full (EBUSY). ENOMEM when the kernel
 * heap cannot hold the message, so the caller writes again later; EPIPE
 * once the child is gone or its stdin was closed. */
static long to_child_put(struct nonos_pipe *p, int nonblock, const unsigned char *from, size_t n)
{
	size_t done = 0;
	unsigned long ms = 1;
	while (done < n) {
		size_t k = n - done < CHILD_CHUNK ? n - done : CHILD_CHUNK;
		long rc = __nonos_trap(MK_PROC_INPUT, p->to_child, (long)(from + done), k, 0, 0, 0);
		if (rc >= 0) { done += k; ms = 1; continue; }
		if (rc == -ENOMEM) return done ? (long)done : -ENOMEM;
		if (rc != -EBUSY || __nonos_trap(MK_PID_ALIVE, p->to_child, 0, 0, 0, 0, 0) <= 0)
			return done ? (long)done : -EPIPE;
		if (nonblock) return done ? (long)done : -EAGAIN;
		__nonos_sleep_ms(ms);
		if (ms < 10) ms++;
	}
	return done;
}

/* posix_spawn gives a pipe's read end to a child as its stdin: the bytes
 * already in it go to the child first, then every write after. */
hidden void __nonos_pipe_to_child(struct nonos_pipe *p, uint32_t pid)
{
	unsigned char tmp[CHILD_CHUNK];
	pthread_mutex_lock(&p->m);
	p->to_child = pid;
	while (p->len) {
		size_t k = p->len < sizeof tmp ? p->len : sizeof tmp;
		take(p, tmp, k);
		to_child_put(p, 0, tmp, k);
	}
	if (!p->writers) __nonos_trap(MK_PROC_INPUT, pid, 0, 0, 0, 0, 0);
	__nonos_cond_wake(&p->moved);
	pthread_mutex_unlock(&p->m);
}

/* posix_spawn gives a pipe's write end to a child as its stdout: reads of
 * the pipe take what the child writes. */
hidden void __nonos_pipe_from_child(struct nonos_pipe *p, uint32_t pid)
{
	pthread_mutex_lock(&p->m);
	p->from_child = pid;
	pthread_mutex_unlock(&p->m);
}

/* Whether the pipe is fed or drained by a child, whose side announces
 * nothing to poll. */
hidden int __nonos_pipe_remote(struct nonos_pipe *p)
{
	return __atomic_load_n(&p->from_child, __ATOMIC_RELAXED) || __atomic_load_n(&p->to_child, __ATOMIC_RELAXED);
}

hidden long __nonos_pipe_get(struct nonos_pipe *p, int nonblock, void *buf, size_t want)
{
	if (!want) return 0;
	pthread_mutex_lock(&p->m);
	int r = wait_readable(p, nonblock);
	if (r <= 0) { pthread_mutex_unlock(&p->m); return r; }
	size_t n = want < p->len ? want : p->len;
	take(p, buf, n);
	__nonos_cond_wake(&p->moved);
	pthread_mutex_unlock(&p->m);
	__nonos_ready_changed();
	return n;
}

hidden long __nonos_pipe_put(struct nonos_pipe *p, int nonblock, const void *buf, size_t n)
{
	const unsigned char *from = buf;
	size_t done = 0;
	if (!n) return 0;
	if (__atomic_load_n(&p->to_child, __ATOMIC_ACQUIRE)) return to_child_put(p, nonblock, from, n);
	pthread_mutex_lock(&p->m);
	while (done < n) {
		if (!p->readers) {
			pthread_mutex_unlock(&p->m);
			return done ? (long)done : -EPIPE;
		}
		size_t room = p->cap > p->len ? p->cap - p->len : 0;
		/* At most PIPE_BUF bytes go in whole or wait for room; more may be
		 * split, as POSIX allows. */
		size_t need = n - done <= PIPE_BUF ? n - done : 1;
		if (room < need) {
			if (nonblock) {
				pthread_mutex_unlock(&p->m);
				return done ? (long)done : -EAGAIN;
			}
			if (__nonos_cond_wait_ms(&p->moved, &p->m, -1, 1) == EINTR) break;
			continue;
		}
		size_t k = n - done < room ? n - done : room;
		put(p, from + done, k);
		done += k;
		__nonos_cond_wake(&p->moved);
	}
	pthread_mutex_unlock(&p->m);
	__nonos_ready_changed();
	return done ? (long)done : -EINTR;   /* a signal ended the wait before any went in */
}

/* A datagram: a 4-byte length and the message, put in whole or not at all.
 * The largest is what fits in an empty pipe. */
hidden long __nonos_pipe_put_msg(struct nonos_pipe *p, int nonblock, const void *buf, size_t n)
{
	uint32_t len = n;
	if (n > PIPE_CAP - sizeof len) return -EMSGSIZE;
	pthread_mutex_lock(&p->m);
	for (;;) {
		if (!p->readers) { pthread_mutex_unlock(&p->m); return -EPIPE; }
		if (p->len + sizeof len + n <= p->cap) break;
		if (nonblock) { pthread_mutex_unlock(&p->m); return -EAGAIN; }
		if (__nonos_cond_wait_ms(&p->moved, &p->m, -1, 1) == EINTR) { pthread_mutex_unlock(&p->m); return -EINTR; }
	}
	put(p, (const unsigned char *)&len, sizeof len);
	put(p, buf, n);
	__nonos_cond_wake(&p->moved);
	pthread_mutex_unlock(&p->m);
	__nonos_ready_changed();
	return n;
}

/* The next datagram, cut to `want` with the rest of it dropped, as a
 * datagram socket does; *whole is its full length (for MSG_TRUNC). */
hidden long __nonos_pipe_get_msg(struct nonos_pipe *p, int nonblock, void *buf, size_t want,
                                 size_t *whole)
{
	uint32_t len;
	pthread_mutex_lock(&p->m);
	int r = wait_readable(p, nonblock);
	if (r <= 0) { pthread_mutex_unlock(&p->m); return r; }
	take(p, (unsigned char *)&len, sizeof len);
	size_t n = want < len ? want : len;
	take(p, buf, n);
	take(p, 0, len - n);
	if (whole) *whole = len;
	__nonos_cond_wake(&p->moved);
	pthread_mutex_unlock(&p->m);
	__nonos_ready_changed();
	return n;
}

/* What poll asks: bytes waiting or end of file (in), room to write or no
 * reader left (out; a write then fails at once instead of waiting). */
hidden int __nonos_pipe_readable(struct nonos_pipe *p)
{
	pthread_mutex_lock(&p->m);
	if (!p->len) pull(p);
	int r = p->len || ((!p->from_child || p->child_done) && !p->writers);
	pthread_mutex_unlock(&p->m);
	return r;
}

hidden int __nonos_pipe_writable(struct nonos_pipe *p)
{
	pthread_mutex_lock(&p->m);
	int r = p->to_child || !p->readers || p->len + PIPE_BUF <= p->cap;
	pthread_mutex_unlock(&p->m);
	return r;
}

/* Whether the other side has gone: no writer for a read end, no reader for
 * a write end (poll's POLLHUP and POLLERR). */
hidden int __nonos_pipe_hung_up(struct nonos_pipe *p, int reader)
{
	pthread_mutex_lock(&p->m);
	int r = reader ? !p->writers && (!p->from_child || p->child_done)
	               : !p->readers && !p->to_child;
	pthread_mutex_unlock(&p->m);
	return r;
}

hidden long __nonos_pipe_unread(struct nonos_pipe *p)
{
	pthread_mutex_lock(&p->m);
	long n = p->len;
	pthread_mutex_unlock(&p->m);
	return n;
}

/* ------------------------------------------------------------ pipe(2) */

hidden long __nonos_pipe_new(int fds[2], int flags)
{
	if (flags & ~(O_CLOEXEC | O_NONBLOCK)) return -EINVAL;   /* no O_DIRECT packet mode */
	struct nonos_pipe *p = __nonos_pipe_alloc();
	if (!p) return -ENFILE;
	struct nonos_ofd *r = __nonos_ofd_new(K_PIPE_R);
	struct nonos_ofd *w = __nonos_ofd_new(K_PIPE_W);
	if (!r || !w) {
		free(r); free(w); pipe_free(p);
		return -ENFILE;
	}
	r->pipe = w->pipe = p;
	r->flags = O_RDONLY | (flags & O_NONBLOCK);
	w->flags = O_WRONLY | (flags & O_NONBLOCK);
	int cloexec = !!(flags & O_CLOEXEC);
	int rfd = __nonos_fd_install(r, 0, cloexec);
	if (rfd < 0) {
		__nonos_ofd_put(r); __nonos_ofd_put(w);
		return rfd;
	}
	int wfd = __nonos_fd_install(w, 0, cloexec);
	if (wfd < 0) {
		int handled;
		__nonos_file_syscall(SYS_close, rfd, 0, 0, 0, 0, 0, &handled);
		__nonos_ofd_put(w);
		return wfd;
	}
	fds[0] = rfd;
	fds[1] = wfd;
	return 0;
}

/* F_GETPIPE_SZ (want < 0) and F_SETPIPE_SZ. The buffer holds PIPE_CAP
 * bytes, the most a pipe may be set to, as Linux's pipe-max-size is for a
 * process without CAP_SYS_RESOURCE (EPERM above it). A size is rounded up
 * to a whole power of two pages, as Linux rounds it, and may not go below
 * what the pipe holds now (EBUSY). The new size is returned. */
hidden long __nonos_pipe_size(struct nonos_pipe *p, long want)
{
	long rc;
	pthread_mutex_lock(&p->m);
	if (want < 0) {
		rc = p->cap;
	} else if ((unsigned long)want > PIPE_CAP) {
		rc = -EPERM;
	} else {
		size_t size = PIPE_PAGE;
		while (size < (unsigned long)want) size *= 2;
		if (size < p->len) {
			rc = -EBUSY;
		} else {
			p->cap = size;
			rc = size;
			__nonos_cond_wake(&p->moved);
		}
	}
	pthread_mutex_unlock(&p->m);
	if (rc > 0 && want >= 0) __nonos_ready_changed();
	return rc;
}
