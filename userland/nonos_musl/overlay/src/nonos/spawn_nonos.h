/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * posix_spawn's file actions as spawn.c reads them, in the order they were
 * added: src/process/posix_spawn.c builds this list from musl's.
 */
#ifndef NONOS_SPAWN_H
#define NONOS_SPAWN_H

#include <sys/types.h>

enum { NONOS_SPAWN_CLOSE = 1, NONOS_SPAWN_DUP2, NONOS_SPAWN_OPEN,
       NONOS_SPAWN_CHDIR, NONOS_SPAWN_FCHDIR };

struct nonos_spawn_action {
	int cmd, fd, srcfd, oflag;
	mode_t mode;
	const char *path;
};

/* 0, or the errno posix_spawn returns. search: look a bare name up under
 * /capsules, as posix_spawnp does. */
int __nonos_spawn(pid_t *res, const char *path, int search,
                  const struct nonos_spawn_action *acts, int nacts, int attr_flags,
                  char *const argv[], char *const envp[]);

/* wait4's part: copy or drop a child's output (1 if this child's is drained
 * here), and forget a reaped child. */
int __nonos_spawn_pump(int pid);
void __nonos_spawn_reaped(int pid);

#endif
