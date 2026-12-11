/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The case list of the runner, read from the carried file cases.txt:
 *   run NAME HOW WANT    a file of the suite, run by driver.lua
 *   skip NAME REASON     a file all.lua does not run in the portable mode
 * Blank lines and lines that start with # are left out. Any other line
 * refuses the whole list. Included by runner.c.
 */
#define CASES_FILE "cases.txt"
#define MAX_CASES 64

struct lua_case {
	char name[40], how[8], want[16];
};
struct lua_skip {
	char name[40], why[120];
};
static struct lua_case cases[MAX_CASES];
static struct lua_skip skips[MAX_CASES];
static int n_cases, n_skips;

static const struct suite_file *carried(const char *name)
{
	for (const struct suite_file *f = suite_files; f->name; f++)
		if (!strcmp(f->name, name)) return f;
	return 0;
}

/* 0 once every line is read and every named file is carried. */
static int read_cases(void)
{
	const struct suite_file *list = carried(CASES_FILE);
	if (!list) return -1;
	const char *at = (const char *)list->data;
	while (*at) {
		char line[200];
		size_t len = strcspn(at, "\n");
		if (len >= sizeof line) return -1;
		memcpy(line, at, len);
		line[len] = 0;
		at += len + (at[len] == '\n');
		if (!line[0] || line[0] == '#') continue;
		if (!strncmp(line, "run ", 4)) {
			struct lua_case *c = &cases[n_cases];
			if (n_cases == MAX_CASES) return -1;
			if (sscanf(line, "run %39s %7s %15s", c->name, c->how, c->want) != 3) return -1;
			if (strcmp(c->how, "plain") && strcmp(c->how, "dump") && strcmp(c->how, "strip")) return -1;
			if (!carried(c->name)) return -1;
			n_cases++;
		} else if (!strncmp(line, "skip ", 5)) {
			struct lua_skip *s = &skips[n_skips];
			if (n_skips == MAX_CASES) return -1;
			if (sscanf(line, "skip %39s %119[^\n]", s->name, s->why) != 2) return -1;
			n_skips++;
		} else {
			return -1;
		}
	}
	return n_cases ? 0 : -1;
}
