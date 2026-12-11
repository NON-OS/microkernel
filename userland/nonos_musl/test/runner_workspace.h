/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

#ifdef RUNNER_ROOT_WORKSPACE
#include <limits.h>

static char root_workspace[] = RUNNER_ROOT_WORKSPACE;

static void remove_root_workspace(void)
{
	(void)rmdir(root_workspace);
}

/* libc++ filesystem tests need a parent directory distinct from their own.
 * Keep an explicit working directory, including one on a disk-backed volume. */
static int prepare_root_workspace(void)
{
	char cwd[PATH_MAX];
	if (!getcwd(cwd, sizeof cwd)) return -1;
	if (strcmp(cwd, "/")) return 0;
	if (!mkdtemp(root_workspace)) return -1;
	if (atexit(remove_root_workspace)) {
		remove_root_workspace();
		errno = ENOMEM;
		return -1;
	}
	return chdir(root_workspace);
}
#endif
