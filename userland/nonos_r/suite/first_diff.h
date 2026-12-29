/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The first difference between a .Rout and its .Rout.save, named, for a
 * case tools::Rdiff says differs and prints no line of (case.h): which
 * line, what kind of difference, and the two lines. Both files are read
 * from their first command echo, a line that starts with "> ", as Rdiff
 * reads them past the banner of R. The kinds, first that holds:
 *   line end       one line ends in CR and the other does not
 *   trailing space the lines are the same but for spaces or tabs at the end
 *   encoding       the lines differ in a byte past ASCII, or one of them is
 *                  not UTF-8
 *   length         one file ends where the other goes on
 *   text           anything else
 * No difference at all past the banner is said as such. Pure: no R, so a
 * host test holds every kind (test/first_diff_tests.c).
 *
 * For a case that ended with a status, the first line of its .Rout that
 * starts with "Error", the message R stops on, with the line after it when
 * R breaks the message after a colon (r_test_error).
 */
#include <stddef.h>
#include <stdio.h>
#include <string.h>

struct fd_line { const char *at; size_t len; };

/* The line of buf that starts at *pos, its newline left out; 0 at the end. */
static int fd_next(const char *buf, size_t n, size_t *pos, struct fd_line *l)
{
	if (*pos >= n) return 0;
	const char *s = buf + *pos, *nl = memchr(s, '\n', n - *pos);
	l->at = s;
	l->len = nl ? (size_t)(nl - s) : n - *pos;
	*pos += l->len + (nl ? 1 : 0);
	return 1;
}

/* Where the first command echo starts, or the end. */
static size_t fd_echo(const char *buf, size_t n)
{
	size_t pos = 0, at;
	struct fd_line l;
	for (at = 0; fd_next(buf, n, &pos, &l); at = pos)
		if (l.len >= 2 && l.at[0] == '>' && l.at[1] == ' ') return at;
	return n;
}

static int fd_utf8(const struct fd_line *l)
{
	const unsigned char *s = (const unsigned char *)l->at;
	size_t i = 0;
	while (i < l->len) {
		unsigned c = s[i];
		size_t more;
		if (c < 0x80) more = 0;
		else if (c >= 0xc2 && c <= 0xdf) more = 1;
		else if (c >= 0xe0 && c <= 0xef) more = 2;
		else if (c >= 0xf0 && c <= 0xf4) more = 3;
		else return 0;
		if (i + more >= l->len && more) return 0;
		for (size_t k = 1; k <= more; k++)
			if ((s[i + k] & 0xc0) != 0x80) return 0;
		i += more + 1;
	}
	return 1;
}

static size_t fd_trim(const struct fd_line *l)
{
	size_t n = l->len;
	while (n && (l->at[n - 1] == ' ' || l->at[n - 1] == '\t')) n--;
	return n;
}

static int fd_high(const struct fd_line *l)
{
	for (size_t i = 0; i < l->len; i++)
		if ((unsigned char)l->at[i] >= 0x80) return 1;
	return 0;
}

/* The kind of difference of two lines that differ. */
static const char *fd_kind(const struct fd_line *a, const struct fd_line *b)
{
	int acr = a->len && a->at[a->len - 1] == '\r', bcr = b->len && b->at[b->len - 1] == '\r';
	if (acr != bcr && a->len - acr == b->len - bcr && !memcmp(a->at, b->at, a->len - acr)) return "line end";
	size_t at = fd_trim(a), bt = fd_trim(b);
	if (at == bt && !memcmp(a->at, b->at, at)) return "trailing space";
	if (!fd_utf8(a) || !fd_utf8(b) || fd_high(a) || fd_high(b)) return "encoding";
	return "text";
}

/* A line as the record shows it: printable ASCII as it is, any other byte
 * as \xHH, cut to room. */
static void fd_show(char *out, size_t room, const struct fd_line *l)
{
	size_t o = 0;
	for (size_t i = 0; i < l->len && o + 5 < room; i++) {
		unsigned char c = (unsigned char)l->at[i];
		if (c >= 0x20 && c < 0x7f) out[o++] = (char)c;
		else o += (size_t)snprintf(out + o, room - o, "\\x%02x", c);
	}
	out[o < room ? o : room - 1] = 0;
}

/* The first difference of got (the .Rout) from saved (the .Rout.save),
 * into first; 0 when there is none past the banner, 1 when there is. */
static int r_test_first_diff_of(const char *got, size_t gn, const char *saved, size_t sn,
                                char *first, size_t size)
{
	size_t gp = fd_echo(got, gn), sp = fd_echo(saved, sn);
	struct fd_line g, s;
	char a[48], b[48];
	for (unsigned line = 1;; line++) {
		int hg = fd_next(got, gn, &gp, &g), hs = fd_next(saved, sn, &sp, &s);
		if (!hg && !hs) {
			snprintf(first, size, "no difference past the banner");
			return 0;
		}
		if (hg != hs) {
			fd_show(a, sizeof a, hg ? &g : &s);
			snprintf(first, size, "length: past line %u the %s goes on: %s", line - 1,
			         hg ? ".Rout" : ".Rout.save", a);
			return 1;
		}
		if (g.len == s.len && !memcmp(g.at, s.at, g.len)) continue;
		fd_show(a, sizeof a, &s);
		fd_show(b, sizeof b, &g);
		snprintf(first, size, "%s at line %u: saved '%s', got '%s'", fd_kind(&s, &g), line, a, b);
		return 1;
	}
}

/* The same for two files; -1 when either is not read. */
static int r_test_first_diff(const char *out, const char *save, char *first, size_t size)
{
	static char got[1 << 20], saved[1 << 20];
	size_t gn = 0, sn = 0;
	FILE *f = fopen(out, "rb"), *g = fopen(save, "rb");
	if (f) gn = fread(got, 1, sizeof got, f);
	if (g) sn = fread(saved, 1, sizeof saved, g);
	if (f) fclose(f);
	if (g) fclose(g);
	if (!f || !g) {
		snprintf(first, size, "%s not read", f ? ".Rout.save" : ".Rout");
		return -1;
	}
	return r_test_first_diff_of(got, gn, saved, sn, first, size);
}

/* The message R stopped on in got (a .Rout), into why; 0 when it holds no
 * line that starts with "Error". */
static int r_test_error_of(const char *got, size_t n, char *why, size_t size)
{
	size_t pos = 0;
	struct fd_line l, next;
	char a[112], b[112];
	while (fd_next(got, n, &pos, &l)) {
		if (l.len < 5 || memcmp(l.at, "Error", 5)) continue;
		fd_show(a, sizeof a, &l);
		size_t t = fd_trim(&l);
		if (t && l.at[t - 1] == ':' && fd_next(got, n, &pos, &next)) {
			while (next.len && (next.at[0] == ' ' || next.at[0] == '\t')) next.at++, next.len--;
			fd_show(b, sizeof b, &next);
			snprintf(why, size, "%s %s", a, b);
		} else {
			snprintf(why, size, "%s", a);
		}
		return 1;
	}
	snprintf(why, size, "no line of its .Rout starts with Error");
	return 0;
}

/* The same for the file at out. */
static void r_test_error(const char *out, char *why, size_t size)
{
	static char got[1 << 20];
	FILE *f = fopen(out, "rb");
	if (!f) {
		snprintf(why, size, ".Rout not read");
		return;
	}
	size_t n = fread(got, 1, sizeof got, f);
	fclose(f);
	r_test_error_of(got, n, why, size);
}
