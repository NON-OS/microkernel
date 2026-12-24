/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The probe of run.links (cc/links.c), run in its child: the first line of
 * the file named by its first word, then a link of its own named by the
 * second, naming x, made and read through. A file not opened prints
 * EACCES or the errno, and the probe exits 0, so the step reads it all.
 */
#include <errno.h>
#include <stdio.h>
#include <unistd.h>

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
	return 0;
}
