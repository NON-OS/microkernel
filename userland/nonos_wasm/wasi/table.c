/*
 * The descriptors of the module: each a host descriptor with the rights it was
 * given. A call names a descriptor and the rights it needs; one the table
 * does not hold is EBADF, one without those rights ENOTCAPABLE, so a module
 * never acts on a host descriptor it was not handed.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

static wasi_fd table[WASI_MAX_FDS];

wasi_fd *wasi_get(uint32_t fd, __wasi_rights_t need, __wasi_errno_t *err)
{
	if (fd >= WASI_MAX_FDS || table[fd].kind == SLOT_FREE) {
		*err = __WASI_ERRNO_BADF;
		return NULL;
	}
	if ((table[fd].base & need) != need) {
		*err = __WASI_ERRNO_NOTCAPABLE;
		return NULL;
	}
	*err = __WASI_ERRNO_SUCCESS;
	return &table[fd];
}

/* The lowest free descriptor past the streams, as POSIX gives one. */
__wasi_errno_t wasi_add(wasi_kind kind, int host, char *path, __wasi_rights_t base,
	__wasi_rights_t inheriting, __wasi_fdflags_t flags, uint8_t filetype, uint32_t *out)
{
	for (uint32_t i = 3; i < WASI_MAX_FDS; i++) {
		if (table[i].kind != SLOT_FREE)
			continue;
		table[i] = (wasi_fd){ kind, host, path, NULL, base, inheriting, flags, filetype };
		*out = i;
		return __WASI_ERRNO_SUCCESS;
	}
	return __WASI_ERRNO_NFILE;
}

static void release(wasi_fd *f)
{
	if (f->kind != SLOT_STREAM)
		close(f->host);
	free(f->path);
	free(f->guest);
	*f = (wasi_fd){ 0 };
}

__wasi_errno_t wasi_close(uint32_t fd)
{
	__wasi_errno_t err;
	wasi_fd *f = wasi_get(fd, 0, &err);
	if (!f)
		return err;
	/* A preopened directory stays: WASI programs close it only by mistake. */
	if (f->guest)
		return __WASI_ERRNO_NOTSUP;
	release(f);
	return __WASI_ERRNO_SUCCESS;
}

/* `to` takes `from` place, closing what `to` held; both must be held. */
__wasi_errno_t wasi_renumber(uint32_t from, uint32_t to)
{
	__wasi_errno_t err;
	wasi_fd *src = wasi_get(from, 0, &err), *dst;
	if (!src)
		return err;
	if (!(dst = wasi_get(to, 0, &err)))
		return err;
	if (from == to)
		return __WASI_ERRNO_SUCCESS;
	if (dst->guest || src->guest)
		return __WASI_ERRNO_NOTSUP;
	release(dst);
	*dst = *src;
	*src = (wasi_fd){ 0 };
	return __WASI_ERRNO_SUCCESS;
}

void wasi_streams(void)
{
	static const __wasi_rights_t in = __WASI_RIGHTS_FD_READ | __WASI_RIGHTS_POLL_FD_READWRITE |
		__WASI_RIGHTS_FD_FILESTAT_GET;
	static const __wasi_rights_t out = __WASI_RIGHTS_FD_WRITE | __WASI_RIGHTS_POLL_FD_READWRITE |
		__WASI_RIGHTS_FD_FILESTAT_GET;
	for (int i = 0; i < 3; i++)
		table[i] = (wasi_fd){ SLOT_STREAM, i, NULL, NULL, i ? out : in, 0, 0,
			__WASI_FILETYPE_CHARACTER_DEVICE };
}

/* `host`, a directory, as the guest `guest`: every right below it. */
int wasi_preopen(const char *host, const char *guest)
{
	char real[PATH_MAX];
	uint32_t fd;
	struct stat st;
	if (!realpath(host, real) || stat(real, &st) || !S_ISDIR(st.st_mode))
		return -1;
	int h = open(real, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
	char *path = strdup(real), *name = strdup(guest);
	if (h < 0 || !path || !name ||
		wasi_add(SLOT_DIR, h, path, WASI_RIGHTS_ALL, WASI_RIGHTS_ALL, 0,
			__WASI_FILETYPE_DIRECTORY, &fd)) {
		if (h >= 0)
			close(h);
		free(path);
		free(name);
		return -1;
	}
	table[fd].guest = name;
	return 0;
}
