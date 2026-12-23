/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * symlink, symlinkat, readlink and readlinkat over vfs SYMLINK and READLINK
 * (capsule_vfs server/handlers/links.rs, store/fdtable/links.rs). A link
 * stands only strictly below /tmp outside the tool trees (EPERM elsewhere),
 * and only the process that made it follows, reads, moves or lstats it:
 * every other one is refused EACCES. Each refusal of the store and of its
 * gates is passed on as it comes, being the errno of Linux already.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/stat.h>
#include "kstat.h"
#include "nonos.h"
#include "fd.h"
#include "vfs_call.h"
#include "links.h"

#define OP_SYMLINK 31
#define OP_READLINK 32

static int made;

hidden int __nonos_links_made(void)
{
	return __atomic_load_n(&made, __ATOMIC_ACQUIRE);
}

hidden void __nonos_links_note(void)
{
	__atomic_store_n(&made, 1, __ATOMIC_RELEASE);
}

static uint32_t caller(void)
{
	return (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
}

hidden long __nonos_symlinkat(const char *target, int dirfd, const char *upath)
{
	char path[NONOS_PATH_MAX + 1];
	unsigned char body[2 * (1 + NONOS_PATH_MAX)];
	long rc;
	/* Linux reads the target before it looks the new name up. The store
	 * carries a target of one length byte, so a longer one has no room. */
	if (!target) return -EFAULT;
	if (!*target) return -ENOENT;
	size_t tl = strlen(target);
	if (tl > NONOS_PATH_MAX) return -ENAMETOOLONG;
	if ((rc = __nonos_resolve(dirfd, upath, path))) return rc;
	size_t pl = strlen(path);
	body[0] = pl;
	memcpy(body + 1, path, pl);
	body[1 + pl] = tl;
	memcpy(body + 2 + pl, target, tl);
	/* Noted before the answer: a reply lost on the way (EIO) may still
	 * have left a link in the store, which lstat must then show. */
	__nonos_links_note();
	rc = vfs_call(caller(), OP_SYMLINK, body, 2 + pl + tl, 0, 0);
	return rc < 0 ? rc : 0;
}

/* What a path READLINK found no link at is to readlink(2): EINVAL when it
 * names anything but a link (a directory the store holds no entry for, "/",
 * a device of the library), else the errno a lookup of it gives (ENOENT,
 * ENOTDIR, EACCES). The gate refuses READLINK to a rooted process whatever
 * the path, so for it a lookup that does not follow decides, and a link of
 * its own made before it was rooted keeps the refusal; any other caller
 * refused READLINK is refused that lookup too, and keeps its errno. */
static long not_a_link(const char *path, long refused)
{
	struct kstat k;
	long rc = __nonos_fstatat(AT_FDCWD, path, &k, AT_SYMLINK_NOFOLLOW);
	if (rc) return rc;
	return S_ISLNK(k.st_mode) ? refused : -EINVAL;
}

hidden long __nonos_readlinkat(int dirfd, const char *upath, char *buf, size_t size)
{
	char path[NONOS_PATH_MAX + 1], target[NONOS_PATH_MAX];
	unsigned char body[1 + NONOS_PATH_MAX];
	/* Linux takes the size as an int and refuses one not above 0 first. */
	int want = (int)size;
	long rc;
	if (want <= 0) return -EINVAL;
	if ((rc = __nonos_resolve(dirfd, upath, path))) return rc;
	size_t pl = strlen(path);
	body[0] = pl;
	memcpy(body + 1, path, pl);
	rc = vfs_call(caller(), OP_READLINK, body, 1 + pl, target, sizeof target);
	if (rc == -ENOENT || rc == -EACCES) return not_a_link(path, rc);
	if (rc < 0) return rc;
	/* The store keeps no empty target: an empty answer is a service at fault. */
	if (!rc) return -EIO;
	/* As Linux: cut to the buffer, with no NUL after it. */
	if (rc > want) rc = want;
	memcpy(buf, target, rc);
	return rc;
}
