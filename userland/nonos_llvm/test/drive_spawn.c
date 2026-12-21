/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * cc_test_drive of the Linux reference (test/host.sh): the clang of the
 * build machine (CC_TEST_CLANG, else clang on PATH) as a child, with the
 * same words cc-test gives the carried clang on NONOS.
 */
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>

#include "cc.h"

extern char **environ;

int cc_test_drive(const char *clang, int argc, const char *const *args, char *why, size_t len)
{
	static const char *argv[514];
	const char *host = getenv("CC_TEST_CLANG");
	(void)clang;
	if (argc > 512) return snprintf(why, len, "too many words"), CC_FAIL;
	argv[0] = host ? host : "clang";
	memcpy(argv + 1, args, (size_t)argc * sizeof *args);
	argv[argc + 1] = 0;
	/* posix_spawnp takes the words as char *const[], and writes none. */
	const char *const *words = argv;
	char *const *v;
	memcpy(&v, &words, sizeof v);
	pid_t pid;
	int status = 0, rc = posix_spawnp(&pid, argv[0], 0, 0, v, environ);
	if (rc) return snprintf(why, len, "posix_spawnp %s: %s", argv[0], strerror(rc)), CC_FAIL;
	if (waitpid(pid, &status, 0) != pid || !WIFEXITED(status) || WEXITSTATUS(status))
		return snprintf(why, len, "%s ended with status %d", argv[0], status), CC_FAIL;
	return CC_PASS;
}
