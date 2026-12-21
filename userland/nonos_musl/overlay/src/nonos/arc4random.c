/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * arc4random, arc4random_buf and arc4random_uniform, as the BSDs and glibc
 * 2.36 have them and musl does not: Embedded Swift seeds the hashing of
 * Dictionary and Set from arc4random_buf, and configure scripts look for
 * it. Each call reads the kernel random source through getrandom, as
 * glibc does, so no state is kept that threads would share.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/random.h>

void arc4random_buf(void *buf, size_t len)
{
	unsigned char *at = buf;
	int was = errno;
	while (len) {
		ssize_t got = getrandom(at, len, 0);
		if (got < 0) {
			if (errno == EINTR) continue;
			/* The interface has no way to fail, and a caller seeding a
			 * hash or a key cannot be handed guessable bytes. */
			abort();
		}
		at += got;
		len -= (size_t)got;
	}
	errno = was;
}

uint32_t arc4random(void)
{
	uint32_t r;
	arc4random_buf(&r, sizeof r);
	return r;
}

uint32_t arc4random_uniform(uint32_t bound)
{
	if (bound < 2) return 0;
	/* The 2^32 mod bound smallest values would make the low results more
	 * likely than the high ones; they are drawn again. */
	uint32_t floor = -bound % bound;
	for (;;) {
		uint32_t r = arc4random();
		if (r >= floor) return r % bound;
	}
}
