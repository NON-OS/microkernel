/*
 * Waiting: poll_oneoff on clocks and on descriptors ready to read or
 * write, and the socket calls on a descriptor that is a socket. A clock
 * subscription becomes the timeout of the poll, the earliest one; every
 * subscription that is due when the poll returns gives its event.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <poll.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <time.h>

#include "nonos_wasi.h"

#define MAX_SUBS 256

int wasi_clock(uint32_t id, clockid_t *out);

static uint64_t now(clockid_t c)
{
	struct timespec ts;
	clock_gettime(c, &ts);
	return (uint64_t)ts.tv_sec * 1000000000u + (uint64_t)ts.tv_nsec;
}

/* Nanoseconds until clock subscription `s` is due, or -1 if its clock is unknown. */
static int64_t due_in(const uint8_t *s)
{
	clockid_t c;
	if (!wasi_clock(wasi_get32(s + 16), &c))
		return -1;
	uint64_t t = wasi_get64(s + 24), at = now(c);
	if (!(s[40] & __WASI_SUBCLOCKFLAGS_SUBSCRIPTION_CLOCK_ABSTIME))
		return t > INT64_MAX ? INT64_MAX : (int64_t)t;
	return t <= at ? 0 : (int64_t)(t - at > INT64_MAX ? INT64_MAX : t - at);
}

static void event(uint8_t *e, const uint8_t *s, uint16_t err, uint16_t hangup)
{
	for (int i = 0; i < 32; i++)
		e[i] = 0;
	for (int i = 0; i < 8; i++)
		e[i] = s[i];
	wasi_put16(e + 8, err);
	e[10] = s[8];
	wasi_put16(e + 24, hangup);
}

static m3ApiRawFunction(poll_oneoff)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, in) m3ApiGetArg(uint32_t, out)
	m3ApiGetArg(uint32_t, n) m3ApiGetArg(uint32_t, done) (void)_ctx;
	struct pollfd fds[MAX_SUBS];
	int slot[MAX_SUBS], nfds = 0;
	int64_t wait = -1;
	if (n == 0 || n > MAX_SUBS)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	WASI_MEM(in, (uint64_t)n * 48);
	WASI_MEM(out, (uint64_t)n * 32);
	WASI_MEM(done, 4);
	for (uint32_t i = 0; i < n; i++) {
		const uint8_t *s = WASI_AT(in + i * 48);
		slot[i] = -1;
		if (s[8] == __WASI_EVENTTYPE_CLOCK) {
			int64_t d = due_in(s);
			if (d >= 0 && (wait < 0 || d < wait))
				wait = d;
			continue;
		}
		__wasi_errno_t err;
		wasi_fd *f = wasi_get(wasi_get32(s + 16), __WASI_RIGHTS_POLL_FD_READWRITE, &err);
		if (f) {
			fds[nfds] = (struct pollfd){ f->host, s[8] == __WASI_EVENTTYPE_FD_READ ? POLLIN : POLLOUT, 0 };
			slot[i] = nfds++;
		}
	}
	int ms = wait < 0 ? -1 : (int)((wait + 999999) / 1000000 > INT32_MAX ? INT32_MAX : (wait + 999999) / 1000000);
	if (poll(fds, (nfds_t)nfds, ms) < 0 && errno != EINTR)
		m3ApiReturn(wasi_errno(errno));
	uint32_t got = 0;
	for (uint32_t i = 0; i < n; i++) {
		const uint8_t *s = WASI_AT(in + i * 48);
		uint8_t *e = WASI_AT(out + got * 32);
		__wasi_errno_t err;
		if (s[8] == __WASI_EVENTTYPE_CLOCK) {
			int64_t d = due_in(s);
			if (d > 0)
				continue;
			event(e, s, d < 0 ? __WASI_ERRNO_INVAL : __WASI_ERRNO_SUCCESS, 0);
		} else if (slot[i] < 0) {
			/* A descriptor it may not poll is answered at once, with why. */
			wasi_get(wasi_get32(s + 16), __WASI_RIGHTS_POLL_FD_READWRITE, &err);
			event(e, s, err, 0);
		} else if (fds[slot[i]].revents) {
			short r = fds[slot[i]].revents;
			event(e, s, r & POLLNVAL ? __WASI_ERRNO_BADF : __WASI_ERRNO_SUCCESS, r & POLLHUP ? 1 : 0);
			wasi_put64(e + 16, 1);
		} else {
			continue;
		}
		got++;
	}
	wasi_put32(WASI_AT(done), got);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(sock_shutdown)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, how) (void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_SOCK_SHUTDOWN, &err);
	if (!f)
		m3ApiReturn(err);
	/* RD is 1 and WR 2, so both is 3. */
	if (how == 0 || how > 3)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	int h = how == 3 ? SHUT_RDWR : how == 1 ? SHUT_RD : SHUT_WR;
	m3ApiReturn(shutdown(f->host, h) ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_poll(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "poll_oneoff", "i(iiii)", &poll_oneoff);
	WASI_LINK(m, ns, "sock_shutdown", "i(ii)", &sock_shutdown);
	return wasi_link_sock(m, ns);
}
