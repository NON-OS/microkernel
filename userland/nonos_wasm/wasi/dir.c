/*
 * A directory entries, and the calls that make and take away names below
 * one: each path resolved below its descriptor (path.c), never following a
 * link at its last component, so they act on the name itself.
 */
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

static uint8_t dirent_type(unsigned char t)
{
	switch (t) {
	case DT_REG: return __WASI_FILETYPE_REGULAR_FILE;
	case DT_DIR: return __WASI_FILETYPE_DIRECTORY;
	case DT_LNK: return __WASI_FILETYPE_SYMBOLIC_LINK;
	case DT_CHR: return __WASI_FILETYPE_CHARACTER_DEVICE;
	case DT_BLK: return __WASI_FILETYPE_BLOCK_DEVICE;
	case DT_SOCK: return __WASI_FILETYPE_SOCKET_STREAM;
	default: return __WASI_FILETYPE_UNKNOWN;
	}
}

/*
 * Entries from `cookie` on, each a 24-byte header (next cookie, inode, name
 * length, type) and its name, as many as fit; the last may be cut, and a
 * full buffer tells the module to ask again from the last cookie it read.
 */
static m3ApiRawFunction(fd_readdir)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, buf)
	m3ApiGetArg(uint32_t, buf_len) m3ApiGetArg(uint64_t, cookie) m3ApiGetArg(uint32_t, used)
	(void)_ctx;
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, __WASI_RIGHTS_FD_READDIR, &err);
	if (!f)
		m3ApiReturn(err);
	if (f->kind != SLOT_DIR)
		m3ApiReturn(__WASI_ERRNO_NOTDIR);
	WASI_MEM(buf, buf_len);
	WASI_MEM(used, 4);
	DIR *d = opendir(f->path);
	if (!d)
		m3ApiReturn(wasi_errno(errno));
	uint8_t *to = WASI_AT(buf), head[24];
	uint32_t at = 0;
	uint64_t i = 0;
	struct dirent *e;
	while (at < buf_len && (e = readdir(d))) {
		if (i++ < cookie)
			continue;
		size_t n = strlen(e->d_name);
		memset(head, 0, sizeof head);
		wasi_put64(head, i);
		wasi_put64(head + 8, (uint64_t)e->d_ino);
		wasi_put32(head + 16, (uint32_t)n);
		head[20] = dirent_type(e->d_type);
		for (size_t k = 0; k < sizeof head + n && at < buf_len; k++, at++)
			to[at] = k < sizeof head ? head[k] : (uint8_t)e->d_name[k - sizeof head];
	}
	closedir(d);
	wasi_put32(WASI_AT(used), at);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

#define PATH_CALL(name, right, act) \
	static m3ApiRawFunction(name) \
	{ \
		m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, path) \
		m3ApiGetArg(uint32_t, len) (void)_ctx; \
		char host[PATH_MAX]; \
		WASI_MEM(path, len); \
		__wasi_errno_t err = wasi_named(fd, right, (const char *)WASI_AT(path), len, 0, host); \
		if (err) \
			m3ApiReturn(err); \
		m3ApiReturn(act ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS); \
	}

PATH_CALL(path_create_directory, __WASI_RIGHTS_PATH_CREATE_DIRECTORY, mkdir(host, 0777))
PATH_CALL(path_remove_directory, __WASI_RIGHTS_PATH_REMOVE_DIRECTORY, rmdir(host))
PATH_CALL(path_unlink_file, __WASI_RIGHTS_PATH_UNLINK_FILE, unlink(host))

static m3ApiRawFunction(path_rename)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, fd) m3ApiGetArg(uint32_t, old)
	m3ApiGetArg(uint32_t, old_len) m3ApiGetArg(uint32_t, new_fd) m3ApiGetArg(uint32_t, new)
	m3ApiGetArg(uint32_t, new_len) (void)_ctx;
	char from[PATH_MAX], to[PATH_MAX];
	WASI_MEM(old, old_len);
	WASI_MEM(new, new_len);
	__wasi_errno_t err =
		wasi_named(fd, __WASI_RIGHTS_PATH_RENAME_SOURCE, (const char *)WASI_AT(old), old_len, 0, from);
	if (!err)
		err = wasi_named(new_fd, __WASI_RIGHTS_PATH_RENAME_TARGET, (const char *)WASI_AT(new), new_len, 0, to);
	if (err)
		m3ApiReturn(err);
	m3ApiReturn(rename(from, to) ? wasi_errno(errno) : __WASI_ERRNO_SUCCESS);
}

M3Result wasi_link_dir(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "fd_readdir", "i(iiiIi)", &fd_readdir);
	WASI_LINK(m, ns, "path_create_directory", "i(iii)", &path_create_directory);
	WASI_LINK(m, ns, "path_remove_directory", "i(iii)", &path_remove_directory);
	WASI_LINK(m, ns, "path_unlink_file", "i(iii)", &path_unlink_file);
	WASI_LINK(m, ns, "path_rename", "i(iiiiii)", &path_rename);
	return m3Err_none;
}

/* One path below directory descriptor `fd`, which must hold `need`. */
__wasi_errno_t wasi_named(uint32_t fd, __wasi_rights_t need, const char *path, uint32_t len, int follow,
	char host[PATH_MAX])
{
	__wasi_errno_t err;
	wasi_fd *dir = wasi_get(fd, need, &err);
	return dir ? wasi_resolve(dir, path, len, follow, host) : err;
}
