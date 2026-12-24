/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * rename, O_NOFOLLOW and utimensat at a link (overlay/src/nonos/fd.c
 * do_rename, do_open, do_utimens). rename moves or replaces the link
 * itself, so a dangling one moves and one naming a folder is no EISDIR.
 * An O_NOFOLLOW open of a link is ELOOP, as the store answers it, even
 * when the library has not noted the link. utimensat with
 * AT_SYMLINK_NOFOLLOW sets the times of an own link, as on Linux, which
 * lstat then shows, and the file the link names keeps its times.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "kstat.h"
#include "fake.h"
#include "fake_links.h"
#include "link_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

int link_rename_dangling(void)
{
	char t[16];
	CHECK(link_tree(0) == 0, "no tree");
	CHECK(fs(SYS_symlink, (long)"gone", (long)"/tmp/w/d", 0, 0) == 0, "symlink failed");
	long rc = fs(SYS_rename, (long)"/tmp/w/d", (long)"/tmp/w/e", 0, 0);
	CHECK(rc == 0, "rename of a dangling link gave %ld", rc);
	rc = fs(SYS_readlink, (long)"/tmp/w/e", (long)t, sizeof t, 0);
	CHECK(rc == 4 && !memcmp(t, "gone", 4), "the moved link reads %ld", rc);
	return 0;
}

int link_rename_onto(void)
{
	struct kstat k;
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink failed");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/f", O_WRONLY | O_CREAT, 0644);
	CHECK(fd >= 0, "no file: %ld", fd);
	fs(SYS_close, fd, 0, 0, 0);
	long rc = fs(SYS_renameat, AT_FDCWD, (long)"/tmp/w/f", AT_FDCWD, (long)"/tmp/w/ln");
	CHECK(rc == 0, "rename of a file onto a link to a folder gave %ld", rc);
	rc = fs(SYS_lstat, (long)"/tmp/w/ln", (long)&k, 0, 0);
	CHECK(rc == 0 && S_ISREG(k.st_mode), "the name is %ld, mode %o, not the file", rc, (unsigned)k.st_mode);
	CHECK(fs(SYS_stat, (long)"/tmp/w/real/f", (long)&k, 0, 0) == 0, "the folder lost its file");
	return 0;
}

int link_open_nofollow(void)
{
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink failed");
	CHECK(fs(SYS_symlink, (long)"real/f", (long)"/tmp/w/lf", 0, 0) == 0, "symlink failed");
	long rc = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/ln", O_RDONLY | O_NOFOLLOW, 0);
	CHECK(rc == -ELOOP, "O_NOFOLLOW at a link to a folder gave %ld", rc);
	rc = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/lf", O_RDONLY | O_NOFOLLOW, 0);
	CHECK(rc == -ELOOP, "O_NOFOLLOW at a link to a file gave %ld", rc);
	rc = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/lf", O_RDONLY, 0);
	CHECK(rc >= 0, "the link no longer opens without O_NOFOLLOW: %ld", rc);
	return 0;
}

/* A link of this process the library never saw made, as one made before an
 * exec: only the store, asked not to follow, knows it. */
int link_open_unnoted(void)
{
	CHECK(link_tree(0) == 0, "no tree");
	fake_link_of("/tmp/w/lf", "real/f", __nonos_pid);
	long rc = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/lf", O_RDONLY | O_NOFOLLOW, 0);
	CHECK(rc == -ELOOP, "O_NOFOLLOW at an unnoted link gave %ld", rc);
	return 0;
}

int link_utimens(void)
{
	struct kstat k;
	struct timespec ts[2] = { { 1000, 0 }, { 2000, 0 } };
	CHECK(link_tree(0) == 0, "no tree");
	CHECK(fs(SYS_symlink, (long)"real/f", (long)"/tmp/w/lf", 0, 0) == 0, "symlink failed");
	fake_link_of("/tmp/w/theirs", "real/f", __nonos_pid + 1);
	long rc = fs(SYS_utimensat, AT_FDCWD, (long)"/tmp/w/lf", (long)ts, AT_SYMLINK_NOFOLLOW);
	CHECK(rc == 0, "utimensat AT_SYMLINK_NOFOLLOW at an own link gave %ld", rc);
	rc = fs(SYS_lstat, (long)"/tmp/w/lf", (long)&k, 0, 0);
	CHECK(rc == 0 && k.st_atime_sec == 1000 && k.st_mtime_sec == 2000 && k.st_ctime_sec == 2000,
	      "lstat of the link: %ld, times %ld %ld %ld", rc, (long)k.st_atime_sec, (long)k.st_mtime_sec, (long)k.st_ctime_sec);
	CHECK(fs(SYS_stat, (long)"/tmp/w/real/f", (long)&k, 0, 0) == 0 && k.st_mtime_sec != 2000, "the file took the times");
	rc = fs(SYS_utimensat, AT_FDCWD, (long)"/tmp/w/theirs", (long)ts, AT_SYMLINK_NOFOLLOW);
	CHECK(rc == -EACCES, "utimensat at a link of another process gave %ld", rc);
	rc = fs(SYS_utimensat, AT_FDCWD, (long)"/tmp/w/lf", (long)ts, 0);
	CHECK(rc == 0, "utimensat through the link gave %ld", rc);
	CHECK(fs(SYS_stat, (long)"/tmp/w/real/f", (long)&k, 0, 0) == 0 && k.st_mtime_sec == 2000, "the file kept its times");
	return 0;
}
