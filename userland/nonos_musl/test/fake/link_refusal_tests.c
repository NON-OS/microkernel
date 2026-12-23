/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What symlink and readlink are refused, each with the errno the store or
 * its gates give (fake_links.c), the two the library answers before it asks
 * (an empty or an overlong target), a hard link, a rooted process and a link
 * another process made.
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

int link_refusals(void)
{
	static const struct { const char *path; long want; } cases[] = {
		{ "/opt/a", -EPERM }, { "/tmp", -EPERM }, { "/tmp/cc/x", -ENOENT },
		{ "/tmp/rustc", -ENOENT }, { "/toolchains/x", -EROFS }, { "/tmp/none/x", -ENOENT },
		{ "/tmp/w/real/f/x", -ENOTDIR }, { "", -ENOENT },
	};
	char longer[300];
	CHECK(link_tree(0) == 0, "the tree");
	for (size_t i = 0; i < sizeof cases / sizeof *cases; i++) {
		long r = fs(SYS_symlink, (long)"real", (long)cases[i].path, 0, 0);
		CHECK(r == cases[i].want, "symlink at \"%s\" gave %ld, not %ld", cases[i].path, r, cases[i].want);
	}
	long asked = fake_symlinks, r = fs(SYS_symlink, (long)"", (long)"/tmp/w/e", 0, 0);
	CHECK(r == -ENOENT && fake_symlinks == asked, "an empty target gave %ld", r);
	memset(longer, 'a', sizeof longer - 1);
	longer[sizeof longer - 1] = 0;
	r = fs(SYS_symlinkat, (long)longer, AT_FDCWD, (long)"/tmp/w/long", 0);
	CHECK(r == -ENAMETOOLONG && fake_symlinks == asked, "a 299-byte target gave %ld", r);
	longer[255] = 0;
	r = fs(SYS_symlinkat, (long)longer, AT_FDCWD, (long)"/tmp/w/long", 0);
	CHECK(r == 0, "a 255-byte target gave %ld", r);
	return 0;
}

int link_hard(void)
{
	struct stat st;
	CHECK(link_tree(0) == 0, "the tree");
	long r = fs(SYS_link, (long)"/tmp/w/real/f", (long)"/tmp/w/h", 0, 0);
	CHECK(r == -EPERM, "link gave %ld", r);
	r = fs(SYS_linkat, AT_FDCWD, (long)"/tmp/w/real/f", AT_FDCWD, (long)"/tmp/w/h");
	CHECK(r == -EPERM, "linkat gave %ld", r);
	CHECK(!fake_symlinks, "a hard link was asked as a symbolic one");
	r = fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/w/h", (long)&st, AT_SYMLINK_NOFOLLOW);
	CHECK(r == -ENOENT, "a hard link left /tmp/w/h: %ld", r);
	return 0;
}

/* The gate refuses SYMLINK and READLINK to a rooted process whatever the
 * path; readlink still tells what is there from what is not, as before,
 * and a link of its own made before it was rooted is still no folder. */
int link_rooted(void)
{
	char buf[16];
	CHECK(link_tree("/tmp/w/ln") == 0, "the tree");
	fake_stat_root = "/tmp/w";
	long r = fs(SYS_symlink, (long)"real", (long)"/tmp/w/l", 0, 0);
	CHECK(r == -EACCES, "a rooted symlink gave %ld", r);
	r = fs(SYS_readlink, (long)"/tmp/w/real", (long)buf, sizeof buf, 0);
	CHECK(r == -EINVAL && fake_readlinks == 1, "a rooted readlink of a folder gave %ld", r);
	r = fs(SYS_readlink, (long)"/tmp/w/none", (long)buf, sizeof buf, 0);
	CHECK(r == -ENOENT, "a rooted readlink of nothing gave %ld", r);
	r = fs(SYS_readlink, (long)"/tmp/w/ln", (long)buf, sizeof buf, 0);
	CHECK(r == -EACCES, "a rooted readlink of its own link gave %ld", r);
	return 0;
}

/* Only its maker reads a link or is shown it. */
int link_foreign(void)
{
	char buf[16];
	struct stat st;
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	fake_link_of("/tmp/w/theirs", "real", 999);
	long r = fs(SYS_readlink, (long)"/tmp/w/theirs", (long)buf, sizeof buf, 0);
	CHECK(r == -EACCES, "readlink of the link of another gave %ld", r);
	r = fs(SYS_lstat, (long)"/tmp/w/theirs", (long)&st, 0, 0);
	CHECK(r == -EACCES, "lstat of the link of another gave %ld", r);
	r = fs(SYS_stat, (long)"/tmp/w/theirs", (long)&st, 0, 0);
	CHECK(r == -EACCES, "stat through the link of another gave %ld", r);
	r = fs(SYS_symlink, (long)"real", (long)"/tmp/w/theirs", 0, 0);
	CHECK(r == -EEXIST, "symlink over the link of another gave %ld", r);
	return 0;
}
