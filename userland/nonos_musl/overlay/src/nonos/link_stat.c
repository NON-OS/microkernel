/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * lstat and fstatat with AT_SYMLINK_NOFOLLOW at a symbolic link: a STAT
 * with NOFOLLOW, whose reply for a link carries the link flag, the length
 * of its target, its modification, access and birth times and its inode
 * number (capsule_vfs server/handlers/stat.rs link_body). Only the process
 * that made a link is shown it; to any other a STAT of it is EACCES,
 * followed or not (server/link_walk.rs). So a process that never asked
 * for a link can meet none, and its lstat is its stat, with no request more.
 */
#define _GNU_SOURCE
#include <string.h>
#include <sys/stat.h>
#include "kstat.h"
#include "nonos.h"
#include "fd.h"
#include "vfs_call.h"
#include "links.h"

#define OP_STAT 5
#define VFS_LINK 4

/* The owner every file of the store shows (fd.c fill_kstat). */
#define NONOS_UID 1000
#define NONOS_GID 1000

hidden int __nonos_lstat_link(const char *path, struct kstat *k)
{
	unsigned char body[1 + NONOS_PATH_MAX], r[48];
	uint64_t size, mtime, atime, ino;
	uint32_t flags;
	if (!__nonos_links_made()) return 1;
	size_t pl = strlen(path);
	body[0] = pl;
	memcpy(body + 1, path, pl);
	uint32_t pid = (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	long n = vfs_call(pid, OP_STAT | VFS_REQ_NOFOLLOW, body, 1 + pl, r, sizeof r);
	/* Anything but a whole link reply is a path the stat of the caller
	 * answers as it answers every other, its errno included. */
	if (n < 44) return 1;
	memcpy(&flags, r + 8, 4);
	if (!(flags & VFS_LINK)) return 1;
	memcpy(&size, r, 8);
	memcpy(&mtime, r + 12, 8);
	memcpy(&atime, r + 20, 8);
	memcpy(&ino, r + 36, 8);
	memset(k, 0, sizeof *k);
	k->st_dev = 1;
	k->st_ino = ino;
	k->st_nlink = 1;
	k->st_mode = S_IFLNK | 0777;
	k->st_uid = NONOS_UID;
	k->st_gid = NONOS_GID;
	k->st_size = size;
	k->st_blksize = 4096;
	/* The store keeps no change time: st_ctime is the modification, as
	 * for a file (fd.c fill_kstat). */
	k->st_mtime_sec = k->st_ctime_sec = mtime / 1000;
	k->st_mtime_nsec = k->st_ctime_nsec = (mtime % 1000) * 1000000;
	k->st_atime_sec = atime / 1000;
	k->st_atime_nsec = (atime % 1000) * 1000000;
	return 0;
}

hidden int __nonos_is_link(const char *path)
{
	struct kstat k;
	return !__nonos_lstat_link(path, &k);
}
