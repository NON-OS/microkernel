/*
 * mmap of a file, MAP_PRIVATE. NONOS maps no file, so the library maps
 * anonymous memory (map.c) and reads the file into it with pread. POSIX
 * leaves unspecified whether a private mapping sees writes to the file
 * made after the call, so a copy taken at the call is one such mapping,
 * and writes to it never reach the file, as a private mapping. Bytes past
 * the end of the file read zero. MAP_SHARED stays ENODEV: a shared
 * mapping must see later writes to the file (LMDB reads through one and
 * writes with pwrite), which a copy would not. Execute stays ENODEV too:
 * the pages are written, and a written page never runs on NONOS.
 * /dev/zero maps as anonymous memory, shared or not: nothing forks on
 * NONOS, so no other process could share it.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"

hidden long __nonos_mmap(uintptr_t, size_t, int, int, int, long);
hidden long __nonos_munmap(uintptr_t, size_t);
hidden long __nonos_mprotect(uintptr_t, size_t, int);

enum { FILE_COPY, ZEROES };

/* What fd maps as, or the errno of Linux, in its order: EBADF, EACCES
 * for one not open for reading, ENODEV for a kind no mmap reaches. */
static long mappable(int fd)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return -EBADF;
	long rc = FILE_COPY;
	if ((ofd_flags(o) & O_ACCMODE) == O_WRONLY) rc = -EACCES;
	else if (o->kind == K_NULL && o->handle == NONOS_DEV_ZERO_MINOR) rc = ZEROES;
	else if (o->kind != K_FILE) rc = -ENODEV;
	__nonos_ofd_put(o);
	return rc;
}

static long fill(uintptr_t p, size_t span, int fd, long off)
{
	int handled;
	for (size_t at = 0; at < span;) {
		long n = __nonos_file_syscall(SYS_pread64, fd, p + at, span - at, off + at, 0, 0, &handled);
		if (n == -EINTR) continue;
		if (n < 0) return n;
		if (!n) break;   /* the end of the file: the rest stays zero */
		at += n;
	}
	return 0;
}

hidden long __nonos_mmap_file(uintptr_t addr, size_t len, int prot, int flags, int fd, long off)
{
	if (off < 0 || (off & 4095)) return -EINVAL;
	long rc = mappable(fd);
	if (rc < 0) return rc;
	if (rc == ZEROES) return __nonos_mmap(addr, len, prot, flags | MAP_ANONYMOUS, -1, 0);
	if ((flags & MAP_TYPE) != MAP_PRIVATE || (prot & PROT_EXEC)) return -ENODEV;
	size_t span = (len + 4095) & ~(size_t)4095;
	if (!span) return -ENOMEM;
	if (span > (size_t)(LONG_MAX - off)) return -EOVERFLOW;
	long p = __nonos_mmap(addr, len, prot | PROT_WRITE, flags | MAP_ANONYMOUS, -1, 0);
	if (p < 0 && p > -4096) return p;
	rc = fill(p, span, fd, off);
	if (!rc && !(prot & PROT_WRITE)) rc = __nonos_mprotect(p, span, prot);
	if (!rc) return p;
	__nonos_munmap(p, span);
	return rc;
}
