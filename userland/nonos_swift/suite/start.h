/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Where a run of swift-embedded-test keeps its files and which case it
 * starts from: `swift-embedded-test` the first, `swift-embedded-test N`
 * case N, `swift-embedded-test resume` the place the last run left
 * (resume of place.h). Included by runner.c after place.h.
 */

static int places(const char *root)
{
	if (strlen(root) > 64) {
		record("swift-embedded-test: SWIFT_EMBEDDED_TEST_ROOT is longer than 64 bytes\n");
		return -1;
	}
	snprintf(at_path, sizeof at_path, "%s/swift-embedded-test.at", root);
	snprintf(done_path, sizeof done_path, "%s/swift-embedded-test.done", root);
	return 0;
}

static long whole(const char *text, long otherwise)
{
	char *end;
	errno = 0;
	long v = text ? strtol(text, &end, 10) : otherwise;
	return text && (errno || end == text || *end || v < 0) ? otherwise : v;
}

static int start(int argc, char **argv, int *first)
{
	if (argc > 1 && !strcmp(argv[1], "resume")) return resume(first);
	long n = argc == 2 ? whole(argv[1], -1) : argc == 1 ? 0 : -1;
	/* N one past the last case runs none and gives the summary: a new
	 * boot starts there once the last case was begun and not ended. */
	if (n < 0 || n > n_cases) {
		record("swift-embedded-test: usage: swift-embedded-test [resume | N], N from 0 to %d\n",
			n_cases);
		return -1;
	}
	/* A new run: the done mark of an earlier one no longer holds. */
	if (unlink(done_path) && errno != ENOENT) {
		record("swift-embedded-test: could not clear %s: %s\n", done_path, strerror(errno));
		return -1;
	}
	return (int)n;
}
