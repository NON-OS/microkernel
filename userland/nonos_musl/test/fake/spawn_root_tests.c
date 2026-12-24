/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The root a tool form child is asked at (spawn_root.c), for the table of
 * tests.c: NONOS_FILE_ROOT in the environment of the child names it, made
 * absolute against the working directory of this process, from envp or,
 * with none given, from this process environment; with no such variable,
 * or one whose name only starts the same, it is the working directory of
 * the child. One that does not resolve is the answer, with no request.
 * The kernel side is tool_form_fake.c; each start goes into child/0.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "tool_form_fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

extern char **environ;

/* The root of a start with envp, which the kernel refuses EINVAL. */
static int asked(char *const envp[], const char *want)
{
	int rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, envp);
	size_t n = strlen(want);
	CHECK(rc == EINVAL && k.spawns == 1, "a rooted start: %d after %ld requests", rc, k.spawns);
	CHECK(k.manifest_len == n && !memcmp(k.manifest, want, n), "the root sent is \"%.*s\", not %s",
	      (int)k.manifest_len, k.manifest, want);
	return 0;
}

int spawn_root_named(void)
{
	char *named[] = { "A=1", "NONOS_FILE_ROOT=/run/child/0/u", 0 };
	char *relative[] = { "NONOS_FILE_ROOT=child/0/../0/./w", 0 };
	char *near[] = { "NONOS_FILE_ROOTX=/run/child/9", 0 };
	if (asked(named, "/run/child/0/u")) return 1;
	if (asked(relative, "/run/child/0/w")) return 1;
	return asked(near, "/run/child/0");
}

/* A null envp is the environment of this process, as for the start blob. */
int spawn_root_environ(void)
{
	char **was = environ;
	char *mine[] = { "NONOS_FILE_ROOT=/run/child/0/e", 0 };
	environ = mine;
	int bad = asked(0, "/run/child/0/e");
	environ = was;
	return bad;
}

int spawn_root_unresolved(void)
{
	char *empty[] = { "NONOS_FILE_ROOT=", 0 };
	int rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, 0, empty);
	CHECK(rc == ENOENT && !k.spawns, "an empty NONOS_FILE_ROOT: %d, %ld requests", rc, k.spawns);
	return 0;
}
