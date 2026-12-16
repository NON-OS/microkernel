/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * chown, lchown, fchown and fchownat. The store keeps no owners: every file
 * stats as the one user getuid names (fd.c fill_kstat). A call that names
 * that owner and group, or -1 for either, changes nothing and is taken, as
 * Linux takes it from the owner of a file; tar and file copies make it to
 * restore what they read. Any other owner or group is EPERM, as for a caller
 * without CAP_CHOWN. The file is looked up first, so a missing one is ENOENT
 * and a closed descriptor EBADF, in the order Linux checks them.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "kstat.h"
#include "nonos.h"
#include "fd.h"

#define KNOWN_FLAGS (AT_SYMLINK_NOFOLLOW | AT_EMPTY_PATH)

hidden long __nonos_chown(long n, long a, long b, long c, long d, long e)
{
	int dirfd = AT_FDCWD, flags = 0;
	const char *path = (const char *)a;
	uid_t uid = b;
	gid_t gid = c;
	if (n == SYS_fchown) {
		if (a < 0) return -EBADF;
		dirfd = a; path = ""; flags = AT_EMPTY_PATH;
	} else if (n == SYS_fchownat) {
		if (e & ~KNOWN_FLAGS) return -EINVAL;
		dirfd = a; path = (const char *)b; uid = c; gid = d; flags = e;
	}
	struct kstat k;
	long rc = __nonos_fstatat(dirfd, path, &k, flags);
	if (rc) return rc;
	if (uid != (uid_t)-1 && uid != k.st_uid) return -EPERM;
	if (gid != (gid_t)-1 && gid != k.st_gid) return -EPERM;
	return 0;
}
