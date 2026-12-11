/*
 * A name stat and times, and links: made, read and followed only below
 * the descriptors they name. The target of a symbolic link is the module
 * text and may not be absolute, so following it later stays below its
 * directory (path.c refuses one that would leave it).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

static m3ApiRawFunction(path_filestat_get)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, lookup)
	m3ApiGetArg(uint32_t, path) m3ApiGetArg(uint32_t, len) m3ApiGetArg(uint32_t, out) (void)_ctx;
	char host[PATH_MAX];
	struct stat st;
	WASI_MEM(path, len);
	WASI_MEM(out, 64);
	int follow = lookup & __WASI_LOOKUPFLAGS_SYMLINK_FOLLOW;
	__wasi_errno_t err = wasi_named(fd, __WASI_RIGHTS_PATH_FILESTAT_GET, (const char *)WASI_AT(path), len,
		follow, host);
	if (err)
		m3ApiReturn(err);
	if (lstat(host, &st))
		m3ApiReturn(wasi_errno(errno));
	wasi_put_filestat(WASI_AT(out), &st);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(path_filestat_set_times)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, lookup)
	m3ApiGetArg(uint32_t, path) m3ApiGetArg(uint32_t, len) m3ApiGetArg(uint64_t, atim)
	m3ApiGetArg(uint64_t, mtim) m3ApiGetArg(uint32_t, fst) (void)_ctx;
	char host[PATH_MAX];
	WASI_MEM(path, len);
	int follow = lookup & __WASI_LOOKUPFLAGS_SYMLINK_FOLLOW;
	__wasi_errno_t err = wasi_named(fd, __WASI_RIGHTS_PATH_FILESTAT_SET_TIMES, (const char *)WASI_AT(path),
		len, follow, host);
	m3ApiReturn(err ? err : wasi_set_times(host, atim, mtim, fst));
}

static m3ApiRawFunction(path_link)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, lookup)
	m3ApiGetArg(uint32_t, old) m3ApiGetArg(uint32_t, old_len) m3ApiGetArg(uint32_t, new_fd)
	m3ApiGetArg(uint32_t, new) m3ApiGetArg(uint32_t, new_len) (void)_ctx;
	char from[PATH_MAX], to[PATH_MAX];
	WASI_MEM(old, old_len);
	WASI_MEM(new, new_len);
	int follow = lookup & __WASI_LOOKUPFLAGS_SYMLINK_FOLLOW;
	__wasi_errno_t err = wasi_named(fd, __WASI_RIGHTS_PATH_LINK_SOURCE, (const char *)WASI_AT(old), old_len,
		follow, from);
	if (!err)
		err = wasi_named(new_fd, __WASI_RIGHTS_PATH_LINK_TARGET, (const char *)WASI_AT(new), new_len, 0, to);
	if (err)
		m3ApiReturn(err);
	m3ApiReturn(link(from, to) ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(path_symlink)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, target) m3ApiGetArg(uint32_t, target_len)
	m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, path) m3ApiGetArg(uint32_t, len) (void)_ctx;
	char host[PATH_MAX], text[PATH_MAX];
	WASI_MEM(target, target_len);
	WASI_MEM(path, len);
	if (target_len == 0 || target_len >= sizeof text)
		m3ApiReturn(target_len ? __WASI_ERRNO_NAMETOOLONG : __WASI_ERRNO_NOENT);
	memcpy(text, WASI_AT(target), target_len);
	text[target_len] = '\0';
	if (strlen(text) != target_len)
		m3ApiReturn(__WASI_ERRNO_ILSEQ);
	if (text[0] == '/')
		m3ApiReturn(__WASI_ERRNO_NOTCAPABLE);
	__wasi_errno_t err = wasi_named(fd, __WASI_RIGHTS_PATH_SYMLINK, (const char *)WASI_AT(path), len, 0, host);
	if (err)
		m3ApiReturn(err);
	m3ApiReturn(symlink(text, host) ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(path_readlink)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, path)
	m3ApiGetArg(uint32_t, len) m3ApiGetArg(uint32_t, buf) m3ApiGetArg(uint32_t, buf_len)
	m3ApiGetArg(uint32_t, used) (void)_ctx;
	char host[PATH_MAX];
	WASI_MEM(path, len);
	WASI_MEM(buf, buf_len);
	WASI_MEM(used, 4);
	__wasi_errno_t err = wasi_named(fd, __WASI_RIGHTS_PATH_READLINK, (const char *)WASI_AT(path), len, 0, host);
	if (err)
		m3ApiReturn(err);
	ssize_t n = readlink(host, (char *)WASI_AT(buf), buf_len);
	if (n < 0)
		m3ApiReturn(wasi_errno(errno));
	wasi_put32(WASI_AT(used), (uint32_t)n);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_path(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "path_filestat_get", "i(iiiii)", &path_filestat_get);
	WASI_LINK(m, ns, "path_filestat_set_times", "i(iiiiIIi)", &path_filestat_set_times);
	WASI_LINK(m, ns, "path_link", "i(iiiiiii)", &path_link);
	WASI_LINK(m, ns, "path_symlink", "i(iiiii)", &path_symlink);
	WASI_LINK(m, ns, "path_readlink", "i(iiiiii)", &path_readlink);
	M3Result r = wasi_link_open(m, ns);
	return r ? r : wasi_link_dir(m, ns);
}
