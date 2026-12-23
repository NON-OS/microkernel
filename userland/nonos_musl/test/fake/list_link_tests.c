/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * readdir of a directory that holds links (overlay/src/nonos/list_kids.c):
 * a link this process made is DT_LNK, one another made a file. A name with
 * a NUL short of its end is no name; a directory wins over a link of its
 * name; a server that knows no mark fails the open. The pages of a long
 * listing are in list_link_page_tests.c.
 */
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_links.h"
#include "link_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* "name=k " for each child of dir, k one of l d f; the d_off of `off_of`
 * in *off. A failed open is its errno. */
long list_kinds(const char *dir, char *out, unsigned long cap, const char *off_of, long *off)
{
	static char buf[65536];
	long r, fd = fs(SYS_openat, AT_FDCWD, (long)dir, O_RDONLY | O_DIRECTORY, 0);
	size_t at = 0;
	if (fd < 0) return fd;
	out[0] = 0;
	while ((r = fs(SYS_getdents64, fd, (long)buf, sizeof buf, 0)) > 0)
		for (long p = 0; p < r; p += ((struct dirent *)(buf + p))->d_reclen) {
			struct dirent *d = (void *)(buf + p);
			if (!strcmp(d->d_name, ".") || !strcmp(d->d_name, "..")) continue;
			if (off_of && !strcmp(d->d_name, off_of)) *off = d->d_off;
			char k = d->d_type == DT_LNK ? 'l' : d->d_type == DT_DIR ? 'd' : 'f';
			if (at + strlen(d->d_name) + 4 < cap) at += sprintf(out + at, "%s=%c ", d->d_name, k);
		}
	fs(SYS_close, fd, 0, 0, 0);
	return r;
}

int list_link_type(void)
{
	char seen[256];
	CHECK(link_tree("/tmp/w/l") == 0, "symlink failed");
	fake_link_of("/tmp/w/theirs", "real", __nonos_pid + 1);
	long rc = list_kinds("/tmp/w", seen, sizeof seen, 0, 0);
	CHECK(rc == 0, "readdir gave %ld", rc);
	CHECK(!strcmp(seen, "real=d l=l theirs=f "), "readdir saw \"%s\"", seen);
	return 0;
}

void list_serve(int i, const char *bytes, unsigned long len)
{
	fake_list_page[i] = (const unsigned char *)bytes;
	fake_list_page_len[i] = len;
}

int list_link_nul(void)
{
	static const char page[] = "\6/n/a\0b" "\5/n/c\0" "\4/n/d";
	char seen[256];
	long off = 0;
	fake_dir("/n");
	list_serve(0, page, sizeof page - 1);
	CHECK(list_kinds("/n", seen, sizeof seen, "d", &off) == 0, "readdir failed");
	CHECK(!strcmp(seen, "c=l d=f "), "readdir saw \"%s\"", seen);
	/* "c" then the NUL, then "d": a kept "a\0b" before them moves it on. */
	CHECK(off == 3 + 2 + 2, "d sits at %ld, so a name holding a NUL was kept", off);
	return 0;
}

int list_link_merge(void)
{
	static const char page[] = "\5/m/x\0" "\6/m/x/y" "\5/m/z/" "\5/m/z\0";
	char seen[256];
	fake_dir("/m");
	list_serve(0, page, sizeof page - 1);
	CHECK(list_kinds("/m", seen, sizeof seen, 0, 0) == 0, "readdir failed");
	CHECK(!strcmp(seen, "x=d z=d "), "readdir saw \"%s\"", seen);
	return 0;
}

int list_link_old(void)
{
	char seen[256];
	CHECK(link_tree("/tmp/w/l") == 0, "symlink failed");
	fake_list_old = 1, fake_list_frames = 0;
	long rc = list_kinds("/tmp/w", seen, sizeof seen, 0, 0);
	CHECK(rc == -EINVAL, "readdir from a server without the mark gave %ld, not EINVAL", rc);
	CHECK(fake_list_frames == 1, "it sent %ld LIST calls, not 1", fake_list_frames);
	return 0;
}
