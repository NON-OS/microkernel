/*
 * ".." in a path (overlay/src/nonos/dotdot.c and fd.c normalise): it leaves
 * a directory as Linux leaves it, and fails as Linux fails when the name
 * before it is a file (ENOTDIR) or missing (ENOENT); "/.." stays at the root.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_file_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

static long stat_of(const char *path, struct stat *st)
{
	int handled = 0;
	return __nonos_file_syscall(SYS_newfstatat, AT_FDCWD, (long)path, (long)st, 0, 0, 0, &handled);
}

static long open_of(const char *path)
{
	int handled = 0;
	return __nonos_file_syscall(SYS_openat, AT_FDCWD, (long)path, O_RDONLY, 0, 0, 0, &handled);
}

int dotdot_looked_up(void)
{
	struct stat st;
	long r;
	fake_dir("/tmp");
	fake_dir("/tmp/d");
	int handled = 0;
	long fd = __nonos_file_syscall(SYS_openat, AT_FDCWD, (long)"/tmp/f", O_RDWR | O_CREAT, 0644, 0, 0, &handled);
	CHECK(fd >= 0, "create /tmp/f: %ld", fd);
	CHECK((r = stat_of("/tmp/d/..", &st)) == 0 && S_ISDIR(st.st_mode), "/tmp/d/..: %ld", r);
	CHECK((r = open_of("/tmp/d/../f")) >= 0, "/tmp/d/../f: %ld", r);
	CHECK((r = stat_of("/tmp/f/..", &st)) == -ENOTDIR, "/tmp/f/.. of a file: %ld", r);
	CHECK((r = open_of("/tmp/f/../f")) == -ENOTDIR, "/tmp/f/../f: %ld", r);
	CHECK((r = stat_of("/tmp/none/..", &st)) == -ENOENT, "/tmp/none/..: %ld", r);
	CHECK((r = stat_of("/tmp/./d/./..", &st)) == 0, "/tmp/./d/./..: %ld", r);
	CHECK((r = stat_of("/../tmp", &st)) == 0 && S_ISDIR(st.st_mode), "/../tmp: %ld", r);
	return 0;
}
