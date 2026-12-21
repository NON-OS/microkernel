/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * cc-test mark for the Linux reference (host.sh): the development probe of
 * the NONOS C library (cc/mark.c) has no counterpart on the build machine,
 * so the reference refuses the command with why, as a usage error.
 */
#include <stdio.h>

#include "cc.h"

int cc_test_mark(FILE *records, int argc, char **argv)
{
	(void)argc;
	(void)argv;
	fprintf(records, "cc-test mark: the development probe is NONOS only\n");
	return 2;
}
