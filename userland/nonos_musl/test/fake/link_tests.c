/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * symlink, symlinkat, readlink and readlinkat over the links of the fake vfs
 * (fake_links.c), and realpath of the overlay through a link this process
 * made.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_links.h"
#include "link_tests.h"

/* realpath of the overlay, as realpath_tests.c builds it. */
char *t_realpath(const char *restrict filename, char *restrict resolved);

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* /tmp/w holds the folder real, which holds the file f, and when link is
 * not null the link there to real, which this process makes. */
int link_tree(const char *link)
{
	fake_links_reset();
	fake_dir("/tmp");
	fake_dir("/tmp/w");
	fake_dir("/tmp/w/real");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/real/f", O_WRONLY | O_CREAT, 0644);
	if (fd >= 0) fs(SYS_close, fd, 0, 0, 0);
	if (fd < 0 || !link) return fd < 0 ? (int)fd : 0;
	return (int)fs(SYS_symlink, (long)"real", (long)link, 0, 0);
}

int link_symlink(void)
{
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	CHECK(fake_symlinks == 1, "%ld SYMLINK requests for one symlink", fake_symlinks);
	long d = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w", O_RDONLY | O_DIRECTORY, 0);
	CHECK(d >= 0, "open of /tmp/w: %ld", d);
	long r = fs(SYS_symlinkat, (long)"/tmp/w/real/f", d, (long)"abs", 0);
	CHECK(r == 0, "symlinkat by a dirfd: %ld", r);
	char buf[32];
	r = fs(SYS_readlink, (long)"/tmp/w/abs", (long)buf, sizeof buf, 0);
	CHECK(r == 13 && !memcmp(buf, "/tmp/w/real/f", 13), "the link the dirfd made reads %ld", r);
	CHECK((r = fs(SYS_symlink, (long)"x", (long)"/tmp/w/ln", 0, 0)) == -EEXIST, "over a link: %ld", r);
	CHECK((r = fs(SYS_symlink, (long)"x", (long)"/tmp/w/real", 0, 0)) == -EEXIST, "over a folder: %ld", r);
	return 0;
}

int link_readlink(void)
{
	char buf[16];
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	memset(buf, 'x', sizeof buf);
	long r = fs(SYS_readlink, (long)"/tmp/w/ln", (long)buf, sizeof buf, 0);
	CHECK(r == 4 && !memcmp(buf, "realx", 5), "readlink gave %ld, \"%.5s\"", r, buf);
	CHECK(fake_readlinks == 1, "%ld READLINK requests for one readlink", fake_readlinks);
	return 0;
}

/* Cut to the buffer with no NUL, as Linux; a size of 0 is EINVAL, asked of no one. */
int link_readlink_cut(void)
{
	char buf[16];
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	memset(buf, 'x', sizeof buf);
	long r = fs(SYS_readlink, (long)"/tmp/w/ln", (long)buf, 2, 0);
	CHECK(r == 2 && !memcmp(buf, "rex", 3), "readlink into 2 bytes gave %ld, \"%.3s\"", r, buf);
	r = fs(SYS_readlink, (long)"/tmp/w/ln", (long)buf, 0, 0);
	CHECK(r == -EINVAL && fake_readlinks == 1, "a size of 0 gave %ld after %ld asks", r, fake_readlinks);
	return 0;
}

/* EINVAL for whatever is there and no link, the errno of a lookup else. */
int link_readlink_einval(void)
{
	char buf[16];
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	static const struct { const char *path; long want; } cases[] = {
		{ "/tmp/w/real", -EINVAL }, { "/tmp/w/real/f", -EINVAL }, { "/", -EINVAL },
		{ "/dev/null", -EINVAL }, { "/tmp/w/none", -ENOENT }, { "/tmp/w/real/f/x", -ENOTDIR },
	};
	for (size_t i = 0; i < sizeof cases / sizeof *cases; i++) {
		long r = fs(SYS_readlink, (long)cases[i].path, (long)buf, sizeof buf, 0);
		CHECK(r == cases[i].want, "readlink(%s) gave %ld, not %ld", cases[i].path, r, cases[i].want);
	}
	return 0;
}

int link_readlinkat(void)
{
	char buf[16];
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	long d = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w", O_RDONLY | O_DIRECTORY, 0);
	CHECK(d >= 0, "open of /tmp/w: %ld", d);
	long r = fs(SYS_readlinkat, d, (long)"ln", (long)buf, sizeof buf);
	CHECK(r == 4 && !memcmp(buf, "real", 4), "readlinkat(/tmp/w, ln) gave %ld", r);
	long f = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/real/f", O_RDONLY, 0);
	CHECK((r = fs(SYS_readlinkat, f, (long)"ln", (long)buf, sizeof buf)) == -ENOTDIR, "a file dirfd: %ld", r);
	CHECK(fs(SYS_chdir, (long)"/tmp/w", 0, 0, 0) == 0, "chdir /tmp/w");
	r = fs(SYS_readlinkat, AT_FDCWD, (long)"ln", (long)buf, sizeof buf);
	CHECK(r == 4 && !memcmp(buf, "real", 4), "readlinkat(AT_FDCWD, ln) gave %ld", r);
	return 0;
}

int link_realpath(void)
{
	char buf[4096];
	CHECK(link_tree("/tmp/w/ln") == 0, "symlink(real, /tmp/w/ln) failed");
	char *r = t_realpath("/tmp/w/ln/f", buf);
	CHECK(r && !strcmp(r, "/tmp/w/real/f"), "realpath through ln gave %s", r ? r : "NULL");
	CHECK(fs(SYS_symlink, (long)"/tmp/w/ln/f", (long)"/tmp/w/abs", 0, 0) == 0, "symlink abs");
	r = t_realpath("/tmp/w/abs", buf);
	CHECK(r && !strcmp(r, "/tmp/w/real/f"), "realpath through two links gave %s", r ? r : "NULL");
	CHECK(fs(SYS_symlink, (long)"gone", (long)"/tmp/w/dangling", 0, 0) == 0, "symlink dangling");
	errno = 0;
	CHECK(!t_realpath("/tmp/w/dangling", buf) && errno == ENOENT, "a dangling link gave errno %d", errno);
	return 0;
}
