/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The inode number of a /pkg or /toolchains entry, by the formulas of
 * capsule_vfs store/fdtable/ino.rs: bit 63 and the hash of the path, which
 * may hold bit 62, for the package drive; bit 62 and the hash cut below it
 * for the tools partition. 0 for any other path, whose STAT this fake
 * answers with no number, as a store that sends none.
 */
#include <stdint.h>
#include <string.h>
#include "fake.h"

#define PKG_BIT (1ull << 63)
#define BUNDLE_BIT (1ull << 62)

static int below(const char *path, const char *top)
{
	size_t n = strlen(top);
	return !strncmp(path, top, n) && (!path[n] || path[n] == '/');
}

/* ino.rs fnv: FNV-1a over the path, cut to 63 bits. */
static uint64_t fnv(const char *p)
{
	uint64_t h = 0xcbf29ce484222325ull;
	for (; *p; p++) h = (h ^ (unsigned char)*p) * 0x100000001b3ull;
	return h & ~PKG_BIT;
}

uint64_t fake_mount_ino(const char *path)
{
	if (below(path, "/pkg")) return PKG_BIT | fnv(path);
	return below(path, "/toolchains") ? BUNDLE_BIT | (fnv(path) & (BUNDLE_BIT - 1)) : 0;
}
