/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The ELF check of cc-test (cc/elf.c) on one file, for test/check.sh:
 * prints PASS or FAIL with the reason; IFUNC=1 in the environment admits
 * the IRELATIVE of a glibc reference.
 */
#include <stdio.h>
#include <stdlib.h>

#include "cc.h"

int main(int argc, char **argv)
{
	char why[256] = "";
	long relocs = 0;
	if (argc != 2) return 2;
	int ifunc = getenv("IFUNC") != 0;
	int rc = cc_test_elf(argv[1], ifunc, &relocs, why, sizeof why);
	printf("%s %ld %s\n", rc == CC_PASS ? "PASS" : "FAIL", relocs, why);
	return rc;
}
