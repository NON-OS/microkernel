/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

/* The mark of a run that finished, DONE_FILE, holds its SUMMARY total line,
 * and a resume after it says that line again. The serial console gives each
 * program a share of bytes a window (src/syscall/microkernel/serial_share),
 * and a run whose last cases print much can reach the end of its share as
 * it ends: its SUMMARY was then never on serial, the resumes after it said
 * only that the run was complete, and the row waiting for the total waited
 * out its rounds. A resume is a program of its own, with a share of its own. */

static void keep_summary(const char *line)
{
	int fd = open(DONE_FILE, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0) return;
	size_t left = strlen(line);
	while (left != 0) {
		ssize_t n = write(fd, line, left);
		if (n < 0 && errno == EINTR) continue;
		if (n <= 0) break;
		line += n;
		left -= (size_t)n;
	}
	close(fd);
}

static void said_again(void)
{
	char kept[160] = { 0 };
	size_t got = 0;
	int fd = open(DONE_FILE, O_RDONLY);
	while (fd >= 0 && got < sizeof kept - 1) {
		ssize_t n = read(fd, kept + got, sizeof kept - 1 - got);
		if (n < 0 && errno == EINTR) continue;
		if (n <= 0) break;
		got += (size_t)n;
	}
	if (fd >= 0) close(fd);
	char *end = memchr(kept, '\n', got);
	if (!strncmp(kept, "SUMMARY total ", 14) && end) {
		*end = 0;
		record("%s\n", kept);
	} else {
		record("SUMMARY already complete in this boot\n");
	}
}
