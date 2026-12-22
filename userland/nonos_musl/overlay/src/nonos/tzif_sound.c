/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * musl reads a zone (src/time/__tz.c) by the counts of its header and
 * checks only the magic and that 44 bytes are there. On Linux the zone
 * files belong to root; the store lets any process write /etc/localtime or a
 * file under /usr/share/zoneinfo, so every bound musl assumes is checked
 * here, the way musl reads the file: a version byte other than '1' means
 * a second header after the first block, and times of 8 bytes. A zone
 * that fails is refused, and musl falls back to UTC.
 */
#define _GNU_SOURCE
#include <stdint.h>
#include <string.h>
#include "nonos.h"
#include "map_whole.h"

static uint64_t word(const unsigned char *z, uint64_t at)
{
	return (uint64_t)z[at] << 24 | (uint64_t)z[at + 1] << 16 | (uint64_t)z[at + 2] << 8 | z[at + 3];
}

/* The six counts of the header at `at`: words of 32 bits, so no sum of
 * them below wraps 64. */
static void counts(const unsigned char *z, uint64_t at, uint64_t c[6])
{
	for (int i = 0; i < 6; i++) c[i] = word(z, at + 20 + 4 * (uint64_t)i);
}

/* The rule after the data is read by getname, getoff and getrule of
 * __tz.c, which stop at the newline that ends it, except where they step
 * past a character without looking at it. These walk the rule as they do,
 * from p, and refuse where a step would pass e, the newline: a quoted name
 * with no '>' before it, or an 'M' rule cut short. */
static void digits(const unsigned char **p)
{
	while (**p - '0' < 10U) ++*p;
}

static int name(const unsigned char **p, const unsigned char *e)
{
	if (**p == '<') {
		const unsigned char *q = memchr(*p + 1, '>', (size_t)(e - *p - 1));
		if (!q) return 0;
		*p = q + 1;
	} else {
		while ((**p | 32) - 'a' < 26U) ++*p;
	}
	return 1;
}

static void offset(const unsigned char **p)
{
	if (**p == '-' || **p == '+') ++*p;
	digits(p);
	for (int i = 0; i < 2 && **p == ':'; i++) ++*p, digits(p);
}

static int rule(const unsigned char **p, const unsigned char *e)
{
	if (**p == 'M') {
		for (int i = 0; i < 3; i++) {
			if (*p >= e) return 0;
			++*p, digits(p);
		}
	} else {
		if (**p == 'J') ++*p;
		digits(p);
	}
	if (**p == '/') ++*p, offset(p);
	return 1;
}

static int footer_sound(const unsigned char *z, uint64_t end, uint64_t n)
{
	const unsigned char *nl = memrchr(z + end, '\n', n - 1 - end), *e = z + n - 1;
	if (!nl || memchr(nl, 0, (size_t)(e - nl))) return 0;
	const unsigned char *p = nl + 1;
	/* A first name that does not end leaves p on its '<', and fails here. */
	name(&p, e);
	offset(&p);
	if (!name(&p, e)) return 0;
	if (*p == '+' || *p == '-' || *p - '0' < 10U) offset(&p);
	for (int i = 0; i < 2 && *p == ','; i++)
		if (++p, !rule(&p, e)) return 0;
	return 1;
}

hidden int __nonos_tzif_sound(const unsigned char *z, size_t size)
{
	uint64_t n = size, c[6], at = 44, width = 4;
	if (n < 44) return 0;
	counts(z, 0, c);
	if (z[4] != '1') {
		uint64_t skip = c[0] + c[1] + 8 * c[2] + 5 * c[3] + 6 * c[4] + c[5];
		if (44 + skip + 44 > n) return 0;
		counts(z, 44 + skip, c);
		at = 44 + skip + 44, width = 8;
	}
	uint64_t times = c[3], types = c[4], chars = c[5];
	uint64_t index = at + width * times, kinds = index + times, names = kinds + 6 * types, end = names + chars;
	/* A count of names of 0 fails below: every type names one. */
	if (!types || end > n || z[end - 1]) return 0;
	for (uint64_t i = 0; i < times; i++)
		if (z[index + i] >= types) return 0;
	for (uint64_t i = 0; i < types; i++)
		if (z[kinds + 6 * i + 5] >= chars) return 0;
	return z[n - 1] != '\n' || footer_sound(z, end, n);
}
