/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * unlink and rmdir at a link (overlay/src/nonos/fd.c do_unlinkat), as on
 * Linux: unlink takes the link, never what it names, so a link to a folder
 * is no EISDIR, and rmdir of a link is ENOTDIR and leaves it. A file open
 * by the link stays open after it, its fstat still answered, the link
 * out of its folder until the last close takes it away.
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

static int links_left(void)
{
	int n = 0, mine;
	const char *p;
	for (int i = 0; (p = fake_link_nth(i, &mine)); i++) n += p[0] != 0;
	return n;
}

int link_unlink_dir(void)
{
	char t[16];
	struct kstat k;
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink failed");
	long rc = fs(SYS_rmdir, (long)"/tmp/w/ln", 0, 0, 0);
	CHECK(rc == -ENOTDIR, "rmdir of a link to a folder gave %ld, not ENOTDIR", rc);
	rc = fs(SYS_unlinkat, AT_FDCWD, (long)"/tmp/w/ln", AT_REMOVEDIR, 0);
	CHECK(rc == -ENOTDIR, "unlinkat AT_REMOVEDIR of the link gave %ld, not ENOTDIR", rc);
	CHECK(fs(SYS_readlink, (long)"/tmp/w/ln", (long)t, sizeof t, 0) == 4, "the link went with rmdir");
	rc = fs(SYS_unlink, (long)"/tmp/w/ln", 0, 0, 0);
	CHECK(rc == 0, "unlink of a link to a folder gave %ld", rc);
	CHECK(fake_link_unlinks == 1 && links_left() == 0, "%ld links unlinked, %d left", fake_link_unlinks, links_left());
	rc = fs(SYS_stat, (long)"/tmp/w/real/f", (long)&k, 0, 0);
	CHECK(rc == 0, "the folder the link named lost its file: %ld", rc);
	return 0;
}

int link_unlink_open(void)
{
	char seen[256];
	struct kstat k;
	CHECK(link_tree(0) == 0, "no tree");
	CHECK(fs(SYS_symlink, (long)"real/f", (long)"/tmp/w/lf", 0, 0) == 0, "symlink failed");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/lf", O_RDONLY, 0);
	CHECK(fd >= 0, "open by the link gave %ld", fd);
	long rc = fs(SYS_unlink, (long)"/tmp/w/lf", 0, 0, 0);
	CHECK(rc == 0, "unlink of the link gave %ld", rc);
	rc = fs(SYS_fstat, fd, (long)&k, 0, 0);
	CHECK(rc == 0 && S_ISREG(k.st_mode), "fstat after the unlink gave %ld, mode %o", rc, (unsigned)k.st_mode);
	CHECK(list_kinds("/tmp/w", seen, sizeof seen, 0, 0) == 0 && !strcmp(seen, "real=d "), "readdir saw \"%s\"", seen);
	fs(SYS_close, fd, 0, 0, 0);
	CHECK(links_left() == 0, "%d links left after the last close", links_left());
	return 0;
}
