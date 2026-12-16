/*
 * chown and its forms (overlay/src/nonos/chown.c): every form taken when it
 * names the owner and group the file already stats with, or -1; any other
 * owner or group EPERM; and the lookup refusals Linux gives first, ENOENT,
 * EBADF, EFAULT and EINVAL for an unknown flag.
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

/* A call through the library dispatch, as the system call reaches it. */
static long call(long n, long a, long b, long c, long d, long e)
{
	int handled = 0;
	return __nonos_file_syscall(n, a, b, c, d, e, 0, &handled);
}

static long chown_at(long dirfd, const char *path, long uid, long gid, long flags)
{
	return call(SYS_fchownat, dirfd, (long)path, uid, gid, flags);
}

/* A file made in /tmp, its descriptor in *fd and its owner in *st. */
static int made(long *fd, struct stat *st)
{
	fake_dir("/tmp");
	*fd = call(SYS_openat, AT_FDCWD, (long)"/tmp/own", O_RDWR | O_CREAT, 0644, 0);
	if (*fd < 0) return 1;
	return call(SYS_newfstatat, AT_FDCWD, (long)"/tmp/own", (long)st, 0, 0) != 0;
}

int chown_unchanged(void)
{
	long fd;
	struct stat st;
	CHECK(made(&fd, &st) == 0, "create /tmp/own");
	long u = st.st_uid, g = st.st_gid;
	long r = call(SYS_chown, (long)"/tmp/own", u, g, 0, 0);
	CHECK(r == 0, "chown to its own owner returned %ld", r);
	CHECK(call(SYS_chown, (long)"/tmp/own", -1, -1, 0, 0) == 0, "chown -1 -1");
	CHECK(call(SYS_lchown, (long)"/tmp/own", u, -1, 0, 0) == 0, "lchown");
	CHECK(call(SYS_fchown, fd, -1, g, 0, 0) == 0, "fchown");
	CHECK(chown_at(AT_FDCWD, "/tmp/own", u, g, AT_SYMLINK_NOFOLLOW) == 0, "fchownat");
	CHECK(chown_at(fd, "", u, g, AT_EMPTY_PATH) == 0, "fchownat with AT_EMPTY_PATH");
	return 0;
}

int chown_refusals(void)
{
	long fd, r;
	struct stat st;
	CHECK(made(&fd, &st) == 0, "create /tmp/own");
	long u = st.st_uid, g = st.st_gid;
	CHECK((r = call(SYS_chown, (long)"/tmp/own", u + 1, g, 0, 0)) == -EPERM, "another owner: %ld", r);
	CHECK((r = call(SYS_chown, (long)"/tmp/own", u, g + 1, 0, 0)) == -EPERM, "another group: %ld", r);
	CHECK((r = chown_at(AT_FDCWD, "/tmp/own", 0, -1, 0)) == -EPERM, "fchownat to root: %ld", r);
	CHECK((r = chown_at(AT_FDCWD, "/tmp/own", -1, 0, 0)) == -EPERM, "fchownat to group 0: %ld", r);
	CHECK((r = call(SYS_chown, (long)"/tmp/none", u, g, 0, 0)) == -ENOENT, "a missing file: %ld", r);
	CHECK((r = call(SYS_chown, 0, u, g, 0, 0)) == -EFAULT, "a null path: %ld", r);
	CHECK((r = call(SYS_fchown, 999, u, g, 0, 0)) == -EBADF, "a closed descriptor: %ld", r);
	CHECK((r = call(SYS_fchown, AT_FDCWD, u, g, 0, 0)) == -EBADF, "fchown of AT_FDCWD: %ld", r);
	CHECK((r = chown_at(AT_FDCWD, "", u, g, 0)) == -ENOENT, "an empty path: %ld", r);
	CHECK((r = chown_at(AT_FDCWD, "/tmp/own", u, g, 0x8000)) == -EINVAL, "an unknown flag: %ld", r);
	return 0;
}
