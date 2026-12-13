/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The case list of r-test, read from the carried cases.txt in the work
 * directory (tools/nonos_r/select.py holds it to the release):
 *   run FILE RULE ENV    a file of tests/, run by an R of its own; RULE is
 *                        diff, note or status, ENV c or r2
 *   skip FILE REASON     a file r-test leaves out, with the reason
 * Blank lines and lines that start with # are left out. Any other line, or
 * a run FILE with no carried tests/FILE, refuses the whole list. Every line
 * is a case: the place counts in lines. Included by runner.c.
 */
#define CASES_FILE "cases.txt"
#define MAX_CASES 96

enum rule { RULE_DIFF, RULE_NOTE, RULE_STATUS };
struct r_case {
	char name[48], why[120];
	int run, rule, r2;
};
static struct r_case cases[MAX_CASES];
static int n_cases, n_runs;

static int one_line(const char *line)
{
	struct r_case *c = &cases[n_cases];
	char path[64], rule[8], env[4], rest;
	if (n_cases == MAX_CASES) return -1;
	memset(c, 0, sizeof *c);
	if (!strncmp(line, "run ", 4)) {
		if (sscanf(line, "run %47s %7s %3s %c", c->name, rule, env, &rest) != 3) return -1;
		c->run = 1;
		c->rule = !strcmp(rule, "diff") ? RULE_DIFF : !strcmp(rule, "note") ? RULE_NOTE
			: !strcmp(rule, "status") ? RULE_STATUS : -1;
		c->r2 = !strcmp(env, "r2") ? 1 : !strcmp(env, "c") ? 0 : -1;
		snprintf(path, sizeof path, "tests/%s", c->name);
		if (c->rule < 0 || c->r2 < 0 || access(path, R_OK)) return -1;
		n_runs++;
	} else if (strncmp(line, "skip ", 5) || sscanf(line, "skip %47s %119[^\n]", c->name, c->why) != 2) {
		return -1;
	}
	n_cases++;
	return 0;
}

/* 0 once every line is read and every run file is carried. */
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
	return bad || !n_runs ? -1 : 0;
}
