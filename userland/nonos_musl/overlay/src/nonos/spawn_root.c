/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The root a child in the tool form is asked at (spawn_form.c):
 * NONOS_FILE_ROOT as the child will see it, made absolute against the
 * working directory of this process, else the working directory of the
 * child. Rust std on NONOS takes the same order
 * (toolchain/nonos-std/sys/process/nonos/program.rs file_root), so a
 * runner that roots a child above its working directory, as rustc-test
 * roots a build script at the unit directory that holds both its sources
 * and its OUT_DIR, is asked at that root whichever library starts it.
 *
 * This only names the root: the kernel holds it strictly below the child
 * tree of the run (src/security/local_build/child_root.rs) and answers
 * EINVAL for one outside. The first NONOS_FILE_ROOT is the one getenv in
 * the child reads; the kernel refuses a name given twice. One that does
 * not resolve, an empty one among them, is the answer, so the child is
 * never asked at a root other than the one named.
 */
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include "nonos.h"
#include "fd.h"
#include "spawn_nonos.h"

#define FILE_ROOT_VAR "NONOS_FILE_ROOT="

extern char **__environ;

hidden int __nonos_spawn_root(const char *cwd, char *const envp[], char root[NONOS_PATH_MAX + 1])
{
	for (char *const *e = envp ? envp : __environ; e && *e; e++) {
		if (strncmp(*e, FILE_ROOT_VAR, sizeof FILE_ROOT_VAR - 1)) continue;
		int rc = __nonos_resolve(AT_FDCWD, *e + sizeof FILE_ROOT_VAR - 1, root);
		return rc ? -rc : 0;
	}
	if (strlen(cwd) > NONOS_PATH_MAX) return ENAMETOOLONG;
	strcpy(root, cwd);
	return 0;
}
