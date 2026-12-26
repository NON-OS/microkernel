/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Opening a pack of the NONOS-TOOLS region under /toolchains, for the
 * runners whose test files are too large to carry (java-test and its Kotlin
 * suite, r-test). The file service answers EAGAIN for /toolchains while the
 * kernel has not read the region list, which it reads once a disk is kept;
 * a machine booted without the NONOS-TOOLS partition, or whose disk is never
 * kept, answers it for good. region_open waits REGION_WAIT_S for an answer,
 * and region_why gives the line a person acts on for each errno the open or
 * the read can end with.
 */
#ifndef NONOS_REGION_OPEN_H
#define NONOS_REGION_OPEN_H

#include <errno.h>
#include <fcntl.h>
#include <time.h>

#ifndef REGION_WAIT_S
#define REGION_WAIT_S 30
#endif
#define REGION_WORD(x) #x
#define REGION_SECS(x) REGION_WORD(x)

/* A descriptor for path, or -1 with errno: EAGAIN only once the region has
 * not answered for REGION_WAIT_S. */
static int region_open(const char *path, int flags)
{
	struct timespec tick = {0, 250000000L};
	for (int tries = 0;; tries++) {
		int fd = open(path, flags);
		if (fd >= 0 || errno != EAGAIN || tries >= REGION_WAIT_S * 4) return fd;
		nanosleep(&tick, 0);
	}
}

/* Why a pack of the region was not read, as the words after its path; 0
 * for an errno that is no fault of the region. */
static const char *region_why(int err)
{
	switch (err) {
	case ENOENT:
	case ENOTDIR:
		return "is not served: this image lays no NONOS-TOOLS region with its bundle "
		       "(make test-image lays it)";
	case EAGAIN:
		return "is not served: /toolchains gave no answer in " REGION_SECS(REGION_WAIT_S) " s, so this machine was "
		       "booted without the NONOS-TOOLS partition of its image (boot the whole disk "
		       "make test-image writes)";
	case EIO:
		return "does not match the root the kernel baked: the region on this disk was changed";
	}
	return 0;
}

#endif
