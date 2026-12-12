/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Where a run starts, from the arguments: `resume`, a case number N, or
 * none for the first case, and where its files go. Included by runner.c
 * after place.h and records.h.
 */
/* The work directory and the place files under ROOT, or -1 with the
 * reason recorded for a ROOT their buffers do not hold. */
static int places(const char *root, char *work, size_t size)
{
	if (strlen(root) > 64) {
		record("haskell-test: HASKELL_TEST_ROOT is longer than 64 bytes\n");
		return -1;
	}
	snprintf(work, size, "%s/haskell-test", root);
	snprintf(at_path, sizeof at_path, "%s/haskell-test.at", root);
	snprintf(done_path, sizeof done_path, "%s/haskell-test.done", root);
	return 0;
}

static long whole(const char *text, long otherwise)
{
	char *end;
	errno = 0;
	long v = text ? strtol(text, &end, 10) : otherwise;
	return text && (errno || end == text || *end || v < 0) ? otherwise : v;
}

/* The case to start from, or -1 with the reason recorded. */
static int start(int argc, char **argv, int *first)
{
	if (argc > 1 && !strcmp(argv[1], "resume")) return resume(first);
	long n = argc == 2 ? whole(argv[1], -1) : argc == 1 ? 0 : -1;
	/* N one past the last case runs none and gives the summary: a new
	 * boot starts there once the last case was begun and not ended. */
	if (n < 0 || n > n_cases) {
		record("haskell-test: usage: haskell-test [resume | N], N from 0 to %d\n", n_cases);
		return -1;
	}
	/* A new run: the done mark of an earlier one no longer holds. */
	if (unlink(done_path) && errno != ENOENT) {
		record("haskell-test: could not clear %s: %s\n", done_path, strerror(errno));
		return -1;
	}
	return (int)n;
}
