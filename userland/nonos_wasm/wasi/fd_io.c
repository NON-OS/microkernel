/*
 * Reading, writing and seeking a descriptor. Each scatter list a module
 * names is read out of its memory and every buffer in it held to that
 * memory before the host sees it; the host call then reads or writes the
 * the bytes of module in place.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <limits.h>
#include <sys/uio.h>
#include <unistd.h>

#include "nonos_wasi.h"

#define MAX_IOVS 1024

/* `count` iovecs at guest offset `list`, as host iovecs over guest memory. */
static int iovs(IM3Runtime runtime, void *_mem, uint32_t list, uint32_t count, struct iovec *out)
{
	if (count > MAX_IOVS || !wasi_in_memory(runtime, _mem, list, (uint64_t)count * 8))
		return 0;
	for (uint32_t i = 0; i < count; i++) {
		uint32_t at = wasi_get32(WASI_AT(list + i * 8)), len = wasi_get32(WASI_AT(list + i * 8 + 4));
		if (!wasi_in_memory(runtime, _mem, at, len))
			return 0;
		out[i] = (struct iovec){ WASI_AT(at), len };
	}
	return 1;
}

/* read and write, at the offset of the file or at `off`: the four calls share this. */
static const void *transfer(IM3Runtime runtime, uint64_t *_sp, void *_mem, int write, int at)
{
	m3ApiReturnType(uint32_t)
	m3ApiGetArg(uint32_t, fd)
	m3ApiGetArg(uint32_t, list)
	m3ApiGetArg(uint32_t, count)
	uint64_t off = 0;
	if (at) {
		m3ApiGetArg(uint64_t, o)
		off = o;
	}
	m3ApiGetArg(uint32_t, done)
	__wasi_errno_t err;
	__wasi_rights_t need = (write ? __WASI_RIGHTS_FD_WRITE : __WASI_RIGHTS_FD_READ) |
		(at ? __WASI_RIGHTS_FD_SEEK : 0);
	wasi_fd *f = wasi_get(fd, need, &err);
	struct iovec v[MAX_IOVS];
	if (!f)
		m3ApiReturn(err);
	if (!iovs(runtime, _mem, list, count, v))
		m3ApiTrap(m3Err_trapOutOfBoundsMemoryAccess);
	WASI_MEM(done, 4);
	if (at && off > (uint64_t)LLONG_MAX)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	ssize_t n = write ? (at ? pwritev(f->host, v, (int)count, (off_t)off) : writev(f->host, v, (int)count))
			  : (at ? preadv(f->host, v, (int)count, (off_t)off) : readv(f->host, v, (int)count));
	if (n < 0)
		m3ApiReturn(wasi_errno(errno));
	wasi_put32(WASI_AT(done), (uint32_t)n);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_read) { (void)_ctx; return transfer(runtime, _sp, _mem, 0, 0); }
static m3ApiRawFunction(fd_write) { (void)_ctx; return transfer(runtime, _sp, _mem, 1, 0); }
static m3ApiRawFunction(fd_pread) { (void)_ctx; return transfer(runtime, _sp, _mem, 0, 1); }
static m3ApiRawFunction(fd_pwrite) { (void)_ctx; return transfer(runtime, _sp, _mem, 1, 1); }

static m3ApiRawFunction(fd_seek)
{
	m3ApiReturnType(uint32_t)
	m3ApiGetArg(uint32_t, fd)
	m3ApiGetArg(int64_t, delta)
	m3ApiGetArg(uint32_t, whence)
	m3ApiGetArg(uint32_t, result)
	static const int how[] = { SEEK_SET, SEEK_CUR, SEEK_END };
	__wasi_errno_t err;
	/* Asking where it is needs only TELL; moving it needs SEEK. */
	__wasi_rights_t need = delta == 0 && whence == __WASI_WHENCE_CUR ? __WASI_RIGHTS_FD_TELL
									 : __WASI_RIGHTS_FD_SEEK;
	wasi_fd *f = wasi_get(fd, need, &err);
	(void)_ctx;
	if (!f)
		m3ApiReturn(err);
	WASI_MEM(result, 8);
	if (whence > 2)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	off_t at = lseek(f->host, (off_t)delta, how[whence]);
	if (at < 0)
		m3ApiReturn(wasi_errno(errno));
	wasi_put64(WASI_AT(result), (uint64_t)at);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_tell)
{
	m3ApiReturnType(uint32_t)
	m3ApiGetArg(uint32_t, fd)
	m3ApiGetArg(uint32_t, result)
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_TELL, &err);
	(void)_ctx;
	if (!f)
		m3ApiReturn(err);
	WASI_MEM(result, 8);
	off_t at = lseek(f->host, 0, SEEK_CUR);
	if (at < 0)
		m3ApiReturn(wasi_errno(errno));
	wasi_put64(WASI_AT(result), (uint64_t)at);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_io(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "fd_read", "i(iiii)", &fd_read);
	WASI_LINK(m, ns, "fd_write", "i(iiii)", &fd_write);
	WASI_LINK(m, ns, "fd_pread", "i(iiiIi)", &fd_pread);
	WASI_LINK(m, ns, "fd_pwrite", "i(iiiIi)", &fd_pwrite);
	WASI_LINK(m, ns, "fd_seek", "i(iIii)", &fd_seek);
	WASI_LINK(m, ns, "fd_tell", "i(ii)", &fd_tell);
	return m3Err_none;
}
