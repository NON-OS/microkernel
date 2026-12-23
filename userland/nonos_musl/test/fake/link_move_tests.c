/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * rename at a link (overlay/src/nonos/fd.c do_rename): it moves or
 * replaces the link itself, so a dangling one moves and one naming a
 * folder is no EISDIR, as on Linux.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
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

