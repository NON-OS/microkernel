/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The start blob posix_spawn hands a child (spawn.c): the nonos-start/1
 * header with the working directory and the environment of the child, a
 * lone \001, then its arguments, NUL-separated, as crt1.c and nonos-std read
 * it. A blob past a bound of the kernel is E2BIG here with no request made,
 * the answer cargo reads as its cue to pass its arguments in a file: the
 * blob at ARGV_BYTES_MAX and its words at ARGV_WORDS_MAX less the two hwcap
 * words set_argv adds (argv_bound.rs, start_header.rs), the environment at
 * ENV_VARS_MAX and ENV_BYTES_MAX (start_env.rs). The buffer is taken from
 * the heap, not the stack: a musl thread has 128 KiB of stack by default
 * and START_MAX is a quarter of it.
 */
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include "nonos.h"
#include "spawn_nonos.h"

/* The bounds of the kernel, held equal by scripts/check_argv_bound.py. */
#define START_MAX 32768
#define WORDS_MAX 1024
#define HWCAP_COUNT 2
#define ENV_VARS_MAX 256
#define ENV_BYTES_MAX 16384

static int put_word(char *blob, size_t *at, const char *a, const char *b)
{
	size_t la = strlen(a), lb = b ? strlen(b) : 0;
	if (la > START_MAX || lb > START_MAX || *at + la + lb + 1 > START_MAX) return E2BIG;
	memcpy(blob + *at, a, la);
	if (b) memcpy(blob + *at + la, b, lb);
	*at += la + lb;
	blob[(*at)++] = 0;
	return 0;
}

/* The count of v, and in *bytes those of its words with a NUL each. */
static size_t count(char *const v[], size_t *bytes)
{
	size_t n = 0;
	for (*bytes = 0; v && v[n]; n++) *bytes += strlen(v[n]) + 1;
	return n;
}

/* E2BIG when the words or the environment pass a bound, before any is copied:
 * the magic, cwd and end words, one for each variable and argument. */
static int fits(char *const argv[], char *const envp[])
{
	size_t eb, ab, envc = count(envp, &eb), argc = count(argv, &ab);
	if (envc > ENV_VARS_MAX || eb > ENV_BYTES_MAX) return E2BIG;
	return 3 + envc + argc + HWCAP_COUNT > WORDS_MAX ? E2BIG : 0;
}

static int fill(char *blob, size_t *len, const char *cwd, char *const argv[], char *const envp[])
{
	size_t at = 0;
	int rc;
	if ((rc = put_word(blob, &at, "\001nonos-start/1", 0))) return rc;
	if ((rc = put_word(blob, &at, "cwd=", cwd))) return rc;
	for (char *const *e = envp; e && *e; e++)
		if ((rc = put_word(blob, &at, "env=", *e))) return rc;
	if ((rc = put_word(blob, &at, "\001", 0))) return rc;
	for (char *const *v = argv; v && *v; v++)
		if ((rc = put_word(blob, &at, *v, 0))) return rc;
	/* No NUL after the last word, as the blobs of the kernel are built. */
	*len = at - 1;
	return 0;
}

hidden int __nonos_start_blob(char **blob, size_t *len, const char *cwd, char *const argv[], char *const envp[])
{
	int rc = fits(argv, envp);
	if (rc) return rc;
	char *b = malloc(START_MAX);
	if (!b) return ENOMEM;
	rc = fill(b, len, cwd, argv, envp);
	if (rc) { free(b); return rc; }
	*blob = b;
	return 0;
}
