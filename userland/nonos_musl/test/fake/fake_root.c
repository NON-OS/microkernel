/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * MkCapCheck of IPC and MkFileRoot for crt_tests (fake_root.h), as
 * src/syscall/microkernel/process/file_root.rs answers the second: the root
 * length with the root written, 0 for an unrooted process, EPERM for a pid
 * other than the own, ERANGE for a root longer than the buffer.
 */
#include <errno.h>
#include <stdint.h>
#include <string.h>
#include "fake.h"
#include "fake_root.h"

#define CAP_IPC (1L << 3)

int fake_ipc;
const char *fake_root_path;
long fake_root_answer, fake_root_asks;

static long file_root(long pid, char *buf, long len)
{
	fake_root_asks++;
	if (pid != (long)__nonos_pid) return -EPERM;
	if (!fake_root_path) return fake_root_answer;
	long n = (long)strlen(fake_root_path);
	memcpy(buf, fake_root_path, n < len ? n : len);
	if (fake_root_answer) return fake_root_answer;
	return n > len ? -ERANGE : n;
}

int fake_kernel_hook(long n, long a, long b, long c, long *r)
{
	if (n == MK_CAP_CHECK && b == CAP_IPC) {
		*r = a == (long)__nonos_pid && fake_ipc;
		return 1;
	}
	if (n != MK_FILE_ROOT) return 0;
	*r = file_root(a, (char *)b, c);
	return 1;
}
