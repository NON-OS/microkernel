/*
 * Sockets over net.sockets (abi/services.toml [sockets]). IPv4 TCP and UDP;
 * the socket layer has no IPv6 and no raw sockets, so those are refused with
 * EAFNOSUPPORT / ESOCKTNOSUPPORT. AF_UNIX sockets live in this process and
 * are those of unix.c: a call on one is routed there.
 *
 * The service RECV and ACCEPT answer NO_TRANSPORT both when nothing has
 * arrived yet and when the connection is gone. A blocking call tells the two
 * apart with POLL, which fails only for a connection that is gone, and waits
 * (sleeping) while it is alive; a non-blocking one returns EAGAIN.
 *
 * BIND takes only a port: the address is ignored and the socket listens on
 * every address. Port 0 is not accepted by the service, so the library picks
 * an ephemeral port itself, at random from 49152..65535, as a UDP socket
 * also needs before it can send.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdlib.h>
#include <string.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <poll.h>
#include "lock.h"
#include "nonos.h"
#include "fd.h"

#define SK_MAGIC 0x4E534B54u
#define SK_HDR 20
#define SK_MAX_SEND 1536
#define SK_MAX_RECV 32768

enum { OP_SOCKET = 2, OP_BIND, OP_LISTEN, OP_ACCEPT, OP_CONNECT, OP_SEND,
       OP_RECV, OP_CLOSE, OP_GETSOCKOPT, OP_SETSOCKOPT, OP_CONNECT_HOST,
       OP_POLL, OP_CONNECT_NB, OP_WATCH, OP_UNWATCH, OP_ARM };
enum { OP_CONNECT_HOST_NB = 20 };
enum { S_OK = 0, S_BAD_MAGIC, S_BAD_VERSION, S_BAD_OP, S_BAD_LEN, S_NO_HANDLE,
       S_NO_TRANSPORT, S_TABLE_FULL, S_BAD_FAMILY, S_BAD_KIND, S_NOT_BOUND,
       S_NOT_CONNECTED = 12, S_ALREADY_BOUND, S_BAD_ADDR, S_NAME_REFUSED,
       S_NO_DNS, S_BAD_WAITER, S_RX_EMPTY, S_CONN_REFUSED };
enum { ST_BOUND = 1, ST_LISTENING = 2, ST_CONNECTED = 4 };
/* The answer of POLL (net.core protocol/tcp.rs): bit 0 readable, bit 1 writable,
 * bit 2 the peer has finished and nothing is left to read. */
enum { POLL_READABLE = 1, POLL_WRITABLE = 2, POLL_FINISHED = 4 };

/* The state bits of a socket are read without a lock (send and receive check
 * them on every call) and set with an atomic or, so no bit is lost to two
 * threads changing one socket at once. Each change of state, bind, listen,
 * connect and shutdown, runs under the state_lock of the description, which also
 * guards local_port and the peer address it writes (fd.h). */
static int st(const struct nonos_ofd *o) { return __atomic_load_n(&o->sock_state, __ATOMIC_ACQUIRE); }
static void st_set(struct nonos_ofd *o, int bits) { __atomic_fetch_or(&o->sock_state, bits, __ATOMIC_RELEASE); }
static int shut(const int *flag) { return __atomic_load_n(flag, __ATOMIC_ACQUIRE); }

static uint32_t sk_port;

/* The errno for a status, per abi/services.toml [sockets.status]. */
static long sk_errno(uint16_t op, uint16_t s)
{
	switch (s) {
	case S_BAD_MAGIC: case S_BAD_VERSION: case S_BAD_OP: return -EPROTO;
	case S_BAD_LEN: return -EINVAL;
	case S_NO_HANDLE: return -EBADF;
	case S_TABLE_FULL: return -ENFILE;
	case S_BAD_FAMILY: return -EAFNOSUPPORT;
	case S_BAD_KIND: return -EPROTONOSUPPORT;
	case S_NOT_BOUND: return -EINVAL;
	case S_NOT_CONNECTED: return -ENOTCONN;
	case S_ALREADY_BOUND: return -EINVAL;
	case S_BAD_ADDR: return -EADDRNOTAVAIL;
	case S_NAME_REFUSED: return -EACCES;   /* also a datagram bind off Direct */
	case S_NO_DNS: return -EHOSTUNREACH;   /* no DNS server is reachable */
	case S_RX_EMPTY: return -EAGAIN;       /* nothing queued yet (raw_recv waits on it) */
	case S_CONN_REFUSED: return -ECONNREFUSED;   /* no loopback listener on the port */
	case S_NO_TRANSPORT:
		switch (op) {
		/* Not ECONNREFUSED: on connect it also covers a reset, a lost
		 * link and the handshake deadline, so a scanner would read a
		 * timeout as a refusal. ENOTCONN, as Rust std and Go report it. */
		case OP_CONNECT: case OP_CONNECT_NB:
		case OP_CONNECT_HOST: case OP_CONNECT_HOST_NB: return -ENOTCONN;
		case OP_BIND: case OP_LISTEN: return -EADDRINUSE;
		case OP_ACCEPT: return -ECONNABORTED;
		case OP_SEND: return -EPIPE;
		case OP_RECV: return -ECONNRESET;
		case OP_POLL: return -ENOTCONN;
		default: return -EIO;
		}
	default: return -EPROTO;
	}
}

/* Returns the body length, or -(0x10000 | status) for a service status, or
 * a negative errno for a failed call. */
static long sk_call(uint16_t op, const void *body, size_t blen, void *out, size_t cap)
{
	unsigned char *tx, *rx;
	size_t txn = SK_HDR + blen, rxn = SK_HDR + cap;
	long n;
	uint32_t port = __atomic_load_n(&sk_port, __ATOMIC_ACQUIRE);
	if (!port) {
		if (__nonos_service_port("net.sockets", &port)) return -ENETDOWN;
		__atomic_store_n(&sk_port, port, __ATOMIC_RELEASE);
	}
	tx = malloc(txn + rxn);
	if (!tx) return -ENOMEM;
	rx = tx + txn;
	uint32_t magic = SK_MAGIC, zero = 0, plen = blen;
	uint16_t ver = 1;
	memcpy(tx, &magic, 4);
	memcpy(tx + 4, &ver, 2);
	memcpy(tx + 6, &op, 2);
	memcpy(tx + 8, &zero, 4);
	memcpy(tx + 12, &zero, 4);
	memcpy(tx + 16, &plen, 4);
	if (blen) memcpy(tx + SK_HDR, body, blen);
	n = __nonos_ipc_call(port, tx, txn, rx, rxn, 0);
	if (n < SK_HDR) {
		__atomic_store_n(&sk_port, 0, __ATOMIC_RELEASE);
		free(tx);
		return n == -ETIMEDOUT ? -ETIMEDOUT : -ENETDOWN;
	}
	uint16_t status;
	memcpy(&status, rx + 8, 2);
	if (status) { free(tx); return -(0x10000 | status); }
	/* A body bigger than the buffer of the caller is a broken service (RECV is
	 * asked for at most cap): refuse it rather than return a count past
	 * what was copied. */
	n -= SK_HDR;
	if ((size_t)n > cap) { free(tx); return -EPROTO; }
	if (out && n) memcpy(out, rx + SK_HDR, n);
	free(tx);
	return n;
}

static long sk_result(uint16_t op, long r)
{
	if (r <= -0x10000 && r > -0x20000) return sk_errno(op, (uint16_t)(-r & 0xffff));
	return r;
}

static int is_status(long r, uint16_t s) { return r == -(0x10000 | s); }

hidden void __nonos_sock_release(struct nonos_ofd *o)
{
	if (o->stash_has_child) sk_call(OP_CLOSE, &o->stash_child, 4, 0, 0);
	free(o->stash);
	sk_call(OP_CLOSE, &o->handle, 4, 0, 0);
}

/* ------------------------------------------------------------ the stash */

/* One non-blocking RECV, as __nonos_sock_recv loop makes them, with the
 * same numbering: what it returns is the caller from then on. */
static long recv_once(struct nonos_ofd *o, void *buf, size_t len)
{
	unsigned char b[12];
	uint32_t want = len, seq = o->recv_seq + 1;
	memcpy(b, &o->handle, 4);
	memcpy(b + 4, &seq, 4);
	memcpy(b + 8, &want, 4);
	long r = sk_call(OP_RECV, b, sizeof b, buf, len);
	if (r != -ETIMEDOUT && r != -ENETDOWN) o->recv_seq = seq;
	return r;
}

/* Bytes a readiness check stashed, handed out first: a stream in order,
 * part now and the rest next time; a datagram whole or cut, never split
 * across two reads. -1 when nothing is stashed. Under stash_lock. */
static long stash_take(struct nonos_ofd *o, void *buf, size_t len)
{
	if (!o->stash_has) return -1;
	size_t left = o->stash_len - o->stash_at;
	size_t n = len < left ? len : left;
	memcpy(buf, o->stash + o->stash_at, n);
	o->stash_at += n;
	if (o->sock_type == SOCK_DGRAM || o->stash_at == o->stash_len) {
		o->stash_has = 0;
		o->stash_len = o->stash_at = 0;
	}
	return n;
}

/* Take what has arrived, if anything, into the stash: 1 when bytes are
 * there now, 0 when none, a negative errno when the socket has failed.
 * Under stash_lock. */
static long stash_fill(struct nonos_ofd *o)
{
	if (o->stash_has) return 1;
	if (!o->stash && !(o->stash = malloc(SK_MAX_RECV))) return -ENOMEM;
	long r = recv_once(o, o->stash, SK_MAX_RECV);
	if (r > 0) {
		o->stash_len = r;
		o->stash_at = 0;
		o->stash_has = 1;
		return 1;
	}
	if (r == 0 || r == -ETIMEDOUT || r == -ENETDOWN || is_status(r, S_NO_TRANSPORT)) return 0;
	return sk_result(OP_RECV, r);
}

/* What poll reports for a net.sockets descriptor: POLLIN, POLLOUT, and
 * POLLHUP, POLLERR or POLLRDHUP as they apply. A check that has to take
 * data or a connection off the service to see it stashes it. */
hidden int __nonos_sock_ready(struct nonos_ofd *o)
{
	int s = st(o), rev = 0;
	if (shut(&o->shut_rd)) rev |= POLLIN | POLLRDHUP;
	if (o->sock_type == SOCK_DGRAM) {
		rev |= POLLOUT;          /* a send binds a port if it needs one */
		if (!(rev & POLLIN) && (s & ST_BOUND)) {
			LOCK(o->stash_lock);
			long r = stash_fill(o);
			UNLOCK(o->stash_lock);
			if (r > 0) rev |= POLLIN;
			else if (r < 0) rev |= POLLERR;
		}
		return rev;
	}
	if (s & ST_LISTENING) {
		LOCK(o->stash_lock);
		if (!o->stash_has_child) {
			uint32_t child;
			long r = sk_call(OP_ACCEPT, &o->handle, 4, &child, 4);
			if (r >= 4) { o->stash_child = child; o->stash_has_child = 1; }
			else if (r < 0 && !is_status(r, S_NO_TRANSPORT)) rev |= POLLERR;
		}
		if (o->stash_has_child) rev |= POLLIN;
		UNLOCK(o->stash_lock);
		return rev;
	}
	if (!(s & ST_CONNECTED)) return rev | POLLOUT | POLLHUP;   /* as Linux: never connected */
	LOCK(o->stash_lock);
	int stashed = o->stash_has;
	UNLOCK(o->stash_lock);
	if (stashed) rev |= POLLIN;
	unsigned char bits;
	if (sk_call(OP_POLL, &o->handle, 4, &bits, 1) == 1) {
		if (bits & POLL_READABLE) rev |= POLLIN;
		if (bits & POLL_WRITABLE) rev |= POLLOUT;
		if (bits & POLL_FINISHED) rev |= POLLIN | POLLRDHUP;
		return rev;
	}
	/* No POLL here (the legacy stack): see whether bytes have come by
	 * taking them, and take writing as possible, as a send waits on the
	 * service anyway. */
	if (!stashed) {
		LOCK(o->stash_lock);
		long r = stash_fill(o);
		UNLOCK(o->stash_lock);
		if (r > 0) rev |= POLLIN;
		else if (r < 0) rev |= POLLERR | POLLHUP;
	}
	return rev | (shut(&o->shut_wr) ? 0 : POLLOUT);
}

/* Readiness pushed to a waiting thread (net.sockets WATCH, UNWATCH and ARM,
 * branch net-sockets-readiness-serve): the wait of poll.c. A level or a doorbell
 * entry carries bits 1 readable, 2 writable, 4 hung up, 8 failed. */
static int watch_absent;     /* the service answered WATCH as an op it lacks */

/* Have net.sockets ring thread `tid` with `token` when the readiness of o rises:
 * 1 with the level now in *level; 0 when the service does not watch this
 * socket (never connected, a datagram socket with no port, the service
 * table full, or a service with no WATCH), and poll asks as it did. */
hidden int __nonos_sock_watch(struct nonos_ofd *o, int events, uint64_t token,
                              uint32_t tid, int *level)
{
	if (__atomic_load_n(&watch_absent, __ATOMIC_RELAXED)) return 0;
	unsigned char body[20] = { 0 }, lv;
	/* A datagram socket can always send, and a hang-up or failure is told
	 * whatever was asked; with no direction asked, watch reading, which a
	 * hang-up also makes true. */
	unsigned char interest = (events & POLLIN) ? 1 : 0;
	if ((events & POLLOUT) && o->sock_type == SOCK_STREAM) interest |= 2;
	if (!interest) interest = 1;
	memcpy(body, &o->handle, 4);
	body[4] = interest;
	memcpy(body + 8, &token, 8);
	memcpy(body + 16, &tid, 4);
	long r = sk_call(OP_WATCH, body, sizeof body, &lv, 1);
	if (r == 1) { *level = lv; return 1; }
	if (is_status(r, S_BAD_OP)) __atomic_store_n(&watch_absent, 1, __ATOMIC_RELAXED);
	return 0;
}

hidden void __nonos_sock_unwatch(struct nonos_ofd *o)
{
	sk_call(OP_UNWATCH, &o->handle, 4, 0, 0);
}

/* ARM(0) from the waiting thread. The service hands back what any doorbell
 * it sent this thread carried (one may have been lost to a call, or be
 * sitting unread) with whatever else the thread has yet to be told, in the
 * reply, a doorbell under seq 0, so the thread takes readiness only from a
 * reply to its own call, never from a message anyone could have sent.
 * The reply length, or a negative number when the call failed. */
hidden long __nonos_sock_arm(void *out, size_t cap)
{
	uint64_t seq = 0;
	return sk_call(OP_ARM, &seq, 8, out, cap);
}

/* What a level or the bits of the doorbell mean to poll on o. */
hidden int __nonos_sock_bits(struct nonos_ofd *o, unsigned bits)
{
	int rev = 0;
	if (bits & 1) rev |= POLLIN;
	if (bits & 2) rev |= POLLOUT;
	if (bits & 4) rev |= POLLIN | POLLRDHUP;   /* a read ends at once */
	if (bits & 8) rev |= POLLIN | POLLERR;     /* a read returns the failure */
	if (o->sock_type == SOCK_DGRAM) rev |= POLLOUT;
	return rev;
}

static long sk_open(int type)
{
	uint16_t body[2] = { 4, type == SOCK_STREAM ? 1 : 2 };
	uint32_t handle;
	long r = sk_call(OP_SOCKET, body, sizeof body, &handle, 4);
	if (r < 0) return sk_result(OP_SOCKET, r);
	if (r < 4) return -EPROTO;
	return handle;
}

static long do_socket(int domain, int type, int proto)
{
	int base = type & ~(SOCK_NONBLOCK | SOCK_CLOEXEC);
	if (domain != AF_INET) return -EAFNOSUPPORT;
	if (base != SOCK_STREAM && base != SOCK_DGRAM) return -ESOCKTNOSUPPORT;
	if (proto && !(base == SOCK_STREAM && proto == IPPROTO_TCP)
	          && !(base == SOCK_DGRAM && proto == IPPROTO_UDP))
		return -EPROTONOSUPPORT;
	struct nonos_ofd *o = __nonos_ofd_new(K_SOCKET);
	if (!o) return -ENOMEM;
	long h = sk_open(base);
	if (h < 0) { free(o); return h; }
	o->handle = h;
	o->sock_type = base;
	o->flags = O_RDWR | (type & SOCK_NONBLOCK ? O_NONBLOCK : 0);
	long fd = __nonos_fd_install(o, 0, type & SOCK_CLOEXEC);
	if (fd < 0) __nonos_ofd_put(o);
	return fd;
}

static struct nonos_ofd *sock_get(int fd, long *err)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) { *err = -EBADF; return 0; }
	if (o->kind != K_SOCKET) { __nonos_ofd_put(o); *err = -ENOTSOCK; return 0; }
	*err = 0;   /* the callers' success paths return it as it stands */
	return o;
}

/* BIND to ip:port. The address goes to the service, which binds a datagram
 * socket on 127.0.0.0/8 for loopback alone (capsule_net_sockets
 * loopback/dgram_rule.rs). */
static long sk_bind_port(struct nonos_ofd *o, const unsigned char ip[4], uint16_t port)
{
	unsigned char b[10] = {0};
	memcpy(b, &o->handle, 4);
	memcpy(b + 4, ip, 4);
	memcpy(b + 8, &port, 2);
	long r = sk_call(OP_BIND, b, sizeof b, 0, 0);
	if (r < 0) return sk_result(OP_BIND, r);
	o->local_port = port;
	memcpy(o->local_ip, ip, 4);
	st_set(o, ST_BOUND);
	return 0;
}

static const unsigned char any_ip[4];

static long sk_bind_ephemeral(struct nonos_ofd *o, const unsigned char ip[4])
{
	for (int tries = 0; tries < 16; tries++) {
		uint16_t r16;
		__nonos_trap(CRYPTO_RANDOM, (long)&r16, 2, 0, 0, 0, 0);
		uint16_t port = 49152 + r16 % 16384;
		long r = sk_bind_port(o, ip, port);
		if (r != -EADDRINUSE) return r;
	}
	return -EADDRINUSE;
}

static long get_in(const struct sockaddr *sa, socklen_t len, unsigned char ip[4], uint16_t *port)
{
	const struct sockaddr_in *in = (const void *)sa;
	if (!sa || len < sizeof *in) return -EINVAL;
	if (in->sin_family != AF_INET) return -EAFNOSUPPORT;
	memcpy(ip, &in->sin_addr, 4);
	*port = ntohs(in->sin_port);
	return 0;
}

static void put_in(struct sockaddr *sa, socklen_t *len, const unsigned char ip[4], uint16_t port)
{
	struct sockaddr_in in = { .sin_family = AF_INET, .sin_port = htons(port) };
	memcpy(&in.sin_addr, ip, 4);
	if (!sa || !len) return;
	socklen_t n = *len < sizeof in ? *len : sizeof in;
	memcpy(sa, &in, n);
	*len = sizeof in;
}

static long do_bind(int fd, const struct sockaddr *sa, socklen_t len)
{
	long err;
	unsigned char ip[4];
	uint16_t port;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	LOCK(o->state_lock);
	if ((err = get_in(sa, len, ip, &port))) goto out;
	if (st(o) & ST_BOUND) { err = -EINVAL; goto out; }
	err = port ? sk_bind_port(o, ip, port) : sk_bind_ephemeral(o, ip);
out:
	UNLOCK(o->state_lock);
	__nonos_ofd_put(o);
	return err;
}

static long do_listen(int fd, int backlog)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	(void)backlog;
	if (!o) return err;
	LOCK(o->state_lock);
	if (o->sock_type != SOCK_STREAM) { err = -EOPNOTSUPP; goto out; }
	if (!(st(o) & ST_BOUND) && (err = sk_bind_ephemeral(o, any_ip))) goto out;
	err = sk_result(OP_LISTEN, sk_call(OP_LISTEN, &o->handle, 4, 0, 0));
	if (!err) st_set(o, ST_LISTENING);
out:
	UNLOCK(o->state_lock);
	__nonos_ofd_put(o);
	return err;
}

/* SO_RCVTIMEO: when a wait that began at `start` has run out (0 = never). */
static int timed_out(const struct nonos_ofd *o, long start)
{
	return o->rcv_timeout_ms && __nonos_now_mono_ms() - start >= o->rcv_timeout_ms;
}

static long do_accept(int fd, struct sockaddr *sa, socklen_t *len, int flags)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	uint32_t child;
	if (!o) return err;
	if (!(st(o) & ST_LISTENING)) { err = -EINVAL; goto out; }
	long start = __nonos_now_mono_ms();
	unsigned long ms = 1;
	for (;;) {
		LOCK(o->stash_lock);
		int had = o->stash_has_child;
		if (had) { child = o->stash_child; o->stash_has_child = 0; }
		UNLOCK(o->stash_lock);
		if (had) break;
		long r = sk_call(OP_ACCEPT, &o->handle, 4, &child, 4);
		if (r >= 4) break;
		if (r >= 0) { err = -EPROTO; goto out; }
		if (!is_status(r, S_NO_TRANSPORT)) { err = sk_result(OP_ACCEPT, r); goto out; }
		if ((ofd_flags(o) & O_NONBLOCK) || timed_out(o, start)) { err = -EAGAIN; goto out; }
		/* No connection waiting: slept out, 1 ms more each time up to 10,
		 * so the peer that connects gets the core on one CPU. */
		__nonos_sleep_ms(ms);
		if (ms < 10) ms++;
	}
	struct nonos_ofd *c = __nonos_ofd_new(K_SOCKET);
	if (!c) { sk_call(OP_CLOSE, &child, 4, 0, 0); err = -ENOMEM; goto out; }
	c->handle = child;
	c->sock_type = SOCK_STREAM;
	c->sock_state = ST_BOUND | ST_CONNECTED;
	LOCK(o->state_lock);
	c->local_port = o->local_port;
	UNLOCK(o->state_lock);
	c->flags = O_RDWR | (flags & SOCK_NONBLOCK ? O_NONBLOCK : 0);
	/* The service does not report the address of the peer. */
	if (sa && len) {
		unsigned char zero[4] = {0};
		put_in(sa, len, zero, 0);
	}
	err = __nonos_fd_install(c, 0, flags & SOCK_CLOEXEC);
	if (err < 0) __nonos_ofd_put(c);
out:
	__nonos_ofd_put(o);
	return err;
}

static long do_connect(int fd, const struct sockaddr *sa, socklen_t len)
{
	long err;
	unsigned char ip[4], b[10];
	uint16_t port;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	/* Held through the connect, the handshake of a blocking one included: only
	 * another change to this socket state waits on it. */
	LOCK(o->state_lock);
	if ((err = get_in(sa, len, ip, &port))) goto out;
	if (o->sock_type == SOCK_STREAM && (st(o) & ST_CONNECTED)) { err = -EISCONN; goto out; }
	if (o->sock_type == SOCK_DGRAM && !(st(o) & ST_BOUND)
	    && (err = sk_bind_ephemeral(o, any_ip))) goto out;
	memcpy(b, &o->handle, 4);
	memcpy(b + 4, ip, 4);
	memcpy(b + 8, &port, 2);
	/* A non-blocking stream connects in the background (CONNECT_NB), but
	 * not to 127.0.0.0/8: net.sockets pairs a loopback connect with its
	 * listener at once, or refuses it (ECONNREFUSED), with no network to
	 * wait on, so asking CONNECT gives that answer now. */
	int background = o->sock_type == SOCK_STREAM && (ofd_flags(o) & O_NONBLOCK) && ip[0] != 127;
	/* An address this process gave a name off Direct (names.c) goes by that
	 * name, which net.sockets sends through the tunnel unresolved. */
	unsigned char hb[8 + 254];
	size_t nl = o->sock_type == SOCK_STREAM ? __nonos_name_of(ip, (char *)hb + 8) : 0;
	uint16_t op;
	if (nl) {
		uint16_t l16 = nl;
		memcpy(hb, &o->handle, 4);
		memcpy(hb + 4, &port, 2);
		memcpy(hb + 6, &l16, 2);
		op = background ? OP_CONNECT_HOST_NB : OP_CONNECT_HOST;
		err = sk_result(op, sk_call(op, hb, 8 + nl, 0, 0));
	} else {
		op = background ? OP_CONNECT_NB : OP_CONNECT;
		err = sk_result(op, sk_call(op, b, sizeof b, 0, 0));
	}
	if (err) goto out;
	memcpy(o->peer_ip, ip, 4);
	o->peer_port = port;
	st_set(o, ST_CONNECTED | ST_BOUND);
	if (op == OP_CONNECT_NB || op == OP_CONNECT_HOST_NB) err = -EINPROGRESS;
out:
	UNLOCK(o->state_lock);
	__nonos_ofd_put(o);
	return err;
}

/* One datagram to where the socket points, under state_lock. */
static long dgram_send(struct nonos_ofd *o, const void *buf, size_t len)
{
	unsigned char *body = malloc(4 + len);
	if (!body) return -ENOMEM;
	memcpy(body, &o->handle, 4);
	memcpy(body + 4, buf, len);
	long r = sk_call(OP_SEND, body, 4 + len, 0, 0);
	free(body);
	return r < 0 ? sk_result(OP_SEND, r) : (long)len;
}

/* sendto(2) of a datagram to sa. The service sends only to where CONNECT
 * pointed the socket, so it is pointed at sa for this datagram and back at
 * its peer after, under state_lock, which every datagram send takes: no
 * send on another thread goes between. A socket with no peer stays without
 * one, as far as send(2) and getpeername are concerned. */
static long dgram_send_to(struct nonos_ofd *o, const void *buf, size_t len,
                          const struct sockaddr *sa, socklen_t alen)
{
	unsigned char ip[4], b[10];
	uint16_t port;
	long err;
	if ((err = get_in(sa, alen, ip, &port))) return err;
	if (shut(&o->shut_wr)) return -EPIPE;
	if (len > SK_MAX_SEND) return -EMSGSIZE;
	LOCK(o->state_lock);
	if (!(st(o) & ST_BOUND) && (err = sk_bind_ephemeral(o, any_ip))) goto out;
	int connected = st(o) & ST_CONNECTED;
	int same = connected && !memcmp(o->peer_ip, ip, 4) && o->peer_port == port;
	memcpy(b, &o->handle, 4);
	if (!same) {
		memcpy(b + 4, ip, 4);
		memcpy(b + 8, &port, 2);
		if ((err = sk_result(OP_CONNECT, sk_call(OP_CONNECT, b, sizeof b, 0, 0)))) goto out;
	}
	err = dgram_send(o, buf, len);
	if (!same && connected) {
		memcpy(b + 4, o->peer_ip, 4);
		memcpy(b + 8, &o->peer_port, 2);
		long back = sk_result(OP_CONNECT, sk_call(OP_CONNECT, b, sizeof b, 0, 0));
		if (back && err >= 0) err = back;
	}
out:
	UNLOCK(o->state_lock);
	return err;
}

hidden long __nonos_sock_send(struct nonos_ofd *o, const void *buf, size_t len, int flags)
{
	size_t done = 0;
	unsigned char *body;
	(void)flags;
	if (shut(&o->shut_wr)) return -EPIPE;
	if (!(st(o) & ST_CONNECTED)) return o->sock_type == SOCK_STREAM ? -ENOTCONN : -EDESTADDRREQ;
	if (o->sock_type == SOCK_DGRAM) {
		if (len > SK_MAX_SEND) return -EMSGSIZE;
		LOCK(o->state_lock);
		long r = dgram_send(o, buf, len);
		UNLOCK(o->state_lock);
		return r;
	}
	body = malloc(4 + SK_MAX_SEND);
	if (!body) return -ENOMEM;
	do {
		size_t n = len - done > SK_MAX_SEND ? SK_MAX_SEND : len - done;
		memcpy(body, &o->handle, 4);
		memcpy(body + 4, (const char *)buf + done, n);
		long r = sk_call(OP_SEND, body, 4 + n, 0, 0);
		if (r < 0) { free(body); return done ? (long)done : sk_result(OP_SEND, r); }
		done += n;
	} while (done < len);
	free(body);
	return done;
}

/* What the RECV of the service gives: the next bytes of a stream, or one datagram
 * whole, with the UDP source header ahead of it (dgram_recv). */
static long raw_recv(struct nonos_ofd *o, void *buf, size_t len, int flags)
{
	unsigned char b[12];
	int nonblock = (ofd_flags(o) & O_NONBLOCK) || (flags & MSG_DONTWAIT);
	LOCK(o->stash_lock);
	long got = stash_take(o, buf, len);
	UNLOCK(o->stash_lock);
	if (got >= 0) return got;
	if (len > SK_MAX_RECV) len = SK_MAX_RECV;
	uint32_t want = len;
	memcpy(b, &o->handle, 4);
	memcpy(b + 8, &want, 4);
	long start = __nonos_now_mono_ms();
	unsigned long nap = 1;
	for (;;) {
		/* Each read carries a new number. If the call itself fails before
		 * an answer arrives, the same number is sent again, and the service
		 * replays what it had already taken off the connection for it. */
		uint32_t seq = o->recv_seq + 1;
		memcpy(b + 4, &seq, 4);
		long r = sk_call(OP_RECV, b, sizeof b, buf, len);
		if (r != -ETIMEDOUT && r != -ENETDOWN) {
			o->recv_seq = seq;
			if (r > 0) return r;
			/* An empty success and NO_TRANSPORT both mean nothing has
			 * arrived yet; RECV does not tell a slow peer from one that has
			 * closed. POLL does, where net.tcp serves it (net.core, the
			 * standard image): FINISHED, bit 2, is the FIN of the peer with
			 * nothing left to read, the stream end of file. Where POLL
			 * fails (the legacy split stack has no op 10) nothing is
			 * inferred, neither end of file nor a reset: the read waits,
			 * or ends by SO_RCVTIMEO or O_NONBLOCK. */
			if (r < 0 && !is_status(r, S_NO_TRANSPORT) && !is_status(r, S_RX_EMPTY))
				return sk_result(OP_RECV, r);
			if (o->sock_type == SOCK_STREAM) {
				unsigned char bits;
				if (sk_call(OP_POLL, &o->handle, 4, &bits, 1) == 1 && (bits & POLL_FINISHED))
					return 0;
			}
		}
		if (nonblock || timed_out(o, start)) return -EAGAIN;
		/* Wait, more patiently the longer nothing comes: 1 ms, then up to
		 * 10 ms, rather than spin the service with calls. */
		__nonos_sleep_ms(nap);
		if (nap < 10) nap++;
	}
}

/* The UDP service puts the sender of each datagram ahead of it: four bytes of
 * IPv4 and two of port, little endian (capsule_net_udp recv/deliver.rs,
 * capsule_net_core udp/recv.rs). */
#define UDP_SOURCE 6

/* One datagram: its payload cut to len, as UDP cuts it (the rest is gone,
 those of * never the next read), its sender in ip and port, and its whole length
 * in *full. A connected socket takes its peer datagrams only, as
 * connect(2) makes a UDP socket do; any other is dropped. */
static long dgram_recv(struct nonos_ofd *o, void *buf, size_t len, int flags,
                       unsigned char ip[4], uint16_t *port, size_t *full)
{
	unsigned char *d = malloc(SK_MAX_RECV);
	if (!d) return -ENOMEM;
	for (;;) {
		long n = raw_recv(o, d, SK_MAX_RECV, flags);
		if (n < 0) { free(d); return n; }
		if (n < UDP_SOURCE) { free(d); return -EPROTO; }
		uint16_t from_port = d[4] | d[5] << 8;
		if (st(o) & ST_CONNECTED) {
			LOCK(o->state_lock);
			int theirs = !memcmp(o->peer_ip, d, 4) && o->peer_port == from_port;
			UNLOCK(o->state_lock);
			if (!theirs) continue;
		}
		size_t payload = n - UDP_SOURCE, copy = payload < len ? payload : len;
		memcpy(buf, d + UDP_SOURCE, copy);
		if (ip) memcpy(ip, d, 4);
		if (port) *port = from_port;
		*full = payload;
		free(d);
		return copy;
	}
}

/* recv(2) on a net.sockets descriptor: the sender, for a datagram, in ip
 * and port (left alone for a stream), and in *full a datagram whole
 * length those of (a stream: what was read). */
static long sock_recv_from(struct nonos_ofd *o, void *buf, size_t len, int flags,
                           unsigned char ip[4], uint16_t *port, size_t *full)
{
	if (flags & MSG_PEEK) return -EOPNOTSUPP;   /* RECV always consumes */
	if (shut(&o->shut_rd)) { *full = 0; return 0; }
	if (o->sock_type == SOCK_DGRAM) {
		if (!(st(o) & ST_BOUND)) return -EINVAL;
		long r = dgram_recv(o, buf, len, flags, ip, port, full);
		return r >= 0 && (flags & MSG_TRUNC) ? (long)*full : r;
	}
	if (!len) { *full = 0; return 0; }
	if (!(st(o) & ST_CONNECTED)) return -ENOTCONN;
	long r = raw_recv(o, buf, len, flags);
	if (r >= 0) *full = r;
	return r;
}

hidden long __nonos_sock_recv(struct nonos_ofd *o, void *buf, size_t len, int flags)
{
	size_t full;
	return sock_recv_from(o, buf, len, flags, 0, 0, &full);
}

static long do_sendto(int fd, const void *buf, size_t len, int flags,
                      const struct sockaddr *sa, socklen_t alen)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	if (sa && o->sock_type == SOCK_DGRAM) {
		err = dgram_send_to(o, buf, len, sa, alen);
		__nonos_ofd_put(o);
		return err;
	} else if (sa && o->sock_type == SOCK_STREAM && !(st(o) & ST_CONNECTED)) {
		__nonos_ofd_put(o);
		return -ENOTCONN;
	}
	err = __nonos_sock_send(o, buf, len, flags);
	__nonos_ofd_put(o);
	return err;
}

static long do_recvfrom(int fd, void *buf, size_t len, int flags,
                        struct sockaddr *sa, socklen_t *alen)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	unsigned char ip[4];
	uint16_t port;
	size_t full;
	err = sock_recv_from(o, buf, len, flags, ip, &port, &full);
	if (err >= 0 && sa && alen) {
		if (o->sock_type == SOCK_DGRAM) {
			put_in(sa, alen, ip, port);
		} else {
			LOCK(o->state_lock);
			put_in(sa, alen, o->peer_ip, o->peer_port);
			UNLOCK(o->state_lock);
		}
	}
	__nonos_ofd_put(o);
	return err;
}

static long do_names(int fd, struct sockaddr *sa, socklen_t *len, int peer)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	LOCK(o->state_lock);
	if (peer) {
		if (!(st(o) & ST_CONNECTED)) err = -ENOTCONN;
		else put_in(sa, len, o->peer_ip, o->peer_port);
	} else {
		put_in(sa, len, o->local_ip, o->local_port);
	}
	UNLOCK(o->state_lock);
	__nonos_ofd_put(o);
	return err;
}

static long do_shutdown(int fd, int how)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	LOCK(o->state_lock);
	if (how < SHUT_RD || how > SHUT_RDWR) err = -EINVAL;
	else if (!(st(o) & ST_CONNECTED)) err = -ENOTCONN;
	else {
		if (how != SHUT_WR) __atomic_store_n(&o->shut_rd, 1, __ATOMIC_RELEASE);
		if (how != SHUT_RD) __atomic_store_n(&o->shut_wr, 1, __ATOMIC_RELEASE);
	}
	UNLOCK(o->state_lock);
	__nonos_ofd_put(o);
	return err;
}

/* Options the service has no notion of are refused with ENOPROTOOPT, except
 * those a program can ask about honestly: SO_TYPE, SO_ERROR, SO_ACCEPTCONN,
 * setting SO_REUSEADDR (a port is free again when its socket closes), and
 * SO_RCVTIMEO and SO_SNDTIMEO, which the library keeps itself: a receive or
 * an accept waits at most that long, then fails EAGAIN. A send never waits
 * here (the service answers a SEND at once), so SO_SNDTIMEO is kept and
 * reported, nothing more. */
/* Options a program sets that net.sockets has no counterpart for: the
 * service has no Nagle switch, no keepalive, no buffer sizes and no TOS or
 * TTL a caller can change. Each is checked as Linux checks it, kept on the
 * socket and given back by getsockopt, and changes nothing on the wire;
 * the README says so. Unset, each reads as what the service does. */
static const struct { int level, opt, unset; } recorded_opts[] = {
	{ SOL_SOCKET, SO_REUSEADDR, 0 },
	{ SOL_SOCKET, SO_REUSEPORT, 0 },
	{ SOL_SOCKET, SO_KEEPALIVE, 0 },
	{ SOL_SOCKET, SO_BROADCAST, 0 },
	{ SOL_SOCKET, SO_OOBINLINE, 0 },
	{ SOL_SOCKET, SO_RCVBUF, SK_MAX_RECV },
	{ SOL_SOCKET, SO_SNDBUF, SK_MAX_RECV },
	{ IPPROTO_TCP, TCP_NODELAY, 0 },
	{ IPPROTO_TCP, TCP_KEEPIDLE, 7200 },
	{ IPPROTO_TCP, TCP_KEEPINTVL, 75 },
	{ IPPROTO_TCP, TCP_KEEPCNT, 9 },
	{ IPPROTO_TCP, TCP_QUICKACK, 1 },
	{ IPPROTO_IP, IP_TOS, 0 },
	{ IPPROTO_IP, IP_TTL, 64 },
};

static int recorded(int level, int opt)
{
	for (unsigned i = 0; i < sizeof recorded_opts / sizeof *recorded_opts; i++)
		if (recorded_opts[i].level == level && recorded_opts[i].opt == opt) return i;
	return -1;
}

static long do_getsockopt(int fd, int level, int opt, void *val, socklen_t *len)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	int v;
	if (!o) return err;
	if (!val || !len || *len < sizeof(int)) { err = -EINVAL; goto out; }
	int at = recorded(level, opt);
	if (at >= 0) {
		v = (__atomic_load_n(&o->opts_set, __ATOMIC_ACQUIRE) >> at & 1)
		    ? o->opt_val[at] : recorded_opts[at].unset;
		memcpy(val, &v, sizeof v);
		*len = sizeof v;
		goto out;
	}
	if (level != SOL_SOCKET) { err = -ENOPROTOOPT; goto out; }
	if (opt == SO_RCVTIMEO || opt == SO_SNDTIMEO) {
		long ms = opt == SO_RCVTIMEO ? o->rcv_timeout_ms : o->snd_timeout_ms;
		struct timeval tv = { ms / 1000, ms % 1000 * 1000 };
		if (*len < sizeof tv) { err = -EINVAL; goto out; }
		memcpy(val, &tv, sizeof tv);
		*len = sizeof tv;
		goto out;
	}
	switch (opt) {
	case SO_TYPE: v = o->sock_type; break;
	case SO_ERROR: v = 0; break;
	case SO_ACCEPTCONN: v = !!(st(o) & ST_LISTENING); break;
	case SO_DOMAIN: v = AF_INET; break;
	default: err = -ENOPROTOOPT; goto out;
	}
	memcpy(val, &v, sizeof v);
	*len = sizeof v;
out:
	__nonos_ofd_put(o);
	return err;
}

static long do_setsockopt(int fd, int level, int opt, const void *val, socklen_t len)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return err;
	if (level == SOL_SOCKET && (opt == SO_RCVTIMEO || opt == SO_SNDTIMEO)) {
		/* Kept to the millisecond, the unit every NONOS wait has; a
		 * nonzero time under 1 ms waits 1 ms rather than forever. */
		struct timeval tv;
		if (!val || len < sizeof tv) { err = -EINVAL; goto out; }
		memcpy(&tv, val, sizeof tv);
		if (tv.tv_sec < 0 || tv.tv_usec < 0 || tv.tv_usec >= 1000000) { err = -EDOM; goto out; }
		long ms = tv.tv_sec * 1000 + (tv.tv_usec + 999) / 1000;
		if (opt == SO_RCVTIMEO) o->rcv_timeout_ms = ms; else o->snd_timeout_ms = ms;
		goto out;
	}
	int at = recorded(level, opt);
	if (at < 0) { err = -ENOPROTOOPT; goto out; }
	if (!val || len < sizeof(int)) { err = -EINVAL; goto out; }
	int v;
	memcpy(&v, val, sizeof v);
	if ((opt == TCP_KEEPIDLE || opt == TCP_KEEPINTVL || opt == TCP_KEEPCNT) && v < 1) { err = -EINVAL; goto out; }
	if (opt == IP_TTL && level == IPPROTO_IP && (v < -1 || v == 0 || v > 255)) { err = -EINVAL; goto out; }
	if (opt == IP_TTL && level == IPPROTO_IP && v == -1) v = 64;     /* -1: the default */
	if ((opt == SO_RCVBUF || opt == SO_SNDBUF) && level == SOL_SOCKET && v < 0) v = 0;
	o->opt_val[at] = v;
	__atomic_fetch_or(&o->opts_set, 1 << at, __ATOMIC_RELEASE);
out:
	__nonos_ofd_put(o);
	return err;
}

/* The iovecs' total, or -EINVAL past what a call may carry. */
static long iov_total(const struct msghdr *m)
{
	size_t total = 0;
	if (m->msg_iovlen < 0) return -EINVAL;
	for (int i = 0; i < m->msg_iovlen; i++) {
		if (m->msg_iov[i].iov_len > (size_t)LONG_MAX - total) return -EINVAL;
		total += m->msg_iov[i].iov_len;
	}
	return total;
}

static int is_dgram(int fd)
{
	long err;
	struct nonos_ofd *o = sock_get(fd, &err);
	if (!o) return 0;
	int dgram = o->sock_type == SOCK_DGRAM;
	__nonos_ofd_put(o);
	return dgram;
}

/* sendmsg: the iovecs of a stream in order; a datagram gathered into one
 * datagram, to msg_name if given, as UDP sends a message whole. */
static long do_sendmsg(int fd, const struct msghdr *m, int flags)
{
	long total = 0;
	if (m->msg_controllen) return -EOPNOTSUPP;
	if (is_dgram(fd)) {
		long n = iov_total(m);
		if (n < 0) return n;
		if (n > SK_MAX_SEND) return -EMSGSIZE;
		char *one = malloc(n ? n : 1);
		if (!one) return -ENOMEM;
		for (int i = 0, at = 0; i < m->msg_iovlen; at += m->msg_iov[i].iov_len, i++)
			memcpy(one + at, m->msg_iov[i].iov_base, m->msg_iov[i].iov_len);
		long r = do_sendto(fd, one, n, flags, m->msg_name, m->msg_name ? m->msg_namelen : 0);
		free(one);
		return r;
	}
	for (int i = 0; i < m->msg_iovlen; i++) {
		long r = do_sendto(fd, m->msg_iov[i].iov_base, m->msg_iov[i].iov_len, flags, 0, 0);
		if (r < 0) return total ? total : r;
		total += r;
	}
	return total;
}

/* recvmsg: a stream fills the iovecs in turn; one datagram is scattered
 * across them, MSG_TRUNC set in msg_flags when it did not fit. */
static long do_recvmsg(int fd, struct msghdr *m, int flags)
{
	long total = 0;
	m->msg_controllen = 0;
	m->msg_flags = 0;
	if (is_dgram(fd)) {
		long n = iov_total(m);
		if (n < 0) return n;
		if (n > SK_MAX_RECV) n = SK_MAX_RECV;
		char *one = malloc(n ? n : 1);
		if (!one) return -ENOMEM;
		/* MSG_TRUNC asks for the whole length back; the copy is still
		 * what fitted. */
		long whole = do_recvfrom(fd, one, n, flags | MSG_TRUNC, m->msg_name,
		                         m->msg_name ? &m->msg_namelen : 0);
		if (whole < 0) { free(one); return whole; }
		long got = whole < n ? whole : n;
		for (int i = 0, at = 0; i < m->msg_iovlen && at < got; i++) {
			size_t take = m->msg_iov[i].iov_len < (size_t)(got - at) ? m->msg_iov[i].iov_len : (size_t)(got - at);
			memcpy(m->msg_iov[i].iov_base, one + at, take);
			at += take;
		}
		free(one);
		if (whole > got) m->msg_flags |= MSG_TRUNC;
		return (flags & MSG_TRUNC) ? whole : got;
	}
	for (int i = 0; i < m->msg_iovlen; i++) {
		if (!m->msg_iov[i].iov_len) continue;
		long r = do_recvfrom(fd, m->msg_iov[i].iov_base, m->msg_iov[i].iov_len,
		                     flags, i ? 0 : m->msg_name, i ? 0 : &m->msg_namelen);
		if (r < 0) return total ? total : r;
		total += r;
		if ((size_t)r < m->msg_iov[i].iov_len) break;
		flags |= MSG_DONTWAIT;
	}
	return total;
}

/* A socket call on a descriptor that is an AF_UNIX socket goes to unix.c;
 * 1 when it went, with the answer in *r. */
static int unix_route(long n, long a, long b, long c, long d, long e, long f, long *r)
{
	extern hidden long __nonos_unix_call(long, struct nonos_ofd *, long, long, long, long, long);
	extern hidden long __nonos_unix_sendmsg(struct nonos_ofd *, const struct msghdr *, int);
	extern hidden long __nonos_unix_recvmsg(struct nonos_ofd *, struct msghdr *, int);
	struct nonos_ofd *o = __nonos_fd_get(a);
	if (!o) return 0;
	if (o->kind != K_UNIX) { __nonos_ofd_put(o); return 0; }
	if (n == SYS_sendmsg) *r = __nonos_unix_sendmsg(o, (const void *)b, c);
	else if (n == SYS_recvmsg) *r = __nonos_unix_recvmsg(o, (void *)b, c);
	else *r = __nonos_unix_call(n, o, b, c, d, e, f);
	__nonos_ofd_put(o);
	return 1;
}

hidden long __nonos_sock_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	long r;
	*handled = 1;
	switch (n) {
	case SYS_bind: case SYS_listen: case SYS_accept: case SYS_accept4: case SYS_connect:
	case SYS_sendto: case SYS_recvfrom: case SYS_sendmsg: case SYS_recvmsg: case SYS_shutdown:
	case SYS_getsockname: case SYS_getpeername: case SYS_getsockopt: case SYS_setsockopt:
		if (unix_route(n, a, b, c, d, e, f, &r)) return r;
		break;
	}
	switch (n) {
	case SYS_socket: {
		extern hidden long __nonos_unix_socket(int, int);
		if (a == AF_UNIX) return __nonos_unix_socket(b, c);
		return do_socket(a, b, c);
	}
	case SYS_bind:        return do_bind(a, (void *)b, c);
	case SYS_listen:      return do_listen(a, b);
	case SYS_accept:      return do_accept(a, (void *)b, (void *)c, 0);
	case SYS_accept4:     return do_accept(a, (void *)b, (void *)c, d);
	case SYS_connect:     return do_connect(a, (void *)b, c);
	case SYS_sendto:      return do_sendto(a, (void *)b, c, d, (void *)e, f);
	case SYS_recvfrom:    return do_recvfrom(a, (void *)b, c, d, (void *)e, (void *)f);
	case SYS_sendmsg:     return do_sendmsg(a, (void *)b, c);
	case SYS_recvmsg:     return do_recvmsg(a, (void *)b, c);
	case SYS_shutdown:    return do_shutdown(a, b);
	case SYS_getsockname: return do_names(a, (void *)b, (void *)c, 0);
	case SYS_getpeername: return do_names(a, (void *)b, (void *)c, 1);
	case SYS_getsockopt:  return do_getsockopt(a, b, c, (void *)d, (void *)e);
	case SYS_setsockopt:  return do_setsockopt(a, b, c, (void *)d, e);
	case SYS_socketpair: {
		extern hidden long __nonos_unix_socketpair(int, int, int *);
		if (a == AF_UNIX) return __nonos_unix_socketpair(b, c, (int *)d);
		/* As Linux answers: an IP socket cannot be made in pairs. */
		return a == AF_INET || a == AF_INET6 ? -EOPNOTSUPP : -EAFNOSUPPORT;
	}
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
