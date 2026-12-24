/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The probe of run.links (cc/links.c), run in its child: the first line of
 * the file named by its first word, then a link of its own named by the
 * second, naming x, made and read through. A file not opened prints
 * EACCES or the errno, and the probe exits 0, so the step reads it all.
 * The file service drops a link soon after its maker ends, so the probe
 * then writes `ready` and lives until the step writes `done`: the step
 * tries the link of the probe while its maker lives.
 */
#include <errno.h>
#include <stdio.h>
#include <time.h>
#include <unistd.h>

/* The wait for `done`, longer than the wait of the step for `ready`. */
enum { WAIT_MS = 150000, POLL_MS = 50 };

static void show(const char *path)
{
	char line[64];
	FILE *f = fopen(path, "r");
	if (!f) {
		if (errno == EACCES) printf("EACCES\n");
		else printf("errno %d\n", errno);
		return;
	}
	if (fgets(line, sizeof line, f)) fputs(line, stdout);
	fclose(f);
}

int main(int argc, char **argv)
{
	if (argc != 3) return 2;
	show(argv[1]);
	if (symlink("x", argv[2])) printf("link errno %d\n", errno);
	else show(argv[2]);
	if (fflush(stdout)) return 3;
	FILE *ready = fopen("ready", "wx");
	if (!ready || fclose(ready)) return 3;
	const struct timespec poll = { 0, POLL_MS * 1000000L };
	for (int ms = 0; ms < WAIT_MS; ms += POLL_MS) {
		if (!access("done", F_OK)) return 0;
		nanosleep(&poll, 0);
	}
	return 4;
}
