/*
 * preadv, pwritev, preadv2 and pwritev2: each iovec in turn through the
 * positional path of fd.c (pread64 and pwrite64 at the offset plus what is
 * done), so the offset of the description never moves. A short transfer ends
 * the call, and an error after some bytes answers the bytes, as Linux does.
 * Each iovec is one step under the position lock of fd.c, not the whole
 * call: a positional write of another thread can land between two of them,
 * and each step looks the descriptor up again.
 *
 * The raw calls take (fd, iov, cnt, pos_l, pos_h) and the v2 forms a flags
 * word after them (musl src/unistd/preadv.c, pwritev.c). NONOS builds only
 * 64-bit targets, where pos_l is the whole offset and pos_h is not read.
 * A v2 offset of -1 is the position of the description, served by readv and
 * writev, which move it.
 *
 * The v2 flags: 0 and RWF_HIPRI, a hint of priority, are taken. Every other
 * bit, known (RWF_DSYNC, RWF_SYNC, RWF_NOWAIT, RWF_APPEND, RWF_NOAPPEND,
 * RWF_ATOMIC, RWF_DONTCACHE, RWF_NOSIGNAL) or not, is refused with
 * EOPNOTSUPP, the errno Linux gives a flag it does not support, so no caller
 * is told a write was synced or kept off the end of an append file when it
 * was not. musl pwrite and pwritev ask pwritev2 with RWF_NOAPPEND first and
 * take this refusal as the cue to use pwrite64 and pwritev themselves.
 *
 * The iovec array is read where it is, as readv in fd.c reads it: the
 * library shares the address space of the caller and has no probe of what
 * is mapped, so only a null array answers EFAULT.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include "nonos.h"
#include "fd.h"

#define HIPRI 0x01
#define AT_POSITION (-1L)

/* The bytes the iovecs ask for, checked as import_iovec in Linux checks
 * them: a count past IOV_MAX is EINVAL, and so is, among several, a length
 * negative as ssize_t. A length no user buffer can have, one that takes the
 * sum past SSIZE_MAX, fails the address check of Linux with EFAULT. */
static long vec_sum(const struct iovec *iov, long cnt, long *sum)
{
	if (cnt < 0 || cnt > IOV_MAX) return -EINVAL;
	if (cnt && !iov) return -EFAULT;
	for (long i = 0; i < cnt; i++)
		if (cnt > 1 && (ssize_t)iov[i].iov_len < 0) return -EINVAL;
	*sum = 0;
	for (long i = 0; i < cnt; i++) {
		if (iov[i].iov_len > (size_t)(SSIZE_MAX - *sum)) return -EFAULT;
		*sum += iov[i].iov_len;
	}
	return 0;
}

static long vec_at(int fd, const struct iovec *iov, long cnt, long off, int write)
{
	long done = 0;
	for (long i = 0; i < cnt; i++) {
		if (!iov[i].iov_len) continue;
		int h;
		long r = __nonos_file_syscall(write ? SYS_pwrite64 : SYS_pread64, fd,
		                              (long)iov[i].iov_base, iov[i].iov_len, off + done, 0, 0, &h);
		if (r < 0) return done ? done : r;
		done += r;
		if ((size_t)r < iov[i].iov_len) break;
	}
	return done;
}

/*
 * The four calls, v2 0 for preadv and pwritev, in the order of Linux
 * (do_preadv, vfs_readv, rw_verify_area, then the flags): a negative offset
 * before the descriptor, ESPIPE before the access mode and the iovecs, and
 * no bytes to move answers 0 before the end and the flags are checked.
 */
static long do_vec(int fd, const struct iovec *iov, long cnt, long off, long flags, int v2, int write)
{
	int at = !v2 || off != AT_POSITION, h;
	long sum;
	if (off < (v2 ? AT_POSITION : 0)) return -EINVAL;
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return -EBADF;
	int kind = o->kind, acc = ofd_flags(o) & O_ACCMODE;
	__nonos_ofd_put(o);
	if (at && kind != K_FILE) return -ESPIPE;
	if (acc == (write ? O_RDONLY : O_WRONLY)) return -EBADF;
	long rc = vec_sum(iov, cnt, &sum);
	if (rc || !sum) return rc;
	if (at && off > LONG_MAX - sum) return -EINVAL;
	if (flags & ~HIPRI) return -EOPNOTSUPP;
	if (at) return vec_at(fd, iov, cnt, off, write);
	return __nonos_file_syscall(write ? SYS_writev : SYS_readv, fd, (long)iov, cnt, 0, 0, 0, &h);
}

hidden long __nonos_vec_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)e;
	*handled = 1;
	switch (n) {
	case SYS_preadv:   return do_vec(a, (const struct iovec *)b, c, d, 0, 0, 0);
	case SYS_pwritev:  return do_vec(a, (const struct iovec *)b, c, d, 0, 0, 1);
	case SYS_preadv2:  return do_vec(a, (const struct iovec *)b, c, d, f, 1, 0);
	case SYS_pwritev2: return do_vec(a, (const struct iovec *)b, c, d, f, 1, 1);
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
