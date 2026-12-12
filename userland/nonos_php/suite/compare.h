/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The verdict of a test from its output, as run-tests.php gives it: the
 * output trimmed (trim of PHP: spaces, tabs, line ends, NUL and vertical
 * tabs) with each \r\n made \n, then equal to EXPECT, which carry.py
 * trimmed already, or matching RE whole (match.c). Output that was cut
 * (over PHP_TEST_OUT_MAX) fails with the reason.
 * Included by runner.c after block.h.
 */
enum verdict { V_PASS, V_FAIL, V_SKIP };

/* What one script wrote on the descriptors 1 and 2 (case.h reads it
 * back). Past PHP_TEST_OUT_MAX bytes it is cut and `over` is set. */
#define PHP_TEST_OUT_MAX (8u << 20)
struct php_test_out {
	char *text;
	size_t len, cap;
	int over;
};

static int blank(char c)
{
	return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\0' || c == '\v';
}

/* TEXT trimmed and with \r\n made \n, in place: its new length. */
static size_t tidy(char *text, size_t len, const char **start)
{
	while (len && blank(text[len - 1])) len--;
	size_t from = 0, to = 0;
	while (from < len && blank(text[from])) from++;
	for (size_t i = from; i < len; i++)
		if (!(text[i] == '\r' && i + 1 < len && text[i + 1] == '\n')) text[from + to++] = text[i];
	*start = text + from;
	return to;
}

static enum verdict grade(struct php_test_out *o, const struct block *b, char *why, size_t n)
{
	if (o->over) {
		snprintf(why, n, "its output passed %u bytes", PHP_TEST_OUT_MAX);
		return V_FAIL;
	}
	const char *got;
	size_t len = o->len ? tidy(o->text, o->len, &got) : 0;
	if (!o->len) got = "";
	if (b[B_RE].has) {
		int m = php_test_match(b[B_RE].at, b[B_RE].len, got, len, why, n);
		if (m > 0) return V_PASS;
		if (!m) snprintf(why, n, "the output does not match EXPECTF or EXPECTREGEX");
		return V_FAIL;
	}
	if (len == b[B_EXPECT].len && !memcmp(got, b[B_EXPECT].at, len)) return V_PASS;
	int line = 1;
	for (size_t i = 0; i < len && i < b[B_EXPECT].len && got[i] == b[B_EXPECT].at[i]; i++) line += got[i] == '\n';
	snprintf(why, n, "the output differs from EXPECT at line %d", line);
	return V_FAIL;
}

/* A SKIPIF that printed `skip` (any case, after blanks) skips the test,
 * its reason the rest of that line. */
static int skipped(struct php_test_out *o, char *why, size_t n)
{
	size_t i = 0;
	while (i < o->len && blank(o->text[i])) i++;
	if (o->len - i < 4 || strncasecmp(o->text + i, "skip", 4)) return 0;
	i += 4;
	while (i < o->len && (o->text[i] == ' ' || o->text[i] == ':' || o->text[i] == '\t')) i++;
	size_t end = i;
	while (end < o->len && o->text[end] != '\n' && o->text[end] != '\r') end++;
	snprintf(why, n, "%.*s", (int)(end - i), o->text + i);
	return 1;
}
