/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * link and linkat. The store keeps one name per file (capsule_vfs
 * store/fdtable/types.rs), so no call here makes a second name or a copy.
 * Each is answered as Linux answers on a file system with no hard links:
 * every check Linux makes before it asks the file system, in its order,
 * through the stats any process may send, and EPERM only at the end. A
 * caller that reads the errno (a lock taken by link, which reads EEXIST as
 * held) is then told the truth, and one that falls back on EPERM still does.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/stat.h>
#include "kstat.h"
#include "nonos.h"
#include "fd.h"
#include "links.h"

hidden void __nonos_ofd_path(struct nonos_ofd *o, char out[NONOS_PATH_MAX + 1]);

/* Whether the last part of a name asks for a directory, as Linux reads it:
 * 2 for a last "." or "..", 1 for a trailing slash, 0 for neither. normalise
 * drops both, so the raw name is read, past any slashes after a dot. A bare
 * "." or ".." names a folder that stands, which every check below already
 * answers as one. */
static int dir_form(const char *s)
{
	size_t n = strlen(s), m = n;
	while (m > 1 && s[m - 1] == '/') m--;
	if ((m >= 2 && !strncmp(s + m - 2, "/.", 2)) || (m >= 3 && !strncmp(s + m - 3, "/..", 3))) return 2;
	return m < n;
}

/* The source by its handle (AT_EMPTY_PATH): a file or folder of the vfs is
 * placed by a stat of the path read from that one handle, any other kind is
 * outside the vfs. Linux since 6.10 lets a caller link a file it opened
 * itself without CAP_DAC_READ_SEARCH (fs/namei.c LOOKUP_LINKAT_EMPTY), and
 * every handle here was opened by this process. */
static long source_fd(int dirfd, enum nonos_mount *m)
{
	char path[NONOS_PATH_MAX + 1];
	struct kstat k;
	long rc = 0;
	if (dirfd == AT_FDCWD) {
		rc = __nonos_resolve(AT_FDCWD, ".", path);
	} else {
		struct nonos_ofd *o = __nonos_fd_get(dirfd);
		if (!o) return -EBADF;
		int vfs = o->kind == K_FILE || o->kind == K_DIR;
		if (vfs) __nonos_ofd_path(o, path);
		__nonos_ofd_put(o);
		/* A pipe, a socket, a device or a timer is outside the vfs. */
		if (!vfs) return *m = NONOS_M_OTHER, 0;
	}
	if (!rc) rc = __nonos_fstatat(AT_FDCWD, path, &k, 0);
	if (!rc) *m = __nonos_link_mount(&k, path);
	return rc;
}

/* The source, as Linux looks it up first: 0 with its mount, or -errno. */
static long source(int dirfd, const char *old, int flags, enum nonos_mount *m)
{
	char path[NONOS_PATH_MAX + 1];
	struct kstat k;
	long rc;
	if (!old) return -EFAULT;
	if (!*old) return flags & AT_EMPTY_PATH ? source_fd(dirfd, m) : -ENOENT;
	/* A last part that asks for a directory follows a link and must be one. */
	int follow = (flags & AT_SYMLINK_FOLLOW) || dir_form(old);
	rc = __nonos_fstatat(dirfd, old, &k, follow ? 0 : AT_SYMLINK_NOFOLLOW);
	if (rc) return rc;
	if (dir_form(old) && !S_ISDIR(k.st_mode)) return -ENOTDIR;
	if ((rc = __nonos_resolve(dirfd, old, path))) return rc;
	*m = __nonos_link_mount(&k, path);
	return 0;
}

/* The folder a free name would stand in: 0 with its mount, or -errno. One
 * that is a file was already ENOTDIR by the stat of the name (fd.c missing). */
static long parent_of(const char *path, enum nonos_mount *m)
{
	char up[NONOS_PATH_MAX + 1];
	struct kstat k;
	size_t n = (size_t)(strrchr(path, '/') - path);
	memcpy(up, path, n ? n : 1);
	up[n ? n : 1] = 0;
	long rc = __nonos_fstatat(AT_FDCWD, up, &k, 0);
	if (!rc) *m = __nonos_link_mount(&k, up);
	return rc;
}

/* The new name, as Linux creates it: 0 with the mount it would stand on,
 * or -errno. */
static long new_name(int dirfd, const char *new, char path[NONOS_PATH_MAX + 1], enum nonos_mount *m)
{
	struct kstat k;
	long rc;
	/* NULL is EFAULT from resolve itself. */
	if ((rc = __nonos_resolve(dirfd, new, path))) return rc;
	int form = dir_form(new);
	rc = __nonos_fstatat(AT_FDCWD, path, &k, form == 2 ? 0 : AT_SYMLINK_NOFOLLOW);
	/* A dot names a directory that must stand, and is never a free name. */
	if (form == 2) return rc ? rc : S_ISDIR(k.st_mode) ? -EEXIST : -ENOTDIR;
	if (!rc) return -EEXIST;
	if (rc != -ENOENT) return rc;
	if ((rc = parent_of(path, m))) return rc;
	/* A free name that ends in a slash is made only by mkdir. */
	return form ? -ENOENT : 0;
}

hidden long __nonos_linkat(int olddirfd, const char *old, int newdirfd, const char *new, int flags)
{
	char to[NONOS_PATH_MAX + 1];
	enum nonos_mount from, at;
	long rc;
	if (flags & ~(AT_SYMLINK_FOLLOW | AT_EMPTY_PATH)) return -EINVAL;
	if ((rc = source(olddirfd, old, flags, &from))) return rc;
	if ((rc = new_name(newdirfd, new, to, &at))) return rc;
	return __nonos_link_place(from, at, to);
}
