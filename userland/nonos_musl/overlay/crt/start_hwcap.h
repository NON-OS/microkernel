/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The machine features, as getauxval(AT_HWCAP) and AT_HWCAP2 give them:
 * the kernel puts "hwcap=<hex>" and "hwcap2=<hex>" in the start header,
 * Linux bit layout in lowercase hex with no 0x, and drops any the parent
 * wrote. A word that is not 1 to 16 such digits reads as nothing; with
 * none, both are 0. Included by crt1.c alone.
 */

static void hex_word(const char *s, size_t l, unsigned long *out)
{
	unsigned long v = 0;
	if (l == 0 || l > 16) return;
	for (size_t i = 0; i < l; i++) {
		char c = s[i];
		int d = c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1;
		if (d < 0) return;
		v = v << 4 | (unsigned long)d;
	}
	*out = v;
}
