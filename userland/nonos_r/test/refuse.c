/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Every start refused, as on NONOS for r-test, which holds no
 * ProcessSpawn: posix_spawn and posix_spawnp answer ENOTSUP for a start
 * into its own process group or session and EPERM for any other, in that
 * order (the C library of NONOS,
 * userland/nonos_musl/overlay/src/nonos/spawn.c), and fork ENOSYS
 * (overlay/src/nonos/sys.c). Linked by test/port.sh ahead of the
 * stock musl, so popen and system of that musl, which start by
 * posix_spawn, are refused too.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <spawn.h>
#include <unistd.h>

int posix_spawn(pid_t *restrict pid, const char *restrict path, const posix_spawn_file_actions_t *fa,
	const posix_spawnattr_t *restrict attr, char *const argv[restrict], char *const envp[restrict])
{
	short flags = 0;
	(void)pid, (void)path, (void)fa, (void)argv, (void)envp;
	if (attr) posix_spawnattr_getflags(attr, &flags);
	return flags & (POSIX_SPAWN_SETPGROUP | POSIX_SPAWN_SETSID) ? ENOTSUP : EPERM;
}

int posix_spawnp(pid_t *restrict pid, const char *restrict file, const posix_spawn_file_actions_t *fa,
	const posix_spawnattr_t *restrict attr, char *const argv[restrict], char *const envp[restrict])
{
	return posix_spawn(pid, file, fa, attr, argv, envp);
}

pid_t fork(void)
{
	errno = ENOSYS;
	return -1;
}
