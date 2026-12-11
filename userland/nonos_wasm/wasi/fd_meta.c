/*
 * What is done to a descriptor whole: closing and syncing it, advice and
 * allocation, and its flags and rights (which only ever narrow).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

/* The calls that take a descriptor and nothing else. */
static m3ApiRawFunction(fd_close)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) (void)_ctx; (void)_mem; (void)runtime;
	m3ApiReturn(wasi_close(fd));
}

static __wasi_errno_t synced(uint32_t fd, __wasi_rights_t need, int data)
{
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, need, &err);
	if (!f)
		return err;
	return (data ? fdatasync(f->host) : fsync(f->host)) ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS;
}

static m3ApiRawFunction(fd_sync)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) (void)_ctx; (void)_mem; (void)runtime;
	m3ApiReturn(synced(fd, __WASI_RIGHTS_FD_SYNC, 0));
}

static m3ApiRawFunction(fd_datasync)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) (void)_ctx; (void)_mem; (void)runtime;
	m3ApiReturn(synced(fd, __WASI_RIGHTS_FD_DATASYNC, 1));
}

static m3ApiRawFunction(fd_advise)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint64_t, off)
	m3ApiGetArg(uint64_t, len) m3ApiGetArg(uint32_t, advice) (void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_ADVISE, &err);
	if (!f)
		m3ApiReturn(err);
	if (advice > 5)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	/* Advice is a hint: a file system that takes none has nothing to do. */
	int r = posix_fadvise(f->host, (off_t)off, (off_t)len, (int)advice);
	m3ApiReturn(r && r != ENOSYS ? wasi_errno(r) : __WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_allocate)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint64_t, off)
	m3ApiGetArg(uint64_t, len) (void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_ALLOCATE, &err);
	if (!f)
		m3ApiReturn(err);
	int r = posix_fallocate(f->host, (off_t)off, (off_t)len);
	m3ApiReturn(r ? wasi_errno(r) : __WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_fdstat_get)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, out) (void)_ctx;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, 0, &err);
	if (!f)
		m3ApiReturn(err);
	WASI_MEM(out, 24);
	uint8_t *to = WASI_AT(out);
	memset(to, 0, 24);
	to[0] = f->filetype;
	wasi_put16(to + 2, f->flags);
	wasi_put64(to + 8, f->base);
	wasi_put64(to + 16, f->inheriting);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_fdstat_set_flags)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, flags)
	(void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_FDSTAT_SET_FLAGS, &err);
	if (!f)
		m3ApiReturn(err);
	/* Only append and non-blocking change on an open descriptor. */
	if (flags & ~(__WASI_FDFLAGS_APPEND | __WASI_FDFLAGS_NONBLOCK))
		m3ApiReturn(__WASI_ERRNO_NOTSUP);
	int host = fcntl(f->host, F_GETFL);
	if (host < 0)
		m3ApiReturn(wasi_errno(errno));
	host &= ~(O_APPEND | O_NONBLOCK);
	host |= (flags & __WASI_FDFLAGS_APPEND ? O_APPEND : 0) | (flags & __WASI_FDFLAGS_NONBLOCK ? O_NONBLOCK : 0);
	if (fcntl(f->host, F_SETFL, host) < 0)
		m3ApiReturn(wasi_errno(errno));
	f->flags = (__wasi_fdflags_t)flags;
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_fdstat_set_rights)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint64_t, base)
	m3ApiGetArg(uint64_t, inheriting) (void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, 0, &err);
	if (!f)
		m3ApiReturn(err);
	if ((base & ~f->base) || (inheriting & ~f->inheriting))
		m3ApiReturn(__WASI_ERRNO_NOTCAPABLE);
	f->base = base;
	f->inheriting = inheriting;
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_meta(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "fd_close", "i(i)", &fd_close);
	WASI_LINK(m, ns, "fd_sync", "i(i)", &fd_sync);
	WASI_LINK(m, ns, "fd_datasync", "i(i)", &fd_datasync);
	WASI_LINK(m, ns, "fd_advise", "i(iIIi)", &fd_advise);
	WASI_LINK(m, ns, "fd_allocate", "i(iII)", &fd_allocate);
	WASI_LINK(m, ns, "fd_fdstat_get", "i(ii)", &fd_fdstat_get);
	WASI_LINK(m, ns, "fd_fdstat_set_flags", "i(ii)", &fd_fdstat_set_flags);
	WASI_LINK(m, ns, "fd_fdstat_set_rights", "i(iII)", &fd_fdstat_set_rights);
	return m3Err_none;
}
