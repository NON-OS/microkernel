/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case of r-test: the environment tests/Makefile.in gives it, its
 * standard streams (the file in, one .Rout out), the end record end.c
 * leaves in the end file and the verdict given from it in the next
 * process. Included by runner.c after place.h.
 */
#include "first_diff.h"

int r_test_start_r(void);
int r_test_rdiff(const char *out, const char *save, char *first, size_t size);
void r_test_run(void);
void r_test_on_end(void (*fn)(int status));

static char work[96], end_path[96];

/* What tests/Makefile.in sets for R; R2 sets neither the locale, the
 * language nor SRCDIR, which are then left unset. TZ is UTC for every
 * case: NONOS has no /etc/localtime, and R asked for the zone of a
 * system without one prints a warning the saved output does not hold. */
static int set_env(const struct r_case *c, const char *home)
{
	char srcdir[128];
	snprintf(srcdir, sizeof srcdir, "%s/tests", work);
	if (setenv("R_HOME", home, 1) || setenv("R_LIBS_USER", "NULL", 1)
	    || setenv("R_DEFAULT_PACKAGES", "", 1) || setenv("TZ", "UTC", 1)) return -1;
	if (c->r2) return unsetenv("LC_ALL") | unsetenv("LANGUAGE") | unsetenv("SRCDIR");
	return setenv("LC_ALL", "C", 1) | setenv("LANGUAGE", "en", 1) | setenv("SRCDIR", srcdir, 1);
}

static void rout(const struct r_case *c, char *out, size_t size)
{
	snprintf(out, size, "%s/%.*s.Rout", work, (int)strlen(c->name) - 2, c->name);
}

/* The streams of line j, a run line; past the last line, /dev/null. */
static void paths(int j, char *in, char *out, size_t size)
{
	if (j < n_cases) {
		snprintf(in, size, "%s/tests/%s", work, cases[j].name);
		rout(&cases[j], out, size);
	} else {
		snprintf(in, size, "/dev/null");
		snprintf(out, size, "/dev/null");
	}
}

/* Standard input the file, standard output and error its .Rout. */
static int streams(const char *in, const char *out)
{
	int i = open(in, O_RDONLY), o = open(out, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	int bad = i < 0 || o < 0 || dup2(i, STDIN_FILENO) < 0 || dup2(o, STDOUT_FILENO) < 0
		|| dup2(o, STDERR_FILENO) < 0;
	if (i > STDERR_FILENO) close(i);
	if (o > STDERR_FILENO) close(o);
	return bad ? -1 : 0;
}

/* The end record: the case and the status it ended with, written by the
 * process that ran it; -1 when there is none. */
static int read_end(int *status)
{
	FILE *f = fopen(end_path, "r");
	int at = -1;
	if (f && fscanf(f, "%d %d", &at, status) != 2) at = -1;
	if (f) fclose(f);
	return at;
}

/* The state letter of the place file before resume() reads it, 0 if none. */
static char place_state(void)
{
	FILE *f = fopen(at_path, "r");
	int at;
	char state = 0;
	if (f && fscanf(f, "%d %c", &at, &state) != 2) state = 0;
	if (f) fclose(f);
	return state;
}

/* The case whose verdict is due: the one before `from` when the place was
 * left past it by end.c (state n) and its end record names it. A state n
 * with no such record is a case that ended another way: CRASH. */
static int pending_case(char state, int from, int *status)
{
	int at = state == 'n' ? read_end(status) : -1;
	if (at >= 0 && at == from - 1) return at;
	if (state == 'n' && from > 0) {
		counts[C_CRASH]++;
		record("CRASH %s (it left no end record)\n", cases[from - 1].name);
	}
	return -1;
}

/* Whether the verdict of the case needs R: a .Rout.save to compare. */
static int needs_r(const struct r_case *c, int status, char *save, size_t size)
{
	snprintf(save, size, "%s/tests/%.*s.Rout.save", work, (int)strlen(c->name) - 2, c->name);
	if (c->rule == RULE_STATUS || status != 0) return 0;
	return !access(save, R_OK);
}

/* PASS or FAIL for case i that ended with status; R is started when
 * needs_r said so. */
static void verdict(int i, int status, int compare, const char *save)
{
	const struct r_case *c = &cases[i];
	char out[160], first[160];
	rout(c, out, sizeof out);
	int differs = compare ? r_test_rdiff(out, save, first, sizeof first) : 0;
	/* Rdiff said it differs and printed no line: the first difference is
	 * named here instead (first_diff.h), never left blank. */
	if (differs > 0 && !first[0]) r_test_first_diff(out, save, first, sizeof first);
	if (status) {
		char why[240];
		r_test_error(out, why, sizeof why);
		counts[C_FAIL]++;
		record("FAIL %s (status %d: %s)\n", c->name, status, why);
	} else if (differs < 0) {
		counts[C_FAIL]++;
		record("FAIL %s (tools::Rdiff gave no answer)\n", c->name);
	} else if (differs && c->rule == RULE_DIFF) {
		counts[C_FAIL]++;
		record("FAIL %s (differs from its .Rout.save: %s)\n", c->name, first);
	} else {
		counts[C_PASS]++;
		if (differs) record("PASS %s (status 0, a note: differs from its .Rout.save: %s)\n", c->name, first);
		else record("PASS %s (status 0%s)\n", c->name, compare ? ", the same as its .Rout.save" : "");
	}
}
