/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The case list of the runner, read from the carried file cases.txt in the
 * work directory (tools/nonos_php/select.py makes it):
 *   run NAME             a test, carried as NAME.case (case.h)
 *   skip NAME REASON     a test of the tree php-test does not run
 * Blank lines and lines that start with # are left out. Any other line, or
 * a run NAME with no carried NAME.case, refuses the whole list. Included
 * by runner.c.
 */
#define CASES_FILE "cases.txt"
#define MAX_CASES 8192
#define MAX_SKIPS 512

struct php_case {
	char name[112];
};
struct php_skip {
	char name[112], why[64];
};
static struct php_case cases[MAX_CASES];
static struct php_skip skips[MAX_SKIPS];
static int n_cases, n_skips;

static int one_line(const char *line)
{
	char path[128];
	if (!strncmp(line, "run ", 4)) {
		struct php_case *c = &cases[n_cases];
		char rest;
		if (n_cases == MAX_CASES || sscanf(line, "run %111s %c", c->name, &rest) != 1) return -1;
		snprintf(path, sizeof path, "%s.case", c->name);
		if (access(path, R_OK)) return -1;
		n_cases++;
		return 0;
	}
	if (!strncmp(line, "skip ", 5)) {
		struct php_skip *s = &skips[n_skips];
		if (n_skips == MAX_SKIPS || sscanf(line, "skip %111s %63[^\n]", s->name, s->why) != 2) return -1;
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
