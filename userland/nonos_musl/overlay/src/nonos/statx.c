/*
 * statx(2), answered from the same file service lookup fstatat uses
 * (fd.c __nonos_fstatat). Flags are checked as Linux checks them: an
 * unknown flag, both sync kinds at once or the reserved mask bit is EINVAL,
 * and a null buffer is EFAULT. A null path is EFAULT unless AT_EMPTY_PATH
 * names the descriptor itself. stx_mask names type, mode, links, owner,
 * inode, size and blocks for every object, and access, modification and
 * change times for a regular file. The store keeps no change time: the one
 * given is the modification, as fstat gives it (fd.c fill_kstat). It differs
 * from Linux after chmod, which leaves it as it was, and after utimensat,
 * which moves it with the modification. Linux names STATX_CTIME on every
 * filesystem, and a reader that requires it, as Zig std does for a file it
 * stats, takes the answer.
 * No birth time is read from the store reply, so none is in the mask.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/sysmacros.h>
#include "kstat.h"
#include "nonos.h"
#include "fd.h"

#ifndef AT_NO_AUTOMOUNT
#define AT_NO_AUTOMOUNT 0x800
#endif
#ifndef AT_STATX_FORCE_SYNC
#define AT_STATX_FORCE_SYNC 0x2000
#endif
#ifndef AT_STATX_DONT_SYNC
#define AT_STATX_DONT_SYNC 0x4000
#endif
#ifndef STATX__RESERVED
#define STATX__RESERVED 0x80000000U
#endif

#define SYNC_KINDS (AT_STATX_FORCE_SYNC | AT_STATX_DONT_SYNC)
#define KNOWN_FLAGS (AT_SYMLINK_NOFOLLOW | AT_NO_AUTOMOUNT | AT_EMPTY_PATH | SYNC_KINDS)
#define ALWAYS (STATX_TYPE | STATX_MODE | STATX_NLINK | STATX_UID | STATX_GID \
		| STATX_INO | STATX_SIZE | STATX_BLOCKS)
#define FILE_TIMES (STATX_ATIME | STATX_MTIME | STATX_CTIME)

static void stx_time(struct statx_timestamp *t, long sec, long nsec)
{
	t->tv_sec = sec;
	t->tv_nsec = (unsigned)nsec;
}

static void fill(struct statx *x, const struct kstat *k)
{
	memset(x, 0, sizeof *x);
	x->stx_mask = ALWAYS | (S_ISREG(k->st_mode) ? FILE_TIMES : 0);
	x->stx_blksize = k->st_blksize;
	x->stx_nlink = k->st_nlink;
	x->stx_uid = k->st_uid;
	x->stx_gid = k->st_gid;
	x->stx_mode = (unsigned short)k->st_mode;
	x->stx_ino = k->st_ino;
	x->stx_size = k->st_size;
	x->stx_blocks = k->st_blocks;
	stx_time(&x->stx_atime, k->st_atime_sec, k->st_atime_nsec);
	stx_time(&x->stx_mtime, k->st_mtime_sec, k->st_mtime_nsec);
	stx_time(&x->stx_ctime, k->st_ctime_sec, k->st_ctime_nsec);
	x->stx_rdev_major = major(k->st_rdev);
	x->stx_rdev_minor = minor(k->st_rdev);
	x->stx_dev_major = major(k->st_dev);
	x->stx_dev_minor = minor(k->st_dev);
}

hidden long __nonos_statx(int dirfd, const char *path, int flags, unsigned mask, struct statx *out)
{
	struct kstat k;
	if (flags & ~KNOWN_FLAGS) return -EINVAL;
	if ((flags & SYNC_KINDS) == SYNC_KINDS) return -EINVAL;
	if (mask & STATX__RESERVED) return -EINVAL;
	if (!out) return -EFAULT;
	if (!path) {
		if (!(flags & AT_EMPTY_PATH)) return -EFAULT;
		path = "";
	}
	long rc = __nonos_fstatat(dirfd, path, &k, flags & (AT_EMPTY_PATH | AT_SYMLINK_NOFOLLOW));
	if (rc) return rc;
	fill(out, &k);
	return 0;
}
