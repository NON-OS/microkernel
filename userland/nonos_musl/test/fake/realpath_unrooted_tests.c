/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * realpath of the overlay for a process with no root, on the tree of
 * realpath_tests.c: the walk of musl, where an EACCES of readlink is an error.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "call_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define ROOT "/tmp/rustc/33a93dd8b18fa628.0"
#define RG ROOT "/tool/out/rg"
#define SHOW(r) ((r) ? (r) : "NULL")

void realpath_tree(void);
char *t_realpath(const char *restrict filename, char *restrict resolved);

int realpath_unrooted(void)
{
	char buf[PATH_MAX], name[5000];
	realpath_tree();
	char *r = t_realpath(RG, buf);
	CHECK(r == buf && !strcmp(buf, RG), "unrooted realpath(%s) gave %s, errno %d", RG, SHOW(r), errno);
	CHECK(fs(SYS_chdir, (long)ROOT "/tool", 0, 0, 0) == 0, "chdir into the tree");
	r = t_realpath("out//rg/./memchr.d", 0);
	CHECK(r && !strcmp(r, RG "/memchr.d"), "a relative path gave %s, errno %d", SHOW(r), errno);
	free(r);
	r = t_realpath(ROOT "/tool/ln/rg", buf);
	CHECK(r && !strcmp(r, RG), "unrooted, through the link: %s, errno %d", SHOW(r), errno);
	errno = 0;
	r = t_realpath(ROOT "/tool/locked/x", buf);
	CHECK(!r && errno == EACCES, "unrooted, an EACCES gave %s, errno %d", SHOW(r), errno);
	CHECK((r = t_realpath("/", buf)) && !strcmp(r, "/"), "realpath(/) gave %s, errno %d", SHOW(r), errno);
	errno = 0;
	CHECK(!t_realpath(0, buf) && errno == EINVAL, "a NULL path gave errno %d", errno);
	errno = 0;
	CHECK(!t_realpath("", buf) && errno == ENOENT, "an empty path gave errno %d", errno);
	memset(name, 'a', sizeof name - 1);
	name[0] = '/', name[sizeof name - 1] = 0;
	errno = 0;
	CHECK(!t_realpath(name, buf) && errno == ENAMETOOLONG, "a long path gave errno %d", errno);
	return 0;
}
