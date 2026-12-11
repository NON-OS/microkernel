/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * crt1.c AT_HWCAP and AT_HWCAP2 (start_hwcap.h), for crt_tests.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <elf.h>
#include <sys/auxv.h>
#include "fake.h"

void _start_c(long *p);
extern int got_argc;
extern char **got_argv;

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* The auxiliary vector AT_HWCAP and AT_HWCAP2, from the start header
 * hwcap= and hwcap2= words: read when they are hex, 0 when absent or not. */
static unsigned long aux(unsigned long type)
{
	char **e = got_argv + got_argc + 1;
	while (*e) e++;
	for (unsigned long *a = (unsigned long *)(e + 1); a[0] != AT_NULL; a += 2)
		if (a[0] == type) return a[1];
	return ~0UL;
}

int c5_hwcap(void)
{
	static const unsigned char given[] = "\x01nonos-start/1\0hwcap=1f\0hwcap2=2000000000\0\x01\0prog";
	fake_args(given, sizeof given - 1, 0);
	_start_c(0);
	CHECK(got_argc == 1, "argc %d", got_argc);
	CHECK(aux(AT_HWCAP) == 0x1f && aux(AT_HWCAP2) == 0x2000000000UL, "hwcap %#lx, hwcap2 %#lx",
	      aux(AT_HWCAP), aux(AT_HWCAP2));
	static const unsigned char none[] = "prog";
	fake_args(none, sizeof none - 1, 0);
	_start_c(0);
	CHECK(aux(AT_HWCAP) == 0 && aux(AT_HWCAP2) == 0, "with no words: %#lx, %#lx", aux(AT_HWCAP), aux(AT_HWCAP2));
	static const unsigned char bad[] = "\x01nonos-start/1\0hwcap=0x1f\0hwcap2=11111111111111111\0\x01\0prog";
	fake_args(bad, sizeof bad - 1, 0);
	_start_c(0);
	CHECK(aux(AT_HWCAP) == 0 && aux(AT_HWCAP2) == 0, "malformed words read as %#lx, %#lx", aux(AT_HWCAP),
	      aux(AT_HWCAP2));
	return 0;
}

