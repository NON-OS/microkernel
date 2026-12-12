/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The place of the run, kept in a file so a later `perl-test resume` goes
 * on from it: the index of a case, its state (r running, n next, d done)
 * and the counts so far. Included by runner.c after its records and cases.
 */
enum { C_PASS, C_FAIL, C_CRASH, C_SKIP };
static int counts[4];
static int at_fd = -1;
static char at_path[96], done_path[96];

/* The seconds of the monotonic clock, or -1 where it does not answer. */
static long now(void)
{
	struct timespec ts;
	return clock_gettime(CLOCK_MONOTONIC, &ts) ? -1 : ts.tv_sec;
}

/* Every mark has the same width, so one write at the start replaces the
 * last in place. */
static void mark(int i, char state)
{
	char b[64];
	int n = snprintf(b, sizeof b, "%6d %c %6d %6d %6d %6d\n", i, state,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], counts[C_SKIP]);
	ssize_t w = at_fd < 0 || lseek(at_fd, 0, SEEK_SET) ? -1 : write(at_fd, b, (size_t)n);
	if (w != n) record("MARK %d %c not written: %s\n", i, state, w < 0 ? strerror(errno) : "short write");
}

/* Where the last run left off: the case to start from. A case found
 * running there ended the process or was stopped, and is charged as a
 * crash. No readable mark starts from the first case. */
static int resume(int *first)
{
	FILE *f = fopen(at_path, "r");
	int at, from = 0, c[4];
	char state;
	if (f && fscanf(f, "%d %c %d %d %d %d", &at, &state, &c[0], &c[1], &c[2], &c[3]) == 6
	    && at >= 0 && at <= n_cases && (state == 'r' || state == 'n' || state == 'd')) {
		*first = 0;
		memcpy(counts, c, sizeof counts);
		if (state == 'n') {
			from = at;
		} else if (state == 'd') {
			from = n_cases;
		} else {
			if (at < n_cases) {
				counts[C_CRASH]++;
				record("CRASH %s (it ended the process or was stopped)\n", cases[at].name);
			}
			from = at < n_cases ? at + 1 : n_cases;
		}
	}
	if (f) fclose(f);
	return from;
}
