/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * memfd_create over the file store, which has no anonymous file: a file of
 * its own under /tmp, unlinked as soon as it is open, which fd.c keeps for
 * whoever holds it as POSIX keeps an unlinked file. The name is only a
 * label, as on Linux. Seals and huge pages (MFD_ALLOW_SEALING,
 * MFD_HUGETLB and the like) are refused with EINVAL: the store has neither.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"

/* The call of fd.c, which answers the file calls made here. */
static long file_call(long n, long a, long b, long c, long d)
{
	int handled;
	long r = __nonos_file_syscall(n, a, b, c, d, 0, 0, &handled);
	return handled ? r : -ENOSYS;
}

/* The longest name Linux takes (MFD_NAME_MAX_LEN). */
#define NAME_MAX_LEN 249
/* Tries at a free name before EEXIST is the answer. */
#define TRIES 16

hidden long __nonos_memfd_create(const char *name, unsigned flags)
{
	static unsigned made;
	if (!name) return -EFAULT;
	if (strnlen(name, NAME_MAX_LEN + 1) > NAME_MAX_LEN) return -EINVAL;
	if (flags & ~MFD_CLOEXEC) return -EINVAL;
	int how = O_RDWR | O_CREAT | O_EXCL | O_NOFOLLOW | (flags & MFD_CLOEXEC ? O_CLOEXEC : 0);
	char path[64];
	long fd = -EEXIST;
	for (int i = 0; i < TRIES && fd == -EEXIST; i++) {
		unsigned n = __atomic_add_fetch(&made, 1, __ATOMIC_RELAXED);
		snprintf(path, sizeof path, "/tmp/.nonos-memfd.%u.%u", __nonos_pid, n);
		fd = file_call(SYS_openat, AT_FDCWD, (long)path, how, 0600);
	}
	if (fd < 0) return fd;
	long r = file_call(SYS_unlinkat, AT_FDCWD, (long)path, 0, 0);
	if (r < 0) {
		file_call(SYS_close, fd, 0, 0, 0);
		return r;
	}
	return fd;
}
