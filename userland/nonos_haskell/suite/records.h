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

/* The mark of a finished run, `done`, keeps its SUMMARY `line`, and a resume
 * after the end says it again (said_again). The serial console keeps a share
 * of bytes for each program (src/syscall/microkernel/serial_share), and a run
 * whose last cases print much can end past it, its SUMMARY never on serial;
 * the resumes after it said only that the run was complete, and the row
 * waiting for the total waited out its rounds. A resume is a program of its
 * own, with a share of its own. 0 when the mark holds the line. */
static int keep_summary(const char *done, const char *line)
{
	int fd = open(done, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	if (fd < 0) return -1;
	size_t left = strlen(line);
	int bad = 0;
	while (left) {
		ssize_t w = write(fd, line, left);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) {
			bad = 1;
			break;
		}
		line += w;
		left -= (size_t)w;
	}
	return close(fd) || bad ? -1 : 0;
}

/* A resume after the end: the SUMMARY line the mark `done` keeps, or, for a
 * mark that keeps none, that the run is complete. */
static void said_again(const char *done)
{
	char kept[256] = { 0 };
	size_t got = 0;
	int fd = open(done, O_RDONLY | O_CLOEXEC);
	while (fd >= 0 && got < sizeof kept - 1) {
		ssize_t n = read(fd, kept + got, sizeof kept - 1 - got);
		if (n < 0 && errno == EINTR) continue;
		if (n <= 0) break;
		got += (size_t)n;
	}
	if (fd >= 0) close(fd);
	char *end = memchr(kept, '\n', got);
	if (end && !strncmp(kept, "SUMMARY total ", 14)) {
		*end = 0;
		record("%s\n", kept);
	} else {
		record("SUMMARY already complete in this boot\n");
	}
}
