/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The case list of the runner, read from the carried file cases.txt in the
 * work directory (tools/nonos_haskell/select.py makes it):
 *   run NAME             a test, case I of the program for the Ith run line,
 *                        its expected output carried as the .stdout file
 *                        of NAME (DIR/X.hs: DIR/X.stdout)
 *   skip NAME REASON     a test of the tree haskell-test does not run
 * Blank lines and lines that start with # are left out. Any other line, or
 * a run NAME with no carried expected output, refuses the whole list. Included
 * by runner.c.
 */
#define CASES_FILE "cases.txt"
#define MAX_CASES 1024

struct haskell_case {
	char name[96];
};
struct haskell_skip {
	char name[96], why[112];
};
static struct haskell_case cases[MAX_CASES];
static struct haskell_skip skips[MAX_CASES];
static int n_cases, n_skips;

/* The expected output file of the case NAME into PATH, or -1 where NAME
 * is not DIR/X.hs. */
static int reference_of(const char *name, char *path, size_t size)
{
	size_t len = strlen(name);
	if (len < 4 || strcmp(name + len - 3, ".hs") || !strchr(name, '/')) return -1;
	int n = snprintf(path, size, "%.*s.stdout", (int)(len - 3), name);
	return n < 0 || (size_t)n >= size ? -1 : 0;
}

static int one_line(const char *line)
{
	char path[128];
	if (!strncmp(line, "run ", 4)) {
		struct haskell_case *c = &cases[n_cases];
		char rest;
		if (n_cases == MAX_CASES || sscanf(line, "run %95s %c", c->name, &rest) != 1) return -1;
		if (reference_of(c->name, path, sizeof path) || access(path, R_OK)) return -1;
		n_cases++;
		return 0;
	}
	if (!strncmp(line, "skip ", 5)) {
		struct haskell_skip *s = &skips[n_skips];
		if (n_skips == MAX_CASES || sscanf(line, "skip %95s %111[^\n]", s->name, s->why) != 2) return -1;
		n_skips++;
		return 0;
	}
	return -1;
}

/* 0 once every line is read and every case is carried. */
static int read_cases(void)
{
	FILE *f = fopen(CASES_FILE, "r");
	char line[256];
	int bad = !f;
	while (!bad && fgets(line, sizeof line, f)) {
		size_t len = strcspn(line, "\n");
		if (!line[len] && !feof(f)) bad = 1;
		line[len] = 0;
		if (!bad && line[0] && line[0] != '#') bad = one_line(line) != 0;
	}
	if (f && (ferror(f) | fclose(f))) bad = 1;
	return bad || !n_cases ? -1 : 0;
}
