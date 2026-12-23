/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * lstat, fstatat and statx with AT_SYMLINK_NOFOLLOW at a link this process
 * made, which the STAT of the fake vfs shows with NOFOLLOW as capsule_vfs
 * does (fake_links.c).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_links.h"
#include "link_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* A process that has made no link can be shown none: lstat is its stat. */
int link_lstat_none(void)
{
	struct stat st;
	CHECK(link_tree(0) == 0, "the tree");
	long r = fs(SYS_lstat, (long)"/tmp/w/real/f", (long)&st, 0, 0);
	CHECK(r == 0 && S_ISREG(st.st_mode), "lstat of a file gave %ld, mode %o", r, st.st_mode);
	r = fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/w/real", (long)&st, AT_SYMLINK_NOFOLLOW);
	CHECK(r == 0 && S_ISDIR(st.st_mode), "lstat of a folder gave %ld, mode %o", r, st.st_mode);
	CHECK(fake_nofollow_stats == 0, "%ld NOFOLLOW stats before any link", fake_nofollow_stats);
	return 0;
}

int link_lstat(void)
{
	struct stat st;
	struct statx x;
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	long r = fs(SYS_lstat, (long)"/tmp/w/ln", (long)&st, 0, 0);
	CHECK(r == 0 && st.st_mode == (S_IFLNK | 0777), "lstat gave %ld, mode %o", r, st.st_mode);
	CHECK(st.st_size == 4 && st.st_ino == 42 && st.st_nlink == 1, "lstat size %ld, inode %lu",
	      (long)st.st_size, (unsigned long)st.st_ino);
	CHECK(st.st_mtim.tv_sec == 7 && st.st_mtim.tv_nsec == 250000000, "lstat time %ld.%09ld",
	      (long)st.st_mtim.tv_sec, st.st_mtim.tv_nsec);
	r = fs(SYS_stat, (long)"/tmp/w/ln", (long)&st, 0, 0);
	CHECK(r == 0 && S_ISDIR(st.st_mode), "stat through the link gave %ld, mode %o", r, st.st_mode);
	long d = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w", O_RDONLY | O_DIRECTORY, 0);
	r = fs(SYS_newfstatat, d, (long)"ln", (long)&st, AT_SYMLINK_NOFOLLOW);
	CHECK(r == 0 && S_ISLNK(st.st_mode), "fstatat NOFOLLOW gave %ld, mode %o", r, st.st_mode);
	r = fs(SYS_newfstatat, d, (long)"ln", (long)&st, 0);
	CHECK(r == 0 && S_ISDIR(st.st_mode), "fstatat gave %ld, mode %o", r, st.st_mode);
	int handled = 0;
	r = __nonos_file_syscall(SYS_statx, AT_FDCWD, (long)"/tmp/w/ln", AT_SYMLINK_NOFOLLOW, STATX_BASIC_STATS,
	                         (long)&x, 0, &handled);
	CHECK(r == 0 && S_ISLNK(x.stx_mode) && x.stx_size == 4, "statx NOFOLLOW gave %ld, mode %o", r, x.stx_mode);
	r = fs(SYS_lstat, (long)"/tmp/w/real/f", (long)&st, 0, 0);
	CHECK(r == 0 && S_ISREG(st.st_mode), "lstat of a file gave %ld, mode %o", r, st.st_mode);
	CHECK((r = fs(SYS_lstat, (long)"/tmp/w/none", (long)&st, 0, 0)) == -ENOENT, "lstat of nothing: %ld", r);
	return 0;
}

/* A SYMLINK whose answer is lost may have made the link: lstat shows it. */
int link_lost_reply(void)
{
	struct stat st;
	CHECK(link_tree(0) == 0, "the tree");
	fake_lie((struct fake_lie){ .op = 31, .status = -5, .set_status = 1 });
	long r = fs(SYS_symlink, (long)"real", (long)"/tmp/w/ln", 0, 0);
	CHECK(r == -EIO, "the lost SYMLINK gave %ld", r);
	r = fs(SYS_lstat, (long)"/tmp/w/ln", (long)&st, 0, 0);
	CHECK(r == 0 && S_ISLNK(st.st_mode), "lstat after it gave %ld, mode %o", r, st.st_mode);
	return 0;
}
