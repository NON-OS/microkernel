/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * __map_file of musl maps a file shared and read-only, which the library
 * refuses (map_file.c): a shared mapping must see later writes. Its users
 * (the time zone, the locale and message catalogs) read the bytes once,
 * so a copy of the whole file taken at the call serves them. A copy costs
 * memory where a shared mapping did not, hence the bound. The store holds
 * too few entries for one per zone, so a zone comes from the pack the seal
 * writes (zone_pack.c), and a file only for a name the pack lacks, so a
 * file made later under /usr/share/zoneinfo does not stand in for a zone
 * of an intact pack. The store lets any process write the pack,
 * /etc/localtime and the other directories musl looks in, so this keeps
 * the order, not the zone: what keeps a written zone from sending musl
 * outside it is the check of tzif_sound.c.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "map_whole.h"

#define MAX_COPY (16UL << 20)

static const char zone_dir[] = "/usr/share/zoneinfo/";

static int failed(long r) { return r < 0 && r > -4096; }

hidden long __nonos_map_copy(long fd, uint64_t off, uint64_t len, size_t *size)
{
	if (len > MAX_COPY) return -EFBIG;
	long p = __nonos_syscall(SYS_mmap, 0, (long)len, PROT_READ | PROT_WRITE,
	                         MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
	if (failed(p)) return p;
	for (uint64_t got = 0; got < len;) {
		long n = __nonos_syscall(SYS_pread64, fd, p + (long)got, (long)(len - got), (long)(off + got), 0, 0);
		if (n == -EINTR) continue;
		if (n <= 0) {
			__nonos_syscall(SYS_munmap, p, (long)len, 0, 0, 0, 0);
			return n < 0 ? n : -EIO;
		}
		got += (uint64_t)n;
	}
	long r = __nonos_syscall(SYS_mprotect, p, (long)len, PROT_READ, 0, 0, 0);
	if (failed(r)) {
		__nonos_syscall(SYS_munmap, p, (long)len, 0, 0, 0, 0);
		return r;
	}
	*size = (size_t)len;
	return p;
}

hidden long __nonos_map_whole(const char *path, size_t *size)
{
	if (!strncmp(path, zone_dir, sizeof zone_dir - 1)) {
		long r = __nonos_zone_from_pack(path + sizeof zone_dir - 1, size);
		if (r != -ENOENT) return r;
	}
	long fd = __nonos_syscall(SYS_openat, AT_FDCWD, (long)path, O_RDONLY | O_CLOEXEC | O_NONBLOCK, 0, 0, 0);
	if (failed(fd)) return fd;
	struct stat st;
	long r = __nonos_syscall(SYS_fstat, fd, (long)&st, 0, 0, 0, 0);
	if (!failed(r)) r = __nonos_map_copy(fd, 0, (uint64_t)st.st_size, size);
	__nonos_syscall(SYS_close, fd, 0, 0, 0, 0, 0);
	return r;
}
