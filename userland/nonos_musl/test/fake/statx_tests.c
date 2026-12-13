/*
 * statx (overlay/src/nonos/statx.c): a file, a directory and a device
 * answered as fstatat answers them, with a mask naming only what the store
 * keeps (times for a regular file alone); the descriptor forms through
 * AT_EMPTY_PATH; a file just written, asked as Zig std asks it; and the
 * refusals Linux gives for unknown flags, both sync kinds, the reserved
 * mask bit, a null buffer and a null path.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <sys/sysmacros.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define ALWAYS (STATX_TYPE | STATX_MODE | STATX_NLINK | STATX_UID | STATX_GID \
		| STATX_INO | STATX_SIZE | STATX_BLOCKS)

long __nonos_file_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_vec_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

/* statx through the library dispatch, as the system call reaches it. */
static long statx_mask(long dirfd, const char *path, long flags, unsigned mask, struct statx *x)
{
	int handled = 0;
	return __nonos_file_syscall(SYS_statx, dirfd, (long)path, flags, mask, (long)x, 0, &handled);
}

static long statx_of(long dirfd, const char *path, long flags, struct statx *x)
{
	return statx_mask(dirfd, path, flags, STATX_BASIC_STATS, x);
}

int statx_file(void)
{
	struct statx x, y;
	struct stat st;
	fake_dir("/tmp");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/s", O_RDWR | O_CREAT, 0644);
	CHECK(fd >= 0, "create: %ld", fd);
	static char body[5000];
	CHECK(fs(SYS_write, fd, (long)body, sizeof body, 0) == (long)sizeof body, "write");
	memset(&x, 0xa5, sizeof x);
	long r = statx_of(AT_FDCWD, "/tmp/s", 0, &x);
	CHECK(r == 0, "statx returned %ld", r);
	CHECK(x.stx_mask == (ALWAYS | STATX_ATIME | STATX_MTIME | STATX_CTIME), "mask %#x", x.stx_mask);
	CHECK(S_ISREG(x.stx_mode) && x.stx_size == 5000 && x.stx_blocks == 10 && x.stx_nlink == 1,
	      "mode %o size %llu blocks %llu", x.stx_mode, (unsigned long long)x.stx_size,
	      (unsigned long long)x.stx_blocks);
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/s", (long)&st, 0) == 0, "fstatat");
	CHECK(x.stx_ino == st.st_ino && x.stx_mtime.tv_sec == st.st_mtim.tv_sec
	      && x.stx_mtime.tv_nsec == st.st_mtim.tv_nsec, "statx and fstatat differ");
	CHECK(x.stx_btime.tv_sec == 0 && x.stx_attributes == 0, "a birth time or attribute was made up");
	CHECK(statx_of(fd, "", AT_EMPTY_PATH, &y) == 0 && y.stx_ino == x.stx_ino, "the descriptor form differs");
	CHECK(statx_of(fd, 0, AT_EMPTY_PATH, &y) == 0 && y.stx_size == 5000, "a null path with AT_EMPTY_PATH");
	CHECK(statx_of(AT_FDCWD, "/tmp/s", AT_SYMLINK_NOFOLLOW | AT_STATX_DONT_SYNC, &y) == 0,
	      "the flags Linux takes were refused");
	return 0;
}

/* What Zig std (Io/Threaded.zig statFromLinux) requires in the mask of a
 * stat, else it answers error.Unexpected, and the request it sends. */
#define ZIG_CHECK (STATX_TYPE | STATX_MODE | STATX_MTIME | STATX_CTIME | STATX_INO | STATX_SIZE | STATX_NLINK)
#define ZIG_ASK (ZIG_CHECK | STATX_ATIME | STATX_BLOCKS)

/* A file written and closed, stated by path, then grown by pwritev and stated
 * by descriptor: regular, its size, every field Zig std checks, ctime mtime. */
int statx_fresh(void)
{
	struct statx x;
	fake_dir("/tmp");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/z", O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0666);
	CHECK(fd >= 0 && fs(SYS_write, fd, (long)"0123456789", 10, 0) == 10 && fs(SYS_close, fd, 0, 0, 0) == 0, "write");
	CHECK(statx_mask(AT_FDCWD, "/tmp/z", AT_NO_AUTOMOUNT, ZIG_ASK, &x) == 0, "statx by path");
	CHECK((x.stx_mask & ZIG_CHECK) == ZIG_CHECK, "mask %#x lacks %#x", x.stx_mask, ZIG_CHECK & ~x.stx_mask);
	CHECK(S_ISREG(x.stx_mode) && x.stx_size == 10, "mode %o size %llu", x.stx_mode, (unsigned long long)x.stx_size);
	CHECK(x.stx_ctime.tv_sec == x.stx_mtime.tv_sec && x.stx_ctime.tv_nsec == x.stx_mtime.tv_nsec, "ctime");
	fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/z", O_RDWR, 0);
	struct iovec iov[2] = { { "abc", 3 }, { "defg", 4 } };
	int handled = 0;
	CHECK(fd >= 0 && __nonos_vec_syscall(SYS_pwritev, fd, (long)iov, 2, 20, 0, 0, &handled) == 7 && handled, "pwritev");
	CHECK(statx_mask(fd, "", AT_EMPTY_PATH, ZIG_ASK, &x) == 0, "statx by descriptor");
	CHECK((x.stx_mask & ZIG_CHECK) == ZIG_CHECK && S_ISREG(x.stx_mode) && x.stx_size == 27
	      && fs(SYS_close, fd, 0, 0, 0) == 0,
	      "after pwritev: mask %#x mode %o size %llu", x.stx_mask, x.stx_mode, (unsigned long long)x.stx_size);
	return 0;
}

int statx_dir_dev(void)
{
	struct statx x;
	struct stat st;
	fake_dir("/tmp");
	CHECK(statx_of(AT_FDCWD, "/tmp", 0, &x) == 0, "statx of a directory");
	CHECK(S_ISDIR(x.stx_mode) && x.stx_mask == ALWAYS, "directory mode %o mask %#x", x.stx_mode, x.stx_mask);
	CHECK(statx_of(AT_FDCWD, "/dev/null", 0, &x) == 0, "statx of /dev/null");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/dev/null", (long)&st, 0) == 0, "fstatat of /dev/null");
	CHECK(S_ISCHR(x.stx_mode) && x.stx_mask == ALWAYS, "device mode %o mask %#x", x.stx_mode, x.stx_mask);
	CHECK(x.stx_rdev_major == major(st.st_rdev) && x.stx_rdev_minor == minor(st.st_rdev),
	      "device number %u:%u", x.stx_rdev_major, x.stx_rdev_minor);
	return 0;
}

int statx_refusals(void)
{
	struct statx x;
	fake_dir("/tmp");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/r", O_RDWR | O_CREAT, 0644);
	CHECK(fd >= 0, "create: %ld", fd);
	CHECK(statx_of(AT_FDCWD, "/tmp/r", 0x1, &x) == -EINVAL, "an unknown flag was taken");
	CHECK(statx_of(AT_FDCWD, "/tmp/r", AT_STATX_FORCE_SYNC | AT_STATX_DONT_SYNC, &x) == -EINVAL,
	      "both sync kinds were taken");
	CHECK(statx_mask(AT_FDCWD, "/tmp/r", 0, 0x80000000U, &x) == -EINVAL, "the reserved mask bit was taken");
	CHECK(statx_of(AT_FDCWD, "/tmp/r", 0, 0) == -EFAULT, "a null buffer was taken");
	CHECK(statx_of(AT_FDCWD, 0, 0, &x) == -EFAULT, "a null path was taken");
	CHECK(statx_of(AT_FDCWD, "/tmp/none", 0, &x) == -ENOENT, "a missing path was taken");
	CHECK(statx_of(AT_FDCWD, "/tmp/r/x", 0, &x) == -ENOTDIR, "a path through a file was taken");
	CHECK(statx_of(900, "", AT_EMPTY_PATH, &x) == -EBADF, "a closed descriptor was taken");
	return 0;
}
