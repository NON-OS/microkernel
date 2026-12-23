/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The run of cc-test removed whole (runner.c), as rustc-test removes its
 * run (userland/nonos_rustc/drive/tree.rs). ENOENT of an entry below the
 * run is that entry gone, not a failure: once a child ends, the store may
 * drop a link it made at any time, between the listing and the lstat or
 * the unlink (ADR 0006, links bounds, run end). The run itself is never
 * taken as gone. */
#define _XOPEN_SOURCE 700
#include <dirent.h>
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "cc.h"

/* Depth first, with no recursion, one directory open at a time and no link
 * followed, so no depth stops it as the descriptor limit of musl nftw
 * would. A name taken as gone and listed again by its folder is still
 * there: its ENOENT was no drop, and walking on would never end. */
int cc_test_rm_tree(char *path, size_t cap)
{
	size_t root = strlen(path);
	char left[NAME_MAX + 1] = "";
	for (;;) {
		struct stat st;
		struct dirent *e = 0;
		DIR *d = 0;
		size_t n = strlen(path);
		int failed = lstat(path, &st);
		if (!failed && S_ISDIR(st.st_mode) && !(failed = !(d = opendir(path)))) {
			do errno = 0, e = readdir(d);
			while (e && (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")));
		}
		if (e) {
			int again = !strcmp(e->d_name, left);
			int len = snprintf(path + n, cap - n, "/%s", e->d_name);
			closedir(d);
			left[0] = 0;
			if (again) return path[n] = 0, errno = ENOENT, -1;
			if (len >= (int)(cap - n)) return path[n] = 0, errno = ENAMETOOLONG, -1;
			continue;
		}
		if (d) {
			int err = errno;
			closedir(d);
			errno = err;
			failed = err != 0;
		}
		if (!failed) failed = d ? rmdir(path) : unlink(path);
		if (failed && (errno != ENOENT || n == root)) return -1;
		if (n == root) return 0;
		char *slash = strrchr(path, '/');
		snprintf(left, sizeof left, "%s", failed ? slash + 1 : "");
		*slash = 0;
	}
}
