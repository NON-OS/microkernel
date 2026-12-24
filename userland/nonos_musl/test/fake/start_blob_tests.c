/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The start blob of posix_spawn (start_blob.c), for the table of tests.c:
 * an environment of 15 KiB, past the 2 KiB the kernel took before its
 * bound grew and inside ENV_BYTES_MAX, goes in one request whole; one past
 * ENV_BYTES_MAX or ENV_VARS_MAX, a word past ARGV_WORDS_MAX less the hwcap
 * words, or a blob past START_MAX, is E2BIG with no request, as the kernel
 * would answer it. The kernel side is tool_form_fake.c, which answers the
 * one request EINVAL.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "tool_form_fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

#define VALUE 1000
#define MANY 1100

static char vars[17][VALUE + 8], names[300][16];
static char *args[MANY];

/* n variables of VALUE bytes each, V00= to Vnn=. */
static char **big_env(int n, char *envp[])
{
	for (int i = 0; i < n; i++) {
		snprintf(vars[i], sizeof vars[i], "V%02d=", i);
		memset(vars[i] + 4, 'a' + i, VALUE);
		vars[i][4 + VALUE] = 0;
		envp[i] = vars[i];
	}
	envp[n] = 0;
	return envp;
}

int start_blob_large(void)
{
	char *envp[18];
	int rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, big_env(15, envp));
	CHECK(rc == EINVAL && k.spawns == 1, "a 15 KiB environment: %d after %ld requests", rc, k.spawns);
	CHECK(k.args_len > 15 * (VALUE + 5), "the blob sent is %u bytes", k.args_len);
	return 0;
}

int start_blob_past(void)
{
	static char big[40000];
	memcpy(big, "BIG=", 4);
	memset(big + 4, 'b', sizeof big - 5);
	char *envp[] = { big, 0 }, *one[18];
	int rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, envp);
	CHECK(rc == E2BIG && !k.spawns, "a blob past START_MAX: %d after %ld requests", rc, k.spawns);
	rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, big_env(17, one));
	CHECK(rc == E2BIG && !k.spawns, "17 KiB of environment: %d after %ld requests", rc, k.spawns);
	char *none[] = { 0 }, *argv[] = { "cc", big + 4, 0 };
	rc = tool_run_argv(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, none, argv);
	CHECK(rc == E2BIG && !k.spawns, "an argument past START_MAX: %d after %ld requests", rc, k.spawns);
	return 0;
}

int start_blob_vars(void)
{
	char *envp[302];
	for (int i = 0; i < 300; i++) snprintf(names[i], sizeof names[i], "V%03d=1", i), envp[i] = names[i];
	envp[256] = 0;
	int rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, envp);
	CHECK(rc == EINVAL && k.spawns == 1, "256 variables: %d after %ld requests", rc, k.spawns);
	envp[256] = names[256], envp[257] = 0;
	rc = tool_run_env(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, envp);
	CHECK(rc == E2BIG && !k.spawns, "257 variables: %d after %ld requests", rc, k.spawns);
	return 0;
}

/* The magic, cwd and end words and two hwcap words beside the arguments:
 * 1019 arguments fit 1024 words, 1020 are E2BIG. */
int start_blob_words(void)
{
	char *envp[] = { 0 };
	for (int i = 0; i < MANY; i++) args[i] = "a";
	args[1019] = 0;
	int rc = tool_run_argv(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, envp, args);
	CHECK(rc == EINVAL && k.spawns == 1, "1019 arguments: %d after %ld requests", rc, k.spawns);
	args[1019] = "a", args[1020] = 0;
	rc = tool_run_argv(CC, CEILING | SPAWN_BIT, -ERANGE, -EINVAL, envp, args);
	CHECK(rc == E2BIG && !k.spawns, "1020 arguments: %d after %ld requests", rc, k.spawns);
	return 0;
}
