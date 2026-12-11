/*
 * Receiving and sending on a descriptor that is a socket, and accepting
 * on one that listens. The table holds a socket only when it was handed
 * one; on any other descriptor the answer of the host (ENOTSOCK) is the
 those of * module.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <unistd.h>

#include "nonos_wasi.h"

#define MAX_IOVS 1024

static int gather(IM3Runtime runtime, void *_mem, uint32_t list, uint32_t count, struct iovec *v)
{
	if (count > MAX_IOVS || !wasi_in_memory(runtime, _mem, list, (uint64_t)count * 8))
		return 0;
	for (uint32_t i = 0; i < count; i++) {
		uint32_t at = wasi_get32(WASI_AT(list + i * 8)), len = wasi_get32(WASI_AT(list + i * 8 + 4));
		if (!wasi_in_memory(runtime, _mem, at, len))
			return 0;
		v[i] = (struct iovec){ WASI_AT(at), len };
	}
	return 1;
}

static m3ApiRawFunction(sock_recv)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, list)
	m3ApiGetArg(uint32_t, count) m3ApiGetArg(uint32_t, flags) m3ApiGetArg(uint32_t, got)
	m3ApiGetArg(uint32_t, out_flags) (void)_ctx;
	__wasi_errno_t err;
	struct iovec v[MAX_IOVS];
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_READ, &err);
	if (!f)
		m3ApiReturn(err);
	if (!gather(runtime, _mem, list, count, v))
		m3ApiTrap(m3Err_trapOutOfBoundsMemoryAccess);
	WASI_MEM(got, 4);
	WASI_MEM(out_flags, 2);
	/* PEEK is 1 and WAITALL 2 in WASI. */
	if (flags & ~3u)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	struct msghdr m = { .msg_iov = v, .msg_iovlen = count };
	ssize_t n = recvmsg(f->host, &m, (flags & 1 ? MSG_PEEK : 0) | (flags & 2 ? MSG_WAITALL : 0));
	if (n < 0)
		m3ApiReturn(wasi_errno(errno));
	wasi_put32(WASI_AT(got), (uint32_t)n);
	wasi_put16(WASI_AT(out_flags), m.msg_flags & MSG_TRUNC ? 1 : 0);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(sock_send)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, list)
	m3ApiGetArg(uint32_t, count) m3ApiGetArg(uint32_t, flags) m3ApiGetArg(uint32_t, sent) (void)_ctx;
	__wasi_errno_t err;
	struct iovec v[MAX_IOVS];
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_WRITE, &err);
	if (!f)
		m3ApiReturn(err);
	if (!gather(runtime, _mem, list, count, v))
		m3ApiTrap(m3Err_trapOutOfBoundsMemoryAccess);
	WASI_MEM(sent, 4);
	if (flags)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	struct msghdr m = { .msg_iov = v, .msg_iovlen = count };
	ssize_t n = sendmsg(f->host, &m, MSG_NOSIGNAL);
	if (n < 0)
		m3ApiReturn(wasi_errno(errno));
	wasi_put32(WASI_AT(sent), (uint32_t)n);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

/* A connection accepted on a listening socket gets the inheritable rights of the listener. */
static m3ApiRawFunction(sock_accept)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, flags)
	m3ApiGetArg(uint32_t, out) (void)_ctx;
	__wasi_errno_t err;
	uint32_t got;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_SOCK_ACCEPT, &err);
	if (!f)
		m3ApiReturn(err);
	WASI_MEM(out, 4);
	if (flags & ~(uint32_t)__WASI_FDFLAGS_NONBLOCK)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	int h = accept4(f->host, NULL, NULL, SOCK_CLOEXEC | (flags ? SOCK_NONBLOCK : 0));
	if (h < 0)
		m3ApiReturn(wasi_errno(errno));
	if ((err = wasi_add(SLOT_FILE, h, NULL, f->inheriting, f->inheriting, (__wasi_fdflags_t)flags,
		     __WASI_FILETYPE_SOCKET_STREAM, &got))) {
		close(h);
		m3ApiReturn(err);
	}
	wasi_put32(WASI_AT(out), got);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_sock(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "sock_recv", "i(iiiiii)", &sock_recv);
	WASI_LINK(m, ns, "sock_send", "i(iiiii)", &sock_send);
	WASI_LINK(m, ns, "sock_accept", "i(iii)", &sock_accept);
	return m3Err_none;
}
