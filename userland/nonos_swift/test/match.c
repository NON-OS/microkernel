/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The matcher of the runner (suite/check.h) on its own, for filecheck.sh
 * and suite/check.sh: `match CHECKS OUTPUT` exits 0 when the file OUTPUT
 * meets the directives of the file CHECKS (tools/nonos_swift/checks.py
 * writes them), else 1 with the unmet directive on the standard error;
 * 2 when a file cannot be read.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "check.h"

#define MAX (1 << 20)

static long slurp(const char *path, char *buf)
{
	FILE *f = fopen(path, "rb");
	if (!f) return -1;
	size_t n = fread(buf, 1, MAX, f);
	int bad = ferror(f) || !feof(f);
	fclose(f);
	if (bad) return -1;
	buf[n] = 0;
	return (long)n;
}

int main(int argc, char **argv)
{
	static char checks[MAX + 1], out[MAX + 1];
	char why[200] = "";
	if (argc != 3) {
		fprintf(stderr, "usage: match CHECKS OUTPUT\n");
		return 2;
	}
	long n_checks = slurp(argv[1], checks), n = slurp(argv[2], out);
	if (n_checks < 0 || n < 0) {
		fprintf(stderr, "match: a file cannot be read\n");
		return 2;
	}
	if (meets(out, (size_t)n, checks, why, sizeof why)) {
		fprintf(stderr, "match: %s\n", why);
		return 1;
	}
	return 0;
}
