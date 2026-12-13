/*
 * preadv, pwritev, preadv2 and pwritev2 (overlay/src/nonos/vectored.c): the
 * iovecs written and read back at an offset that never moves, the v2 forms
 * at offset -1 moving it, a short read at the end, the bytes kept when a
 * later iovec fails, and the refusals Linux gives, in its order.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <unistd.h>
#include "fake.h"

/* linux/fs.h has it; the host uio.h may not. */
#ifndef RWF_NOAPPEND
#define RWF_NOAPPEND 0x20
#endif

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_vec_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

static long vec(long n, long fd, struct iovec *iov, long cnt, long off, long flags)
{
	int handled = 0;
	return __nonos_vec_syscall(n, fd, (long)iov, cnt, off, 0, flags, &handled);
}

static long here_at(long fd)
{
	return fs(SYS_lseek, fd, 0, SEEK_CUR, 0);
}

static long open_file(const char *path)
{
	fake_dir("/tmp");
	long f = fs(SYS_openat, AT_FDCWD, (long)path, O_RDWR | O_CREAT, 0644);
	if (f >= 0 && fs(SYS_write, f, (long)"0123456789", 10, 0) != 10) return -1;
	return f;
}

int vectored_at(void)
{
	char a[3], b[4];
	struct iovec w[2] = { { "ab", 2 }, { "cde", 3 } }, r[2] = { { a, 3 }, { b, 4 } };
	fake_max_file = 1048576;
	long f = open_file("/tmp/v");
	CHECK(f >= 0 && here_at(f) == 10, "setup");
	CHECK(vec(SYS_pwritev, f, w, 2, 2, 0) == 5 && here_at(f) == 10, "pwritev moved the offset: %ld", here_at(f));
	CHECK(vec(SYS_preadv, f, r, 2, 1, 0) == 7 && here_at(f) == 10, "preadv moved the offset: %ld", here_at(f));
	CHECK(!memcmp(a, "1ab", 3) && !memcmp(b, "cde7", 4), "read back %.3s %.4s", a, b);
	CHECK(vec(SYS_preadv, f, r, 2, 8, 0) == 2 && !memcmp(a, "89", 2), "a short read at the end");
	CHECK(vec(SYS_preadv, f, r, 2, 100, 0) == 0, "a read past the end");
	CHECK(vec(SYS_preadv, f, r, 0, 0, 0) == 0 && vec(SYS_pwritev, f, w, 0, 0, 0) == 0, "zero iovecs");
	CHECK(vec(SYS_pwritev, f, w, 2, 1048576 - 2, 0) == 2, "bytes before a failing iovec were not answered");
	CHECK(vec(SYS_pwritev, f, w, 2, 1048576, 0) == -EFBIG, "an iovec past the largest file");
	return 0;
}

int vectored_v2(void)
{
	char a[3], b[2];
	struct iovec w[1] = { { "xy", 2 } }, r[2] = { { a, 3 }, { b, 2 } };
	int p[2];
	long f = open_file("/tmp/v2");
	CHECK(f >= 0 && fs(SYS_lseek, f, 0, SEEK_SET, 0) == 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	CHECK(vec(SYS_pwritev2, f, w, 1, -1, 0) == 2 && here_at(f) == 2, "pwritev2 at -1: %ld", here_at(f));
	CHECK(vec(SYS_preadv2, f, r, 2, -1, 0) == 5 && here_at(f) == 7, "preadv2 at -1: %ld", here_at(f));
	CHECK(!memcmp(a, "234", 3) && !memcmp(b, "56", 2), "read at -1 %.3s %.2s", a, b);
	CHECK(vec(SYS_preadv2, f, r, 2, 0, RWF_HIPRI) == 5 && here_at(f) == 7 && !memcmp(a, "xy2", 3),
	      "preadv2 at 0 with RWF_HIPRI");
	CHECK(vec(SYS_pwritev2, f, w, 1, 8, 0) == 2 && here_at(f) == 7, "pwritev2 at 8 moved the offset");
	CHECK(vec(SYS_pwritev2, p[1], w, 1, -1, 0) == 2 && vec(SYS_preadv2, p[0], r, 1, -1, 0) == 2,
	      "a pipe at -1");
	return 0;
}

int vectored_refusals(void)
{
	char a[4];
	struct iovec r[1] = { { a, 4 } }, none[1] = { { a, 0 } };
	struct iovec big[2] = { { a, SSIZE_MAX }, { a, 1 } }, neg[2] = { { a, (size_t)-1 }, { a, 1 } };
	int p[2];
	long f = open_file("/tmp/v3"), wo = fs(SYS_openat, AT_FDCWD, (long)"/tmp/v3", O_WRONLY, 0);
	long ro = fs(SYS_openat, AT_FDCWD, (long)"/tmp/v3", O_RDONLY, 0);
	CHECK(f >= 0 && wo >= 0 && ro >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	CHECK(vec(SYS_preadv, 99, r, 1, 0, 0) == -EBADF && vec(SYS_pwritev, 99, r, 1, 0, 0) == -EBADF
	      && vec(SYS_preadv2, 99, r, 1, -1, 0) == -EBADF && vec(SYS_pwritev2, 99, r, 1, 0, 0) == -EBADF,
	      "a bad descriptor");
	CHECK(vec(SYS_preadv, 99, r, -1, -1, 0) == -EINVAL && vec(SYS_preadv2, 99, r, 1, -2, 0) == -EINVAL,
	      "the offset not checked before the descriptor");
	CHECK(vec(SYS_preadv, f, r, 1, -1, 0) == -EINVAL && vec(SYS_pwritev, f, r, 0, -1, 0) == -EINVAL,
	      "a negative offset");
	CHECK(vec(SYS_preadv, p[0], r, 1, -1, 0) == -EINVAL, "a negative offset on a pipe");
	CHECK(vec(SYS_preadv2, f, r, 1, -2, 0) == -EINVAL && vec(SYS_preadv2, p[0], r, 1, -2, 0) == -EINVAL,
	      "an offset below -1");
	CHECK(vec(SYS_preadv, f, r, -1, 0, 0) == -EINVAL, "an iovcnt of -1");
	CHECK(vec(SYS_preadv, f, r, IOV_MAX + 1, 0, 0) == -EINVAL, "an iovcnt past IOV_MAX");
	CHECK(vec(SYS_preadv, f, big, 2, 0, 0) == -EFAULT, "lengths past SSIZE_MAX");
	CHECK(vec(SYS_preadv, f, neg, 2, 0, 0) == -EINVAL, "a length negative as ssize_t");
	CHECK(vec(SYS_preadv, f, r, 1, LONG_MAX - 2, 0) == -EINVAL, "an end past the largest offset");
	CHECK(vec(SYS_pwritev2, f, r, 1, LONG_MAX - 2, RWF_DSYNC) == -EINVAL, "the flags before the end");
	CHECK(vec(SYS_preadv, p[0], r, 1, 0, 0) == -ESPIPE && vec(SYS_pwritev, p[1], r, 0, 0, 0) == -ESPIPE,
	      "a pipe at an offset");
	CHECK(vec(SYS_preadv, p[0], r, -1, 0, 0) == -ESPIPE && vec(SYS_preadv, p[0], big, 2, 0, 0) == -ESPIPE
	      && vec(SYS_preadv, p[0], r, IOV_MAX + 1, 0, 0) == -ESPIPE, "the iovecs before ESPIPE");
	CHECK(vec(SYS_pwritev2, p[1], r, 1, 0, RWF_DSYNC) == -ESPIPE, "a pipe at an offset with a flag");
	CHECK(vec(SYS_preadv, wo, r, 0, 0, 0) == -EBADF && vec(SYS_preadv, wo, none, 1, 0, 0) == -EBADF
	      && vec(SYS_preadv2, wo, r, 0, -1, 0) == -EBADF && vec(SYS_pwritev, ro, none, 1, 0, 0) == -EBADF,
	      "the access mode not checked with no bytes to move");
	CHECK(vec(SYS_pwritev2, f, none, 1, 0, 0x10000) == 0 && vec(SYS_pwritev2, f, r, 0, -1, 0x100) == 0,
	      "the flags checked with no bytes to move");
	CHECK(vec(SYS_pwritev2, f, r, 1, 0, RWF_DSYNC) == -EOPNOTSUPP, "RWF_DSYNC taken");
	CHECK(vec(SYS_pwritev2, f, r, 1, -1, 0x10000) == -EOPNOTSUPP && here_at(f) == 10, "an unknown flag taken");
	CHECK(vec(SYS_pwritev2, f, r, 1, 0, 0x100) == -EOPNOTSUPP, "RWF_NOSIGNAL taken");
	CHECK(vec(SYS_pwritev2, f, r, 1, 0, RWF_NOAPPEND) == -EOPNOTSUPP, "RWF_NOAPPEND taken");
	return 0;
}
