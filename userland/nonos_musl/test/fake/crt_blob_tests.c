/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * crt1.c with the largest blob the kernel hands a process (start_args.h),
 * for crt_tests.
 */
#include <stdio.h>
#include <string.h>
#include "fake.h"

void _start_c(long *p);
extern int got_argc;
extern char **got_argv;

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* C10: an argument of 32768 bytes, the most the kernel allows
 * (ARGV_BYTES_MAX), in pages with a byte to spare for its NUL. */
int c10_full_blob(void)
{
	static unsigned char blob[32768];
	memset(blob, 'y', sizeof blob);
	fake_args(blob, sizeof blob, 0);
	_start_c(0);
	CHECK(got_argc == 1, "argc %d", got_argc);
	CHECK(strlen(got_argv[0]) == 32768, "argv[0] is %zu bytes", strlen(got_argv[0]));
	return 0;
}
