/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Symbolic links (links.c, link_stat.c) and hard links (hard_link.c,
 * hard_link_place.c), for the system calls of fd.c.
 */
#ifndef NONOS_LINKS_H
#define NONOS_LINKS_H

#include <stddef.h>

struct kstat;

/* symlinkat and readlinkat: 0, a count, or -errno, as Linux answers. */
long __nonos_symlinkat(const char *target, int dirfd, const char *upath);
long __nonos_readlinkat(int dirfd, const char *upath, char *buf, size_t size);

/* link and linkat (hard_link.c): -errno, as Linux answers with no hard links. */
long __nonos_linkat(int olddirfd, const char *old, int newdirfd, const char *new, int flags);

/* hard_link_place.c: where the file a stat of path answered k for lives
 * (outside the vfs: a device of this library, a pipe, a socket), and the
 * answer of a link to a free name in a folder on mount at. */
enum nonos_mount { NONOS_M_STORE, NONOS_M_TOOLCHAINS, NONOS_M_PKG, NONOS_M_OTHER };
enum nonos_mount __nonos_link_mount(const struct kstat *k, const char *path);
long __nonos_link_place(enum nonos_mount from, enum nonos_mount at, const char *to);

/* Whether this process has asked for a link: only its maker ever sees one. */
int __nonos_links_made(void);
void __nonos_links_note(void);

/* lstat of the resolved path: 0 with k filled when a link of this process
 * stands there, else 1 and the caller stats the path as it would. */
int __nonos_lstat_link(const char *path, struct kstat *k);

/* Whether a link of this process stands at the resolved path: the calls
 * that act on a link itself (unlink, rename, O_NOFOLLOW) ask it first. */
int __nonos_is_link(const char *path);

#endif
