/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * link and linkat by name (hard_link.c) over the fake vfs: each answer is
 * the errno Linux gives on a file system with no hard links, in the order it
 * checks, and no call leaves a second name or changes the source.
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

struct hard_case { const char *old, *new; int flags; long want; };

static void make(const char *path)
{
	long fd = fs(SYS_openat, AT_FDCWD, (long)path, O_WRONLY | O_CREAT, 0644);
	if (fd >= 0) fs(SYS_close, fd, 0, 0, 0);
}

int hard_tree(void)
{
	static const char *dirs[] = { "/toolchains", "/toolchainsx", "/pkg", "/capsules", "/etc", "/etc/nonos-recon" };
	if (link_tree("/tmp/w/ln")) return 1;
	make("/tmp/w/g");
	fs(SYS_symlink, (long)"none", (long)"/tmp/w/dl", 0, 0);
	fs(SYS_symlink, (long)"/toolchains/t", (long)"/tmp/w/lt", 0, 0);
	fs(SYS_symlink, (long)"/pkg/a", (long)"/tmp/w/lp", 0, 0);
	fs(SYS_symlink, (long)"/toolchains", (long)"/tmp/w/ltd", 0, 0);
	fs(SYS_symlink, (long)"/pkg", (long)"/tmp/w/lpd", 0, 0);
	for (size_t i = 0; i < sizeof dirs / sizeof *dirs; i++) fake_dir(dirs[i]);
	make("/toolchains/t");
	make("/toolchainsx/f");
	make("/pkg/a");
	fake_dir("/pkg/lib");   /* its number holds bit 62 as well as bit 63 */
	return 0;
}

int hard_untouched(void)
{
	struct stat st;
	long r = fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/w/h", (long)&st, AT_SYMLINK_NOFOLLOW);
	CHECK(r == -ENOENT, "a name was left at /tmp/w/h: %ld", r);
	r = fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/w/real/f", (long)&st, 0);
	CHECK(r == 0 && S_ISREG(st.st_mode) && st.st_nlink == 1, "the source changed: %ld", r);
	return 0;
}

int hard_run(const struct hard_case *c, size_t n)
{
	int handled = 0;
	CHECK(hard_tree() == 0, "the tree");
	for (size_t i = 0; i < n; i++) {
		long r = __nonos_file_syscall(SYS_linkat, AT_FDCWD, (long)c[i].old, AT_FDCWD, (long)c[i].new,
			c[i].flags, 0, &handled);
		CHECK(r == c[i].want, "linkat(%s, %s, %#x) gave %ld, not %ld", c[i].old ? c[i].old : "NULL",
			c[i].new ? c[i].new : "NULL", c[i].flags, r, c[i].want);
	}
	return hard_untouched();
}

/* The source first, then the new name, each by the rules of a lookup. */
int hard_names(void)
{
	static const struct hard_case c[] = {
		{ "/tmp/w/real/f", "/tmp/w/h", 0, -EPERM }, { "/tmp/w/real", "/tmp/w/h", 0, -EPERM },
		{ "/tmp/w/none", "/tmp/w/h", 0, -ENOENT }, { "/tmp/w/real/f/x", "/tmp/w/h", 0, -ENOTDIR },
		{ "/tmp/w/real/f/", "/tmp/w/h", 0, -ENOTDIR }, { "/tmp/w/real/f/.", "/tmp/w/h", 0, -ENOTDIR },
		{ "/tmp/w/ln/", "/tmp/w/h", 0, -EPERM }, { "", "/tmp/w/h", 0, -ENOENT },
		{ 0, "/tmp/w/h", 0, -EFAULT }, { "/tmp/w/real/f", 0, 0, -EFAULT },
		{ "/tmp/w/real/f", "/tmp/w/g", 0, -EEXIST }, { "/tmp/w/real/f", "/tmp/w/real", 0, -EEXIST },
		{ "/tmp/w/real/f", "/tmp/w/ln", 0, -EEXIST }, { "/tmp/w/real/f", "/tmp/w/dl", 0, -EEXIST },
		{ "/tmp/w/real/f", "/tmp/w/g/", 0, -EEXIST }, { "/tmp/w/real/f", "/tmp/w/real/.", 0, -EEXIST },
		{ "/tmp/w/real/f", "/tmp/w/none/h", 0, -ENOENT }, { "/tmp/w/real/f", "/tmp/w/g/h", 0, -ENOTDIR },
		{ "/tmp/w/real/f", "/tmp/w/x/", 0, -ENOENT }, { "/tmp/w/real/f", "/tmp/w/x/.", 0, -ENOENT },
		{ "/tmp/w/real/f", "/tmp/w/g/.", 0, -ENOTDIR }, { "/tmp/w/real/f", "", 0, -ENOENT },
		{ "/tmp/w/real/f", "/tmp/w/ln/.", 0, -EEXIST }, { "/tmp/w/real/f", "/tmp/w/real/..", 0, -EEXIST },
		{ "/tmp/w/real/f", "/tmp/w/h", 0x1, -EINVAL }, { "/tmp/w/real/f", "/tmp/w/h", 0x10000, -EINVAL },
		{ "/tmp/w/real/f", "/tmp/w/h", AT_SYMLINK_FOLLOW, -EPERM },
		{ "/tmp/w/dl", "/tmp/w/h", 0, -EPERM }, { "/tmp/w/dl", "/tmp/w/h", AT_SYMLINK_FOLLOW, -ENOENT },
		{ "/tmp/w/none", "/tmp/w/g", 0, -ENOENT }, { "/tmp/w/none", "/tmp/w/h", 0x1, -EINVAL },
		{ "/tmp/w/real/f", "/tmp/w/g/./", 0, -ENOTDIR }, { "/tmp/w/real/f", "/tmp/w/dl/./", 0, -ENOENT },
		{ "/tmp/w/real/f", "/n", 0, -EPERM },
	};
	if (hard_run(c, sizeof c / sizeof *c)) return 1;
	CHECK(fs(SYS_link, (long)"/tmp/w/none", (long)"/tmp/w/h", 0, 0) == -ENOENT, "link of nothing");
	CHECK(fs(SYS_link, (long)"/tmp/w/real/f", (long)"/tmp/w/g", 0, 0) == -EEXIST, "link over a name");
	CHECK(fs(SYS_link, (long)"/tmp/w/real/f", (long)"/tmp/w/h", 0, 0) == -EPERM, "link of a file");
	return hard_untouched();
}

/* EROFS for /toolchains, then EXDEV between mounts, then EACCES in a tree
 * the vfs refuses every create in; each after the new name is checked. */
int hard_mounts(void)
{
	static const struct hard_case c[] = {
		{ "/tmp/w/real/f", "/toolchains/n", 0, -EROFS }, { "/toolchains/t", "/toolchains/n", 0, -EROFS },
		{ "/dev/null", "/toolchains/n", 0, -EROFS }, { "/tmp/w/real/f", "/toolchains/t", 0, -EEXIST },
		{ "/toolchains/t", "/tmp/w/h", 0, -EXDEV }, { "/tmp/w/real/f", "/pkg/n", 0, -EXDEV },
		{ "/pkg/a", "/tmp/w/h", 0, -EXDEV }, { "/dev/null", "/tmp/w/h", 0, -EXDEV },
		{ "/pkg/a", "/capsules/x", 0, -EXDEV }, { "/toolchainsx/f", "/tmp/w/h", 0, -EPERM },
		{ "/pkg/a", "/pkg/b", 0, -EACCES }, { "/tmp/w/real/f", "/capsules/x", 0, -EACCES },
		{ "/tmp/w/real/f", "/etc/nonos-recon/x", 0, -EACCES }, { "/tmp/w/real/f", "/capsulesx", 0, -EPERM },
		/* A link is placed where it leads once followed, and as itself when not. */
		{ "/tmp/w/lt", "/tmp/w/h", AT_SYMLINK_FOLLOW, -EXDEV }, { "/tmp/w/lt", "/tmp/w/h", 0, -EPERM },
		{ "/tmp/w/lp", "/tmp/w/h", AT_SYMLINK_FOLLOW, -EXDEV }, { "/tmp/w/lp", "/tmp/w/h", 0, -EPERM },
		{ "/tmp/w/real/f", "/tmp/w/ltd/n", 0, -EROFS }, { "/tmp/w/real/f", "/tmp/w/lpd/n", 0, -EXDEV },
		{ "/pkg/lib", "/tmp/w/h", 0, -EXDEV }, { "/pkg/a", "/pkg/lib/n", 0, -EACCES },
	};
	return hard_run(c, sizeof c / sizeof *c);
}
