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

#include <stdint.h>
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

/* spawn_form.c: the program at base (no ".elf") asked of MkProcSpawn in its
 * form, with root the working directory of the child and the start blob;
 * the pid, or the negative errno posix_spawn returns. *routes reads 0 when
 * a kernel without the stdio routes took the signed form without them. */
long __nonos_spawn_send(const char *base, const char *root, uint32_t *routes, const char *blob, size_t blen);

/* start_blob.c: the start blob of a child, in *blob from malloc for the
 * caller to free, its length in *len; 0, or E2BIG past a bound of the
 * kernel or ENOMEM with nothing to free. */
int __nonos_start_blob(char **blob, size_t *len, const char *cwd, char *const argv[], char *const envp[]);

/* spawn_root.c: the root a tool form child is asked at, for envp, or this
 * process environment when it is null; 0 or the errno posix_spawn returns. */
int __nonos_spawn_root(const char *cwd, char *const envp[], char root[]);

/* wait4's part: copy or drop a child's output (1 if this child's is drained
 * here), and forget a reaped child. */
int __nonos_spawn_pump(int pid);
void __nonos_spawn_reaped(int pid);

#endif
