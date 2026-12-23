/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * realpath of the overlay for a rooted process whose every readlink the
 * gate of fake.c refuses EACCES, as the root gate does: an ordinary path
 * below the root resolves, while a link there, its own or one of another
 * process, is EACCES, never taken as a folder (fake_links.c).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_links.h"
#include "fake_stat_root.h"
#include "call_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define SHOW(r) ((r) ? (r) : "NULL")

char *t_realpath(const char *restrict filename, char *restrict resolved);

/* The tree of link_tests.c, /tmp/w/ln a link of the process to real, made
 * before it is rooted at /tmp/w, and /tmp/w/theirs one of another process,
 * which the store shows to its maker alone. */
int realpath_link_shut(void)
{
	char buf[PATH_MAX];
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	fake_link_of("/tmp/w/theirs", "real", __nonos_pid + 1);
	fake_stat_root = "/tmp/w";
	char *r = t_realpath("/tmp/w/real/./f", buf);
	CHECK(r && !strcmp(r, "/tmp/w/real/f"), "an ordinary path gave %s, errno %d", SHOW(r), errno);
	CHECK(fake_readlinks > 0, "no readlink was asked");
	errno = 0;
	r = t_realpath("/tmp/w/ln/f", buf);
	CHECK(!r && errno == EACCES, "an own link gave %s, errno %d", SHOW(r), errno);
	CHECK(fake_nofollow_stats > 0, "no stat that does not follow was asked");
	errno = 0;
	r = t_realpath("/tmp/w/theirs/../real/f", buf);
	CHECK(!r && errno == EACCES, "a link of another process gave %s, errno %d", SHOW(r), errno);
	return 0;
}
