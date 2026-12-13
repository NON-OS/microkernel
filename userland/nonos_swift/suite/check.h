/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The output of a case held to its CHECK directives as FileCheck holds
 * the output of a test to them, for the directives tools/nonos_swift/checks.py
 * takes, one a line, a kind letter and its text:
 *   C TEXT  TEXT after the end of the last match
 *   N TEXT  the first TEXT after it, on the line after that of the last match
 *   S TEXT  the first TEXT after it, on the line of the last match
 *   E       the line after that of the last match is empty
 *   X TEXT  no TEXT between the end of the last match and the next match
 * A space of TEXT matches one or more spaces or tabs, as FileCheck matches
 * it. Included by case.h.
 */

/* The end of the line holding OUT[AT]: its newline, or N. */
static size_t line_end(const char *out, size_t n, size_t at)
{
	while (at < n && out[at] != '\n') at++;
	return at;
}

/* The first match of TEXT (LEN bytes) at or after FROM: 0 with its start
 * and end, -1 where there is none. */
static int find(const char *out, size_t n, size_t from, const char *text, size_t len,
	size_t *start, size_t *end)
{
	for (size_t s = from; s <= n; s++) {
		size_t o = s, t = 0;
		while (t < len && o < n) {
			if (text[t] == ' ') {
				if (out[o] != ' ' && out[o] != '\t') break;
				while (o < n && (out[o] == ' ' || out[o] == '\t')) o++;
				t++;
			} else if (text[t] == out[o]) {
				o++;
				t++;
			} else {
				break;
			}
		}
		if (t == len) {
			*start = s;
			*end = o;
			return 0;
		}
	}
	return -1;
}

/* No pending CHECK-NOT text in OUT[FROM, TO): 0, else -1 and WHY. */
static int none_of(const char *out, size_t from, size_t to, const char **nots, int n_nots,
	char *why, size_t size)
{
	for (int k = 0; k < n_nots; k++) {
		const char *t = nots[k] + 2;
		size_t len = strcspn(t, "\n"), s, e;
		if (!find(out, to, from, t, len, &s, &e)) {
			snprintf(why, size, "CHECK-NOT text found: %.*s", (int)(len > 80 ? 80 : len), t);
			return -1;
		}
	}
	return 0;
}

/* 0 when OUT (N bytes) meets CHECKS, else -1 and the first unmet
 * directive in WHY. */
static int meets(const char *out, size_t n, const char *checks, char *why, size_t size)
{
	const char *nots[64];
	int n_nots = 0;
	size_t pos = 0, last = (size_t)-1; /* the newline ending the line of the last match */
	for (const char *d = checks; *d; d += strcspn(d, "\n") + 1) {
		const char *t = d + 2;
		size_t len = d[0] == 'E' ? 0 : strcspn(t, "\n"), s = 0, e = 0;
		size_t next = last + 1; /* the start of the line after the last match */
		int found = -1;
		if (d[0] == 'X') {
			if (n_nots == 64) {
				snprintf(why, size, "over 64 CHECK-NOT lines in a row");
				return -1;
			}
			nots[n_nots++] = d;
			continue;
		}
		if (d[0] == 'E') {
			found = next < n && out[next] == '\n' ? 0 : -1;
			s = e = next;
		} else if (!find(out, n, pos, t, len, &s, &e)) {
			found = d[0] == 'C' ? 0
			      : d[0] == 'N' ? (next <= n && s >= next && s <= line_end(out, n, next) ? 0 : -1)
			      : (last != (size_t)-1 && s <= last ? 0 : -1);
		}
		if (found) {
			snprintf(why, size, "CHECK %c not met: %.*s", d[0], (int)(len > 80 ? 80 : len), t);
			return -1;
		}
		if (none_of(out, pos, s, nots, n_nots, why, size)) return -1;
		n_nots = 0;
		pos = e;
		last = line_end(out, n, s);
	}
	return none_of(out, pos, n, nots, n_nots, why, size);
}
