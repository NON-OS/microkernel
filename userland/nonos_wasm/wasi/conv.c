/*
 * What the host says, in the terms of WASI: its errno, a file type and its
 * stat as preview 1 lays them out (little-endian, at the offsets the
 * specification gives), and whether a range a module named is its memory.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include <sys/stat.h>

#include "nonos_wasi.h"

int wasi_in_memory(IM3Runtime runtime, void *mem, uint64_t offset, uint64_t len)
{
	uint64_t size = m3_GetMemorySize(runtime);
	return mem && offset <= size && len <= size - offset;
}

uint8_t wasi_filetype(unsigned mode)
{
	switch (mode & S_IFMT) {
	case S_IFREG: return __WASI_FILETYPE_REGULAR_FILE;
	case S_IFDIR: return __WASI_FILETYPE_DIRECTORY;
	case S_IFLNK: return __WASI_FILETYPE_SYMBOLIC_LINK;
	case S_IFCHR: return __WASI_FILETYPE_CHARACTER_DEVICE;
	case S_IFBLK: return __WASI_FILETYPE_BLOCK_DEVICE;
	case S_IFSOCK: return __WASI_FILETYPE_SOCKET_STREAM;
	default: return __WASI_FILETYPE_UNKNOWN;
	}
}

static uint64_t ns(struct timespec t)
{
	return t.tv_sec < 0 ? 0 : (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}

/* The 64-byte filestat: dev, ino, filetype, nlink, size, atim, mtim, ctim. */
void wasi_put_filestat(uint8_t *to, const void *host_stat)
{
	const struct stat *st = host_stat;
	memset(to, 0, 64);
	wasi_put64(to, (uint64_t)st->st_dev);
	wasi_put64(to + 8, (uint64_t)st->st_ino);
	to[16] = wasi_filetype(st->st_mode);
	wasi_put64(to + 24, (uint64_t)st->st_nlink);
	wasi_put64(to + 32, (uint64_t)st->st_size);
	wasi_put64(to + 40, ns(st->st_atim));
	wasi_put64(to + 48, ns(st->st_mtim));
	wasi_put64(to + 56, ns(st->st_ctim));
}

__wasi_errno_t wasi_errno(int e)
{
	static const struct { int host; __wasi_errno_t wasi; } map[] = {
		{ E2BIG, __WASI_ERRNO_2BIG }, { EACCES, __WASI_ERRNO_ACCES },
		{ EADDRINUSE, __WASI_ERRNO_ADDRINUSE }, { EADDRNOTAVAIL, __WASI_ERRNO_ADDRNOTAVAIL },
		{ EAFNOSUPPORT, __WASI_ERRNO_AFNOSUPPORT }, { EAGAIN, __WASI_ERRNO_AGAIN },
		{ EALREADY, __WASI_ERRNO_ALREADY }, { EBADF, __WASI_ERRNO_BADF },
		{ EBUSY, __WASI_ERRNO_BUSY }, { ECONNABORTED, __WASI_ERRNO_CONNABORTED },
		{ ECONNREFUSED, __WASI_ERRNO_CONNREFUSED }, { ECONNRESET, __WASI_ERRNO_CONNRESET },
		{ EDEADLK, __WASI_ERRNO_DEADLK }, { EDQUOT, __WASI_ERRNO_DQUOT },
		{ EEXIST, __WASI_ERRNO_EXIST }, { EFAULT, __WASI_ERRNO_FAULT },
		{ EFBIG, __WASI_ERRNO_FBIG }, { EHOSTUNREACH, __WASI_ERRNO_HOSTUNREACH },
		{ EILSEQ, __WASI_ERRNO_ILSEQ }, { EINPROGRESS, __WASI_ERRNO_INPROGRESS },
		{ EINTR, __WASI_ERRNO_INTR }, { EINVAL, __WASI_ERRNO_INVAL },
		{ EIO, __WASI_ERRNO_IO }, { EISCONN, __WASI_ERRNO_ISCONN },
		{ EISDIR, __WASI_ERRNO_ISDIR }, { ELOOP, __WASI_ERRNO_LOOP },
		{ EMFILE, __WASI_ERRNO_MFILE }, { EMLINK, __WASI_ERRNO_MLINK },
		{ ENAMETOOLONG, __WASI_ERRNO_NAMETOOLONG }, { ENETDOWN, __WASI_ERRNO_NETDOWN },
		{ ENETUNREACH, __WASI_ERRNO_NETUNREACH }, { ENFILE, __WASI_ERRNO_NFILE },
		{ ENOBUFS, __WASI_ERRNO_NOBUFS }, { ENODEV, __WASI_ERRNO_NODEV },
		{ ENOENT, __WASI_ERRNO_NOENT }, { ENOEXEC, __WASI_ERRNO_NOEXEC },
		{ ENOMEM, __WASI_ERRNO_NOMEM }, { ENOSPC, __WASI_ERRNO_NOSPC },
		{ ENOSYS, __WASI_ERRNO_NOSYS }, { ENOTCONN, __WASI_ERRNO_NOTCONN },
		{ ENOTDIR, __WASI_ERRNO_NOTDIR }, { ENOTEMPTY, __WASI_ERRNO_NOTEMPTY },
		{ ENOTSOCK, __WASI_ERRNO_NOTSOCK }, { ENOTSUP, __WASI_ERRNO_NOTSUP },
		{ ENOTTY, __WASI_ERRNO_NOTTY }, { ENXIO, __WASI_ERRNO_NXIO },
		{ EOVERFLOW, __WASI_ERRNO_OVERFLOW }, { EPERM, __WASI_ERRNO_PERM },
		{ EPIPE, __WASI_ERRNO_PIPE }, { ERANGE, __WASI_ERRNO_RANGE },
		{ EROFS, __WASI_ERRNO_ROFS }, { ESPIPE, __WASI_ERRNO_SPIPE },
		{ ESRCH, __WASI_ERRNO_SRCH }, { ETIMEDOUT, __WASI_ERRNO_TIMEDOUT },
		{ ETXTBSY, __WASI_ERRNO_TXTBSY }, { EXDEV, __WASI_ERRNO_XDEV },
	};
	for (size_t i = 0; i < sizeof map / sizeof map[0]; i++)
		if (map[i].host == e)
			return map[i].wasi;
	return __WASI_ERRNO_IO;
}
