/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * linkat of an open file (AT_EMPTY_PATH) and link by a rooted process
 * (hard_link.c), over the trees of hard_link_tests.c.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"
#include "link_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static long by_fd(long fd, const char *new, int flags)
{
	int handled = 0;
	return __nonos_file_syscall(SYS_linkat, fd, (long)"", AT_FDCWD, (long)new, flags, 0, &handled);
}

/* An empty source names the open file with AT_EMPTY_PATH, placed by the
 * mount it was opened on, and nothing without the flag. */
int hard_empty_path(void)
{
	int p[2];
	CHECK(hard_tree() == 0, "the tree");
	long f = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/real/f", O_RDONLY, 0);
	long t = fs(SYS_openat, AT_FDCWD, (long)"/toolchains/t", O_RDONLY, 0);
	long d = fs(SYS_openat, AT_FDCWD, (long)"/tmp/w/real", O_RDONLY | O_DIRECTORY, 0);
	long z = fs(SYS_openat, AT_FDCWD, (long)"/dev/null", O_RDONLY, 0);
	CHECK(f >= 0 && t >= 0 && d >= 0 && z >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	long r = by_fd(f, "/tmp/w/h", AT_EMPTY_PATH);
	CHECK(r == -EPERM, "an open file gave %ld", r);
	CHECK((r = by_fd(d, "/tmp/w/h", AT_EMPTY_PATH)) == -EPERM, "an open folder gave %ld", r);
	CHECK((r = by_fd(d, "/toolchains/n", AT_EMPTY_PATH)) == -EROFS, "a folder into /toolchains gave %ld", r);
	CHECK((r = by_fd(AT_FDCWD, "/tmp/w/h", AT_EMPTY_PATH)) == -EPERM, "the working folder gave %ld", r);
	CHECK((r = by_fd(t, "/tmp/w/h", AT_EMPTY_PATH)) == -EXDEV, "a file of /toolchains gave %ld", r);
	CHECK((r = by_fd(z, "/tmp/w/h", AT_EMPTY_PATH)) == -EXDEV, "/dev/null gave %ld", r);
	CHECK((r = by_fd(p[0], "/tmp/w/h", AT_EMPTY_PATH)) == -EXDEV, "a pipe gave %ld", r);
	CHECK((r = by_fd(f, "/toolchains/n", AT_EMPTY_PATH)) == -EROFS, "into /toolchains gave %ld", r);
	CHECK((r = by_fd(f, "/tmp/w/g", AT_EMPTY_PATH)) == -EEXIST, "over a name gave %ld", r);
	CHECK((r = by_fd(999, "/tmp/w/h", AT_EMPTY_PATH)) == -EBADF, "a closed handle gave %ld", r);
	CHECK((r = by_fd(f, "/tmp/w/h", 0)) == -ENOENT, "an empty name without the flag gave %ld", r);
	return hard_untouched();
}

/* A rooted process is told EACCES for a name outside its root, as any stat
 * of it is (the root gate of capsule_vfs), and EPERM inside. */
int hard_rooted(void)
{
	CHECK(hard_tree() == 0, "the tree");
	fake_stat_root = "/tmp/w";
	long r = fs(SYS_link, (long)"/tmp/w/real/f", (long)"/tmp/h", 0, 0);
	CHECK(r == -EACCES, "a new name outside the root gave %ld", r);
	CHECK((r = fs(SYS_link, (long)"/toolchains/t", (long)"/tmp/w/h", 0, 0)) == -EACCES, "a source outside: %ld", r);
	CHECK((r = fs(SYS_link, (long)"/tmp/w/real/f", (long)"/tmp/w/h", 0, 0)) == -EPERM, "both inside: %ld", r);
	return hard_untouched();
}

/* A folder the store holds no entry for, only names below it, stats with no
 * number (fd.c implicit_dir), so its path places it. */
int hard_implicit(void)
{
	static const struct { const char *tree, *name, *new; long want; } cases[] = {
		{ "/pkg/sub/", "/pkg/sub/README", "/pkg/sub/n", -EXDEV },
		{ "/toolchains/sub/", "/toolchains/sub/f", "/toolchains/sub/n", -EROFS },
	};
	unsigned char body[64];
	CHECK(hard_tree() == 0, "the tree");
	for (size_t i = 0; i < sizeof cases / sizeof *cases; i++) {
		size_t l = strlen(cases[i].name);
		body[0] = (unsigned char)l;
		memcpy(body + 1, cases[i].name, l);
		fake_listing(cases[i].tree, body, 1 + l);
		long r = fs(SYS_link, (long)"/tmp/w/real/f", (long)cases[i].new, 0, 0);
		CHECK(r == cases[i].want, "link into %s gave %ld, not %ld", cases[i].tree, r, cases[i].want);
	}
	return hard_untouched();
}

/* The mount cases read bit 62 and bit 63 of an inode number only while
 * these numbers hold them: /pkg/lib both; of the hash fd.c path_ino gives
 * these exact paths, which the fake sends no number for, /tmp/w/g bit 63
 * and /tmp/w/real/f bit 62. A renamed fixture must keep such paths, or
 * hard-number and hard-no-number may no longer fail. */
int hard_numbers(void)
{
	struct stat g, f;
	CHECK(hard_tree() == 0, "the tree");
	CHECK(fake_mount_ino("/pkg/lib") >> 62 == 3, "the number of /pkg/lib lost a bit");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/w/g", (long)&g, 0) == 0 && g.st_ino >> 62 == 2,
		"the number of /tmp/w/g lost bit 63");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/w/real/f", (long)&f, 0) == 0 && f.st_ino >> 62 == 1,
		"the number of /tmp/w/real/f lost bit 62");
	return 0;
}
