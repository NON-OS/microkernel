/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The case list of the runner, read from the carried file cases.txt in the
 * work directory:
 *   run NAME             a file of t/, run by a perl of its own (interp.c)
 *   skip NAME REASON     a file of t/ that cannot run in perl-test
 * Blank lines and lines that start with # are left out. Any other line, or
 * a run NAME with no carried t/NAME, refuses the whole list. Included by
 * runner.c.
 */
#define CASES_FILE "cases.txt"
#define MAX_CASES 256

struct perl_case {
	char name[48];
};
struct perl_skip {
	char name[48], why[120];
};
static struct perl_case cases[MAX_CASES];
static struct perl_skip skips[MAX_CASES];
static int n_cases, n_skips;

static int one_line(const char *line)
{
	char path[64];
	if (!strncmp(line, "run ", 4)) {
		struct perl_case *c = &cases[n_cases];
		char rest;
		if (n_cases == MAX_CASES || sscanf(line, "run %47s %c", c->name, &rest) != 1) return -1;
		snprintf(path, sizeof path, "t/%s", c->name);
		if (access(path, R_OK)) return -1;
		n_cases++;
		return 0;
	}
	if (!strncmp(line, "skip ", 5)) {
		struct perl_skip *s = &skips[n_skips];
		if (n_skips == MAX_CASES || sscanf(line, "skip %47s %119[^\n]", s->name, s->why) != 2) return -1;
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
