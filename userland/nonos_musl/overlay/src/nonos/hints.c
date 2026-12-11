/*
 * fadvise64 and fallocate, refused in the order Linux checks them.
 *
 * fadvise64: the advice is a hint, and the store keeps every file whole in
 * memory, so there is nothing to read ahead or drop; a valid advice on any
 * descriptor but a pipe answers 0, as Linux answers it for a file with no
 * page cache to act on.
 *
 * fallocate: mode 0 sets aside the range by growing the file to its end,
 * and the store fills what it grows with zero bytes it really holds
 * (capsule_vfs store truncate), so the space is taken, not promised. A
 * range already inside the file is already held. Every other mode, keeping
 * the size, punching a hole or moving a range, the store cannot honour and
 * answers EOPNOTSUPP. The grow is done under the description position lock,
 * so a write through the same description cannot land between the length
 * read and the grow; a write through another description of the same file
 * can, and a grow is then the only change made.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "kstat.h"
#include "lock.h"
#include "nonos.h"
#include "fd.h"

/* The mode bits of linux/falloc.h; musl names the first two alone. */
#define FALLOC_FL_NO_HIDE_STALE  0x04
#define FALLOC_FL_COLLAPSE_RANGE 0x08
#define FALLOC_FL_ZERO_RANGE     0x10
#define FALLOC_FL_INSERT_RANGE   0x20
#define FALLOC_FL_UNSHARE_RANGE  0x40

static long do_fadvise(int fd, long len, int advice)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return -EBADF;
	int kind = o->kind;
	__nonos_ofd_put(o);
	if (kind == K_PIPE_R || kind == K_PIPE_W) return -ESPIPE;
	if (len < 0) return -EINVAL;
	switch (advice) {
	case POSIX_FADV_NORMAL: case POSIX_FADV_RANDOM: case POSIX_FADV_SEQUENTIAL:
	case POSIX_FADV_WILLNEED: case POSIX_FADV_DONTNEED: case POSIX_FADV_NOREUSE:
		return 0;
	}
	return -EINVAL;
}

#define FALLOC_KNOWN (FALLOC_FL_KEEP_SIZE | FALLOC_FL_PUNCH_HOLE | FALLOC_FL_NO_HIDE_STALE \
		| FALLOC_FL_COLLAPSE_RANGE | FALLOC_FL_ZERO_RANGE | FALLOC_FL_INSERT_RANGE \
		| FALLOC_FL_UNSHARE_RANGE)

static long mode_refused(int mode)
{
	if (mode & ~FALLOC_KNOWN) return -EOPNOTSUPP;
	if ((mode & FALLOC_FL_PUNCH_HOLE) && (mode & FALLOC_FL_ZERO_RANGE)) return -EOPNOTSUPP;
	if ((mode & FALLOC_FL_PUNCH_HOLE) && !(mode & FALLOC_FL_KEEP_SIZE)) return -EOPNOTSUPP;
	if ((mode & FALLOC_FL_COLLAPSE_RANGE) && (mode & ~FALLOC_FL_COLLAPSE_RANGE)) return -EINVAL;
	if ((mode & FALLOC_FL_INSERT_RANGE) && (mode & ~FALLOC_FL_INSERT_RANGE)) return -EINVAL;
	return 0;
}

static long grow_to(int fd, struct nonos_ofd *o, long end)
{
	struct kstat k;
	int h;
	LOCK(o->pos_lock);
	long rc = __nonos_fstatat(fd, "", &k, AT_EMPTY_PATH);
	if (!rc && k.st_size < end)
		rc = __nonos_file_syscall(SYS_ftruncate, fd, end, 0, 0, 0, 0, &h);
	UNLOCK(o->pos_lock);
	return rc;
}

static long do_fallocate(int fd, int mode, long off, long len)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return -EBADF;
	long rc = off < 0 || len <= 0 ? -EINVAL : mode_refused(mode);
	if (!rc && (ofd_flags(o) & O_ACCMODE) == O_RDONLY) rc = -EBADF;
	if (!rc && (o->kind == K_PIPE_R || o->kind == K_PIPE_W)) rc = -ESPIPE;
	if (!rc && o->kind == K_DIR) rc = -EISDIR;
	if (!rc && o->kind != K_FILE) rc = -ENODEV;
	if (!rc && off > LONG_MAX - len) rc = -EFBIG;
	if (!rc && mode) rc = -EOPNOTSUPP;
	if (!rc) rc = grow_to(fd, o, off + len);
	__nonos_ofd_put(o);
	return rc;
}

hidden long __nonos_hint_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)e; (void)f;
	*handled = 1;
	switch (n) {
#ifdef SYS_fadvise64
	case SYS_fadvise64: return do_fadvise(a, c, d);
#endif
	case SYS_fallocate: return do_fallocate(a, b, c, d);
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
