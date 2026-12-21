/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The last line a case that ended with a code printed, for its FAIL record:
 * the runtime writes there the exception that ends a case with 2, which a
 * booted run would otherwise lose with the rest of the output. Included by
 * case.h after read_all.
 */
#define TAIL_MAX 120

/* The last line that is not empty of the LEN bytes at TEXT, in LINE of SIZE
 * bytes, each control byte a space and cut to SIZE - 1 bytes, so the record
 * stays one line. */
static void last_line(const char *text, size_t len, char *line, size_t size)
{
	size_t end = len;
	while (end > 0 && (text[end - 1] == '\n' || text[end - 1] == '\r')) end--;
	size_t start = end;
	while (start > 0 && text[start - 1] != '\n') start--;
	size_t n = end - start;
	if (n > size - 1) n = size - 1;
	for (size_t i = 0; i < n; i++) {
		unsigned char c = (unsigned char)text[start + i];
		line[i] = c < 0x20 || c == 0x7f ? ' ' : (char)c;
	}
	line[n] = 0;
}

/* WHY for a case that ended with CODE: the code, then the last line of its
 * output when one can be read. */
static void exit_why(int code, char *why, size_t size)
{
	char *out = 0, tail[TAIL_MAX + 1] = "";
	size_t n_out;
	if (!read_all(OUT_FILE, &out, &n_out)) {
		last_line(out, n_out, tail, sizeof tail);
		free(out);
	}
	if (tail[0]) snprintf(why, size, "exit %d: %s", code, tail);
	else snprintf(why, size, "exit %d", code);
}
