/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * posix_spawn and posix_spawnp on NONOS: musl's file-action list handed to
 * src/nonos/spawn.c, which starts the program with MkProcSpawn. There is no
 * clone and exec to run them in a child: they are read as what they make of
 * the child's three streams (spawn.c says how).
 */
#include <spawn.h>
#include <stdlib.h>
#include <errno.h>
#include <unistd.h>
#include "fdop.h"
#include "../nonos/spawn_nonos.h"
#include "../nonos/threads.h"

static int spawnx(pid_t *restrict res, const char *restrict path, int search,
                  const posix_spawn_file_actions_t *fa,
                  const posix_spawnattr_t *restrict attr,
                  char *const argv[restrict], char *const envp[restrict])
{
	struct nonos_spawn_action *acts = 0;
	int n = 0, rc;
	struct fdop *op = fa ? fa->__actions : 0;
	if (op) {
		/* The list is newest first: walk to the oldest, then back. */
		int count = 1;
		while (op->next) { op = op->next; count++; }
		acts = malloc(count * sizeof *acts);
		if (!acts) return ENOMEM;
		for (; op; op = op->prev, n++) {
			acts[n].cmd = op->cmd == FDOP_CLOSE ? NONOS_SPAWN_CLOSE
			            : op->cmd == FDOP_DUP2 ? NONOS_SPAWN_DUP2
			            : op->cmd == FDOP_OPEN ? NONOS_SPAWN_OPEN
			            : op->cmd == FDOP_CHDIR ? NONOS_SPAWN_CHDIR
			            : NONOS_SPAWN_FCHDIR;
			acts[n].fd = op->fd;
			acts[n].srcfd = op->srcfd;
			acts[n].oflag = op->oflag;
			acts[n].mode = op->mode;
			acts[n].path = op->path;
		}
	}
	/* A library entry of its own: a signal from another thread waits until
	 * it returns (src/nonos/sig_taken.h). */
	__nonos_enter();
	rc = __nonos_spawn(res, path, search, acts, n, attr ? attr->__flags : 0, argv, envp);
	__nonos_leave();
	free(acts);
	return rc;
}

int posix_spawn(pid_t *restrict res, const char *restrict path,
	const posix_spawn_file_actions_t *fa,
	const posix_spawnattr_t *restrict attr,
	char *const argv[restrict], char *const envp[restrict])
{
	return spawnx(res, path, 0, fa, attr, argv, envp);
}

int posix_spawnp(pid_t *restrict res, const char *restrict file,
	const posix_spawn_file_actions_t *fa,
	const posix_spawnattr_t *restrict attr,
	char *const argv[restrict], char *const envp[restrict])
{
	return spawnx(res, file, 1, fa, attr, argv, envp);
}
