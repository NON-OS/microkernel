/*
 * path_open: a file or directory below a directory descriptor, opened with
 * no more rights than that directory may hand on. The path is resolved by
 * path.c, so it never leaves the directory, and the last component is
 * opened without following a link: the walk followed it already when the
 * module asked, and otherwise a link there is ELOOP, as WASI has it.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

static const __wasi_rights_t WRITES = __WASI_RIGHTS_FD_WRITE | __WASI_RIGHTS_FD_ALLOCATE |
	__WASI_RIGHTS_FD_FILESTAT_SET_SIZE;
static const __wasi_rights_t READS = __WASI_RIGHTS_FD_READ | __WASI_RIGHTS_FD_READDIR;

static int host_flags(uint32_t oflags, __wasi_rights_t base, uint32_t fdflags)
{
	int f = O_CLOEXEC | O_NOFOLLOW;
	int r = (base & READS) != 0, w = (base & WRITES) != 0;
	f |= r && w ? O_RDWR : w ? O_WRONLY : O_RDONLY;
	f |= oflags & __WASI_OFLAGS_CREAT ? O_CREAT : 0;
	f |= oflags & __WASI_OFLAGS_DIRECTORY ? O_DIRECTORY : 0;
	f |= oflags & __WASI_OFLAGS_EXCL ? O_EXCL : 0;
	f |= oflags & __WASI_OFLAGS_TRUNC ? O_TRUNC : 0;
	f |= fdflags & __WASI_FDFLAGS_APPEND ? O_APPEND : 0;
	f |= fdflags & __WASI_FDFLAGS_NONBLOCK ? O_NONBLOCK : 0;
	f |= fdflags & (__WASI_FDFLAGS_SYNC | __WASI_FDFLAGS_RSYNC) ? O_SYNC : 0;
	f |= fdflags & __WASI_FDFLAGS_DSYNC ? O_DSYNC : 0;
	return f;
}

static m3ApiRawFunction(path_open)
{
	m3ApiReturnType(uint32_t)
	m3ApiGetArg(uint32_t, dirfd) m3ApiGetArg(uint32_t, lookup) m3ApiGetArg(uint32_t, path)
	m3ApiGetArg(uint32_t, path_len) m3ApiGetArg(uint32_t, oflags) m3ApiGetArg(uint64_t, base)
	m3ApiGetArg(uint64_t, inheriting) m3ApiGetArg(uint32_t, fdflags) m3ApiGetArg(uint32_t, out)
	(void)_ctx;
	__wasi_errno_t err;
	__wasi_rights_t need = __WASI_RIGHTS_PATH_OPEN |
		(oflags & __WASI_OFLAGS_CREAT ? __WASI_RIGHTS_PATH_CREATE_FILE : 0) |
		(oflags & __WASI_OFLAGS_TRUNC ? __WASI_RIGHTS_PATH_FILESTAT_SET_SIZE : 0);
	wasi_fd *dir = wasi_get(dirfd, need, &err);
	char host[PATH_MAX];
	if (!dir)
		m3ApiReturn(err);
	WASI_MEM(path, path_len);
	WASI_MEM(out, 4);
	base &= dir->inheriting;
	inheriting &= dir->inheriting;
	if ((err = wasi_resolve(dir, (const char *)WASI_AT(path), path_len,
		     lookup & __WASI_LOOKUPFLAGS_SYMLINK_FOLLOW, host)))
		m3ApiReturn(err);
	int flags = host_flags(oflags, base, fdflags);
	int h = open(host, flags, 0666);
	/* A directory opens to read whatever rights were asked of it. */
	if (h < 0 && errno == EISDIR && !(oflags & (__WASI_OFLAGS_CREAT | __WASI_OFLAGS_TRUNC)))
		h = open(host, (flags & ~(O_WRONLY | O_RDWR)) | O_DIRECTORY, 0);
	if (h < 0)
		m3ApiReturn(wasi_errno(errno));
	struct stat st;
	char *keep = strdup(host);
	uint32_t fd;
	if (fstat(h, &st) || !keep) {
		err = keep ? wasi_errno(errno) : __WASI_ERRNO_NOMEM;
		close(h);
		free(keep);
		m3ApiReturn(err);
	}
	wasi_kind kind = S_ISDIR(st.st_mode) ? SLOT_DIR : SLOT_FILE;
	if ((err = wasi_add(kind, h, keep, base, inheriting, (__wasi_fdflags_t)fdflags,
		     wasi_filetype(st.st_mode), &fd))) {
		close(h);
		free(keep);
		m3ApiReturn(err);
	}
	wasi_put32(WASI_AT(out), fd);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_open(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "path_open", "i(iiiiiIIii)", &path_open);
	return m3Err_none;
}
