/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The lines of an output as the GHC testsuite compares them
 * (testsuite/driver/testlib.py of the release: read_no_crs, then
 * normalise_output, whose modify_lines splits the text into lines and joins
 * them again): CR LF and a lone CR read as LF, the last line break dropped
 * and one put back after a text that is not empty, so an output and its
 * .stdout file that differ only in the line break at their end are the
 * same. S has room for one byte past its N; the length after is returned.
 * Included by case.h.
 */
static size_t lines(char *s, size_t n)
{
	size_t to = 0;
	for (size_t at = 0; at < n; at++) {
		if (s[at] == '\r' && at + 1 < n && s[at + 1] == '\n') continue;
		s[to++] = s[at] == '\r' ? '\n' : s[at];
	}
	if (to && s[to - 1] == '\n') to--;
	if (to && s[to - 1] != '\n') s[to++] = '\n';
	return to;
}
