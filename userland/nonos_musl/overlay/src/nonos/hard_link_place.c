/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Where a name lives, as the vfs mounts them, and what a link of a source
 * on one mount to a free name answers there (hard_link.c). link sends the
 * vfs nothing but stats, so the mount is read from what a stat answers.
 */
#include <errno.h>
#include <stdint.h>
#include <string.h>
#include <sys/stat.h>
#include "kstat.h"
#include "nonos.h"
#include "links.h"

/* capsule_vfs store/fdtable/ino.rs: a /pkg entry has bit 63 of its number
 * set, a /toolchains entry bit 62; the counter of the store reaches
 * neither. The number names the file a stat landed on, so a link followed
 * on the way, last or not, is placed where it leads. */
#define PKG_BIT (1ull << 63)
#define BUNDLE_BIT (1ull << 62)

/* Whether path is top or below it, by whole components, as capsule_vfs
 * store/toolchains.rs `under` reads /toolchains. */
static int below(const char *path, const char *top)
{
	size_t n = strlen(top);
	return !strncmp(path, top, n) && (!path[n] || path[n] == '/');
}

/* The number fd.c gives a file when the vfs sends none (path_ino). */
static uint64_t path_ino(const char *p)
{
	uint64_t h = 1469598103934665603ull;
	for (; *p; p++) h = (h ^ (unsigned char)*p) * 1099511628211ull;
	return h ? h : 1;
}

hidden enum nonos_mount __nonos_link_mount(const struct kstat *k, const char *path)
{
	/* A device of this library never reaches the vfs (fd.c devices). */
	if (S_ISCHR(k->st_mode)) return NONOS_M_OTHER;
	/* With no number from the vfs, the path is all there is to go by. */
	if (k->st_ino == path_ino(path)) {
		if (below(path, "/toolchains")) return NONOS_M_TOOLCHAINS;
		return below(path, "/pkg") ? NONOS_M_PKG : NONOS_M_STORE;
	}
	if (k->st_ino & PKG_BIT) return NONOS_M_PKG;
	return k->st_ino & BUNDLE_BIT ? NONOS_M_TOOLCHAINS : NONOS_M_STORE;
}

/* In the order of Linux once the new name is free, with at the mount of
 * the folder it would stand in: EROFS for a read-only mount (the answer the
 * vfs gate gives every write to /toolchains), EXDEV across mounts, then
 * EACCES in a tree the vfs refuses every create in (capsule_vfs
 * server/handlers/path/is_read_only.rs), and EPERM, the answer of a file
 * system with no hard links. */
hidden long __nonos_link_place(enum nonos_mount from, enum nonos_mount at, const char *to)
{
	if (at == NONOS_M_TOOLCHAINS) return -EROFS;
	if (from != at) return -EXDEV;
	if (below(to, "/capsules") || below(to, "/etc/nonos-recon") || below(to, "/pkg")) return -EACCES;
	return -EPERM;
}
