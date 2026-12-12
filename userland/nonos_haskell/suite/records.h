/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The records of the runner: one line each, written to a descriptor of its
 * own so a test that redirects or closes the standard output does not take
 * the verdicts with it. Included by runner.c.
 */
#include <stdarg.h>

static int record_fd = -1;

static void start_records(void)
{
	record_fd = fcntl(STDOUT_FILENO, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
	if (record_fd < 0) {
		perror("haskell-test: no descriptor for the records");
		_exit(2);
	}
}

/* Every record starts on a line of its own, whatever a test left on the
 * current one, and what the tests printed is flushed first, so each record
 * follows the output of its test. */
__attribute__((format(printf, 1, 2)))
static void record(const char *format, ...)
{
	char line[512] = { '\n' };
	va_list args;
	fflush(stdout);
	fflush(stderr);
	va_start(args, format);
	int length = vsnprintf(line + 1, sizeof line - 1, format, args);
	va_end(args);
	if (length < 0) _exit(2);
	size_t left = (size_t)length < sizeof line - 1 ? (size_t)length + 1 : sizeof line - 1;
	const char *at = line;
	while (left) {
		ssize_t w = write(record_fd, at, left);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) _exit(2);
		at += w;
		left -= (size_t)w;
	}
}
