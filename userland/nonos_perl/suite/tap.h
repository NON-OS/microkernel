/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The verdict of one case from what its perl wrote (the TAP of t/test.pl)
 * and its exit status, as userland/nonos_perl/test/host.sh gives it: a
 * pass when perl ended with 0 and every test of the plan is ok, a test
 * with the todo directive counting as ok. A plan of 1..0 is
 * a file that ran no test (skip_all): a skip with its reason, never a
 * pass. Anything else fails, with the counts and the first test not ok.
 * Included by runner.c.
 */
enum verdict { V_PASS, V_FAIL, V_SKIP };

/* A todo directive as test/host.sh finds it: "# todo" in any case, with
 * one space, where the '#' is not escaped as "\#" inside the name. */
static int has_todo(const char *line)
{
	for (const char *p = strchr(line, '#'); p; p = strchr(p + 1, '#'))
		if ((p == line || p[-1] != '\\') && p[1] == ' ' && !strncasecmp(p + 2, "todo", 4)) return 1;
	return 0;
}

static int is_test(const char *line, const char *word)
{
	size_t n = strlen(word);
	return !strncmp(line, word, n) && line[n] >= '0' && line[n] <= '9';
}

/* The reason of a skip_all plan: what follows "# skip" or "#". */
static void skip_reason(char *why, size_t n, const char *line)
{
	const char *p = strchr(line, '#');
	p = p ? p + 1 + strspn(p + 1, " ") : "";
	if (!strncasecmp(p, "skip", 4)) p += 4 + strspn(p + 4, " ");
	snprintf(why, n, "%.*s", (int)strcspn(p, "\r\n"), *p ? p : "the file planned no test");
}

static enum verdict grade(FILE *out, int status, char *why, size_t n)
{
	char *line = NULL, bad_line[100] = "";
	size_t cap = 0;
	long plan = -1, ok = 0, bad = 0;
	while (getline(&line, &cap, out) > 0) {
		if (!strncmp(line, "1..", 3) && line[3] >= '0' && line[3] <= '9') {
			plan = strtol(line + 3, NULL, 10);
			if (plan == 0) skip_reason(why, n, line);
		} else if (is_test(line, "ok ") || (is_test(line, "not ok ") && has_todo(line))) {
			ok++;
		} else if (is_test(line, "not ok ") && !bad++) {
			snprintf(bad_line, sizeof bad_line, "%.*s", (int)strcspn(line, "\r\n"), line);
		}
	}
	free(line);
	if (plan == 0 && status == 0 && ok == 0 && bad == 0) return V_SKIP;
	if (status == 0 && plan > 0 && ok == plan && bad == 0) {
		snprintf(why, n, "%ld tests", plan);
		return V_PASS;
	}
	if (plan < 0) snprintf(why, n, "ok %ld of no plan, exit %d%s%s", ok, status, *bad_line ? ", " : "", bad_line);
	else snprintf(why, n, "ok %ld of %ld, exit %d%s%s", ok, plan, status, *bad_line ? ", " : "", bad_line);
	return V_FAIL;
}
