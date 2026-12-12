/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Stands in for main.c of the Java launcher in suite/check.sh: what the
 * main of runner.c hands it, the arguments, JAVA_HOME, whether the program
 * path names an empty file, and the current directory, one per line.
 */
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <unistd.h>

int main(int argc, char **argv)
{
	char cwd[4096];
	struct stat st;
	int empty = stat(argv[0], &st) == 0 && S_ISREG(st.st_mode) && st.st_size == 0;
	printf("home %s\n", getenv("JAVA_HOME") ? getenv("JAVA_HOME") : "(none)");
	printf("program %s %s\n", argv[0], empty ? "empty" : "missing");
	printf("cwd %s\n", getcwd(cwd, sizeof cwd) ? cwd : "(none)");
	for (int i = 1; i < argc; i++) printf("arg %s\n", argv[i]);
	return 7;
}
