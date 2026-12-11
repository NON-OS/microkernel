/*
 * A descriptor stat, size and times, the name of a preopened directory, and
 * renumbering; and the descriptor calls linked together.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

static __wasi_errno_t times(int host, const char *path, uint64_t atim, uint64_t mtim, uint32_t fst);

static m3ApiRawFunction(fd_filestat_get)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, out) (void)_ctx;
	__wasi_errno_t err;
	struct stat st;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_FILESTAT_GET, &err);
	if (!f)
		m3ApiReturn(err);
	WASI_MEM(out, 64);
	if (fstat(f->host, &st))
		m3ApiReturn(wasi_errno(errno));
	wasi_put_filestat(WASI_AT(out), &st);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_filestat_set_size)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint64_t, size)
	(void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_FILESTAT_SET_SIZE, &err);
	if (!f)
		m3ApiReturn(err);
	if (size > (uint64_t)INT64_MAX)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	m3ApiReturn(ftruncate(f->host, (off_t)size) ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_filestat_set_times)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint64_t, atim)
	m3ApiGetArg(uint64_t, mtim) m3ApiGetArg(uint32_t, fst) (void)_ctx; (void)_mem; (void)runtime;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_FILESTAT_SET_TIMES, &err);
	if (!f)
		m3ApiReturn(err);
	m3ApiReturn(times(f->host, NULL, atim, mtim, fst));
}

/* Set times on descriptor `host`, or on `path` when it is not NULL. */
static __wasi_errno_t times(int host, const char *path, uint64_t atim, uint64_t mtim, uint32_t fst)
{
	struct timespec ts[2];
	uint64_t want[2] = { atim, mtim };
	for (int i = 0; i < 2; i++) {
		uint32_t set = i ? __WASI_FSTFLAGS_MTIM : __WASI_FSTFLAGS_ATIM;
		uint32_t now = i ? __WASI_FSTFLAGS_MTIM_NOW : __WASI_FSTFLAGS_ATIM_NOW;
		if ((fst & set) && (fst & now))
			return __WASI_ERRNO_INVAL;
		ts[i].tv_sec = (time_t)(want[i] / 1000000000u);
		ts[i].tv_nsec = (long)(want[i] % 1000000000u);
		if (fst & now)
			ts[i].tv_nsec = UTIME_NOW;
		else if (!(fst & set))
			ts[i].tv_nsec = UTIME_OMIT;
	}
	int r = path ? utimensat(AT_FDCWD, path, ts, AT_SYMLINK_NOFOLLOW) : futimens(host, ts);
	return r ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS;
}

__wasi_errno_t wasi_set_times(const char *path, uint64_t atim, uint64_t mtim, uint32_t fst)
{
	return times(-1, path, atim, mtim, fst);
}

static m3ApiRawFunction(fd_prestat_get)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, out) (void)_ctx;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, 0, &err);
	if (!f || !f->guest)
		m3ApiReturn(f ? __WASI_ERRNO_BADF : err);
	WASI_MEM(out, 8);
	memset(WASI_AT(out), 0, 8);
	wasi_put32(WASI_AT(out) + 4, (uint32_t)strlen(f->guest));
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_prestat_dir_name)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, out)
	m3ApiGetArg(uint32_t, len) (void)_ctx;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, 0, &err);
	if (!f || !f->guest)
		m3ApiReturn(f ? __WASI_ERRNO_BADF : err);
	size_t n = strlen(f->guest);
	if (len < n)
		m3ApiReturn(__WASI_ERRNO_NAMETOOLONG);
	WASI_MEM(out, n);
	memcpy(WASI_AT(out), f->guest, n);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(fd_renumber)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, from) m3ApiGetArg(uint32_t, to)
	(void)_ctx; (void)_mem; (void)runtime;
	m3ApiReturn(wasi_renumber(from, to));
}

M3Result wasi_link_fd(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "fd_filestat_get", "i(ii)", &fd_filestat_get);
	WASI_LINK(m, ns, "fd_filestat_set_size", "i(iI)", &fd_filestat_set_size);
	WASI_LINK(m, ns, "fd_filestat_set_times", "i(iIIi)", &fd_filestat_set_times);
	WASI_LINK(m, ns, "fd_prestat_get", "i(ii)", &fd_prestat_get);
	WASI_LINK(m, ns, "fd_prestat_dir_name", "i(iii)", &fd_prestat_dir_name);
	WASI_LINK(m, ns, "fd_renumber", "i(ii)", &fd_renumber);
	M3Result r = wasi_link_meta(m, ns);
	return r ? r : wasi_link_io(m, ns);
}
