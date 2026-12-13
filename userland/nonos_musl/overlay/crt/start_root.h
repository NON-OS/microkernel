/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The start rule for a header that names no cwd=: a process that holds IPC
 * asks MkFileRoot (abi/syscalls.toml desc.MFRT) of its own pid and starts in
 * the root it answers, the root the file service holds it to. A process
 * without IPC never asks, since the call needs IPC. No root, any error, or a
 * root that does not fit leaves the start as before: no directory, so /.
 * Included by crt1.c alone, after the pid is known.
 */

#define CAP_IPC (1UL << 3)

static void start_root(void)
{
	char root[sizeof __nonos_start_cwd];
	if (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_IPC, 0, 0, 0, 0) != 1) return;
	long n = __nonos_trap(MK_FILE_ROOT, __nonos_pid, (long)root, sizeof root - 1, 0, 0, 0);
	if (n <= 0 || n > (long)sizeof root - 1 || root[0] != '/') return;
	root[n] = 0;
	memcpy(__nonos_start_cwd, root, n + 1);
}
