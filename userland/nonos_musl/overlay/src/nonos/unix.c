/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Unix-domain sockets within this process. socketpair(AF_UNIX) gives two
 * connected ends, a pipe each way (pipe.c): a stream, or datagrams kept
 * whole. That is all a socketpair is on a system without fork, where both
 * ends stay in the process that made them, and it is what event loops build
 * their wake-up channel from.
 *
 * Named sockets are not: the store has no socket files and there is no
 * Unix-domain namespace between programs, so bind, connect, listen and
 * accept on an AF_UNIX socket fail with EOPNOTSUPP. socket(AF_UNIX) itself
 * succeeds, so a program can find that out the way it would on a system
 * that refuses the address, by binding.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/un.h>
#include "nonos.h"
#include "fd.h"

/* Bytes a socket says it buffers each way: one pipe. */
#define UNIX_BUF 65536

static long unix_type(int type, int proto, int *base, int *flags)
{
	*base = type & ~(SOCK_NONBLOCK | SOCK_CLOEXEC);
	*flags = type & (SOCK_NONBLOCK | SOCK_CLOEXEC);
	if (*base != SOCK_STREAM && *base != SOCK_DGRAM) return -ESOCKTNOSUPPORT;
	if (proto != 0) return -EPROTONOSUPPORT;
	return 0;
}

static struct nonos_ofd *unix_ofd(int base, int flags)
{
	struct nonos_ofd *o = __nonos_ofd_new(K_UNIX);
	if (!o) return 0;
	o->sock_type = base;
	o->flags = O_RDWR | (flags & SOCK_NONBLOCK ? O_NONBLOCK : 0);
	return o;
}

hidden long __nonos_unix_socket(int type, int proto)
{
	int base, flags;
	long rc = unix_type(type, proto, &base, &flags);
	if (rc) return rc;
	struct nonos_ofd *o = unix_ofd(base, flags);
	if (!o) return -ENFILE;
	rc = __nonos_fd_install(o, 0, !!(flags & SOCK_CLOEXEC));
	if (rc < 0) __nonos_ofd_put(o);
	return rc;
}

hidden long __nonos_unix_socketpair(int type, int proto, int sv[2])
{
	int base, flags;
	long rc = unix_type(type, proto, &base, &flags);
	if (rc) return rc;
	struct nonos_pipe *ab = __nonos_pipe_alloc(), *ba = __nonos_pipe_alloc();
	struct nonos_ofd *a = unix_ofd(base, flags), *b = unix_ofd(base, flags);
	if (!ab || !ba || !a || !b) {
		/* Not yet handed to anyone: let go of both holds. */
		if (ab) { __nonos_pipe_unhold(ab); __nonos_pipe_unhold(ab); }
		if (ba) { __nonos_pipe_unhold(ba); __nonos_pipe_unhold(ba); }
		free(a); free(b);
		return -ENFILE;
	}
	a->tx = ab; b->pipe = ab;
	b->tx = ba; a->pipe = ba;
	int cloexec = !!(flags & SOCK_CLOEXEC);
	int fa = __nonos_fd_install(a, 0, cloexec);
	if (fa < 0) { __nonos_ofd_put(a); __nonos_ofd_put(b); return fa; }
	int fb = __nonos_fd_install(b, 0, cloexec);
	if (fb < 0) {
		int handled;
		__nonos_file_syscall(SYS_close, fa, 0, 0, 0, 0, 0, &handled);
		__nonos_ofd_put(b);
		return fb;
	}
	sv[0] = fa;
	sv[1] = fb;
	return 0;
}

/* A side closes its ends when it shuts that way down, or with the
 * description, once each: shut_rd and shut_wr say which are closed. The
 * pipes themselves stay until the description goes. */
static void close_read(struct nonos_ofd *o)
{
	if (!__atomic_exchange_n(&o->shut_rd, 1, __ATOMIC_ACQ_REL)) __nonos_pipe_drop(o->pipe, 1);
}

static void close_write(struct nonos_ofd *o)
{
	if (!__atomic_exchange_n(&o->shut_wr, 1, __ATOMIC_ACQ_REL)) __nonos_pipe_drop(o->tx, 0);
}

hidden void __nonos_unix_release(struct nonos_ofd *o)
{
	if (!o->pipe) return;            /* never connected */
	close_read(o);
	close_write(o);
	__nonos_pipe_unhold(o->pipe);
	__nonos_pipe_unhold(o->tx);
}

static int connected(const struct nonos_ofd *o)
{
	return o->pipe != 0;
}

hidden long __nonos_unix_send(struct nonos_ofd *o, const void *buf, size_t len, int flags)
{
	if (flags & MSG_OOB) return -EOPNOTSUPP;
	if (!connected(o)) return -ENOTCONN;
	if (__atomic_load_n(&o->shut_wr, __ATOMIC_ACQUIRE)) return -EPIPE;
	struct nonos_pipe *p = o->tx;
	int nonblock = (ofd_flags(o) & O_NONBLOCK) || (flags & MSG_DONTWAIT);
	return o->sock_type == SOCK_DGRAM ? __nonos_pipe_put_msg(p, nonblock, buf, len)
	                                  : __nonos_pipe_put(p, nonblock, buf, len);
}

/* *whole, when asked, is a datagram's full length, past what was taken. */
hidden long __nonos_unix_recv(struct nonos_ofd *o, void *buf, size_t len, int flags, size_t *whole)
{
	if (flags & (MSG_OOB | MSG_PEEK | MSG_ERRQUEUE)) return -EOPNOTSUPP;
	if (!connected(o)) return -ENOTCONN;
	if (__atomic_load_n(&o->shut_rd, __ATOMIC_ACQUIRE)) return 0;
	struct nonos_pipe *p = o->pipe;
	int nonblock = (ofd_flags(o) & O_NONBLOCK) || (flags & MSG_DONTWAIT);
	if (o->sock_type == SOCK_DGRAM) return __nonos_pipe_get_msg(p, nonblock, buf, len, whole);
	if (!(flags & MSG_WAITALL) || nonblock) return __nonos_pipe_get(p, nonblock, buf, len);
	size_t got = 0;
	while (got < len) {
		long r = __nonos_pipe_get(p, 0, (char *)buf + got, len - got);
		if (r <= 0) return got ? (long)got : r;
		got += r;
	}
	return got;
}

static long unix_names(struct nonos_ofd *o, struct sockaddr *sa, socklen_t *len, int peer)
{
	if (peer && !connected(o)) return -ENOTCONN;
	/* Both ends are unnamed: the address is the family alone. */
	sa_family_t fam = AF_UNIX;
	if (*len) memcpy(sa, &fam, *len < sizeof fam ? *len : sizeof fam);
	*len = sizeof fam;
	return 0;
}

static long unix_getsockopt(struct nonos_ofd *o, int level, int opt, void *val, socklen_t *len)
{
	int v;
	if (level != SOL_SOCKET) return -ENOPROTOOPT;
	switch (opt) {
	case SO_TYPE: v = o->sock_type; break;
	case SO_DOMAIN: v = AF_UNIX; break;
	case SO_PROTOCOL: v = 0; break;
	case SO_ERROR: v = 0; break;
	case SO_ACCEPTCONN: v = 0; break;
	case SO_RCVBUF: case SO_SNDBUF: v = UNIX_BUF; break;
	default: return -ENOPROTOOPT;
	}
	if (*len < sizeof v) return -EINVAL;
	memcpy(val, &v, sizeof v);
	*len = sizeof v;
	return 0;
}

static long unix_setsockopt(int level, int opt, socklen_t len)
{
	if (level != SOL_SOCKET) return -ENOPROTOOPT;
	switch (opt) {
	case SO_RCVBUF: case SO_SNDBUF: case SO_REUSEADDR:
		/* Taken and kept as they are: the buffer is one pipe, and with no
		 * names there is no address to reuse. */
		return len < sizeof(int) ? -EINVAL : 0;
	default:
		return -ENOPROTOOPT;
	}
}

static long unix_shutdown(struct nonos_ofd *o, int how)
{
	if (how != SHUT_RD && how != SHUT_WR && how != SHUT_RDWR) return -EINVAL;
	if (!connected(o)) return -ENOTCONN;
	if (how != SHUT_WR) close_read(o);
	if (how != SHUT_RD) close_write(o);
	return 0;
}

/* A socket call on an AF_UNIX descriptor (sock.c routes it here). */
hidden long __nonos_unix_call(long n, struct nonos_ofd *o, long b, long c, long d, long e, long f)
{
	switch (n) {
	case SYS_bind: case SYS_connect: case SYS_listen: case SYS_accept: case SYS_accept4:
		return -EOPNOTSUPP;    /* no Unix-domain namespace: socketpair only */
	case SYS_sendto:
		if (e) return connected(o) ? -EISCONN : -EOPNOTSUPP;
		return __nonos_unix_send(o, (const void *)b, c, d);
	case SYS_recvfrom: {
		size_t whole = 0;
		long r = __nonos_unix_recv(o, (void *)b, c, d, &whole);
		if (r >= 0 && f) *(socklen_t *)f = 0;   /* no address to report */
		if (r >= 0 && (d & MSG_TRUNC) && o->sock_type == SOCK_DGRAM) r = whole;
		return r;
	}
	case SYS_shutdown:    return unix_shutdown(o, b);
	case SYS_getsockname: return unix_names(o, (void *)b, (void *)c, 0);
	case SYS_getpeername: return unix_names(o, (void *)b, (void *)c, 1);
	case SYS_getsockopt:  return unix_getsockopt(o, b, c, (void *)d, (void *)e);
	case SYS_setsockopt:  return unix_setsockopt(b, c, e);
	default:              return -ENOSYS;
	}
}

/* sendmsg and recvmsg: a datagram is the whole of its buffers, gathered
 * first, so it goes as one message. No descriptors or credentials travel
 * (SCM_RIGHTS, SCM_CREDENTIALS): ancillary data is refused on send and
 * never comes back on receive. */
hidden long __nonos_unix_sendmsg(struct nonos_ofd *o, const struct msghdr *m, int flags)
{
	if (m->msg_controllen) return -EOPNOTSUPP;
	if (m->msg_name && m->msg_namelen) return connected(o) ? -EISCONN : -EOPNOTSUPP;
	size_t total = 0;
	for (int i = 0; i < m->msg_iovlen; i++) total += m->msg_iov[i].iov_len;
	if (o->sock_type == SOCK_DGRAM) {
		char *all = malloc(total ? total : 1);
		if (!all) return -ENOMEM;
		for (int i = 0, at = 0; i < m->msg_iovlen; at += m->msg_iov[i].iov_len, i++)
			memcpy(all + at, m->msg_iov[i].iov_base, m->msg_iov[i].iov_len);
		long r = __nonos_unix_send(o, all, total, flags);
		free(all);
		return r;
	}
	long done = 0;
	for (int i = 0; i < m->msg_iovlen; i++) {
		if (!m->msg_iov[i].iov_len) continue;
		long r = __nonos_unix_send(o, m->msg_iov[i].iov_base, m->msg_iov[i].iov_len, flags);
		if (r < 0) return done ? done : r;
		done += r;
		if ((size_t)r < m->msg_iov[i].iov_len) break;
	}
	return done;
}

hidden long __nonos_unix_recvmsg(struct nonos_ofd *o, struct msghdr *m, int flags)
{
	size_t total = 0;
	m->msg_controllen = 0;
	m->msg_flags = 0;
	if (m->msg_name) m->msg_namelen = 0;
	for (int i = 0; i < m->msg_iovlen; i++) total += m->msg_iov[i].iov_len;
	if (o->sock_type == SOCK_DGRAM) {
		char *all = malloc(total ? total : 1);
		if (!all) return -ENOMEM;
		size_t whole = 0;
		long r = __nonos_unix_recv(o, all, total, flags, &whole);
		if (r > 0)
			for (int i = 0, at = 0; i < m->msg_iovlen && at < r; at += m->msg_iov[i].iov_len, i++)
				memcpy(m->msg_iov[i].iov_base, all + at,
				       (size_t)(r - at) < m->msg_iov[i].iov_len ? (size_t)(r - at) : m->msg_iov[i].iov_len);
		free(all);
		if (r >= 0 && whole > (size_t)r) m->msg_flags |= MSG_TRUNC;
		if (r >= 0 && (flags & MSG_TRUNC)) r = whole;
		return r;
	}
	long done = 0;
	for (int i = 0; i < m->msg_iovlen; i++) {
		if (!m->msg_iov[i].iov_len) continue;
		long r = __nonos_unix_recv(o, m->msg_iov[i].iov_base, m->msg_iov[i].iov_len,
		                           done ? flags | MSG_DONTWAIT : flags, 0);
		if (r < 0) return done ? done : r;
		done += r;
		if ((size_t)r < m->msg_iov[i].iov_len) break;
	}
	return done;
}
