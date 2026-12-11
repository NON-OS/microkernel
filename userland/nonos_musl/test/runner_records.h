/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

#include <stdarg.h>

static int record_fd;
static unsigned initial_streams;

static unsigned open_standard_streams(void)
{
	unsigned streams = 0;
	for (int fd = STDIN_FILENO; fd <= STDERR_FILENO; fd++)
		if (fcntl(fd, F_GETFD, 0) >= 0) streams |= 1U << fd;
	return streams;
}

static int lost_standard_streams(void)
{
	return (open_standard_streams() & initial_streams) != initial_streams;
}

static void start_records(void)
{
	record_fd = fcntl(STDOUT_FILENO, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
	if (record_fd < 0) {
		perror("conformance runner output");
		_exit(2);
	}
	initial_streams = open_standard_streams();
}

/* Start each record on its own line, including after an aborted testcase.
 * The record descriptor remains open if a case closes its standard streams.
 */
__attribute__((format(printf, 1, 2)))
static void record(const char *format, ...)
{
	char line[1024] = { '\n' };
	va_list args;
	va_start(args, format);
	int length = vsnprintf(line + 1, sizeof line - 1, format, args);
	va_end(args);
	if (length < 0 || (size_t)length >= sizeof line - 1) _exit(2);

	size_t remaining = (size_t)length + 1;
	const char *bytes = line;
	while (remaining != 0) {
		ssize_t written = write(record_fd, bytes, remaining);
		if (written < 0 && errno == EINTR) continue;
		if (written <= 0 || (size_t)written > remaining) _exit(2);
		bytes += written;
		remaining -= (size_t)written;
	}
}
