/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Symbolic links (links.c, link_stat.c), for the system calls of fd.c.
 */
#ifndef NONOS_LINKS_H
#define NONOS_LINKS_H

#include <stddef.h>

struct kstat;

/* symlinkat and readlinkat: 0, a count, or -errno, as Linux answers. */
long __nonos_symlinkat(const char *target, int dirfd, const char *upath);
long __nonos_readlinkat(int dirfd, const char *upath, char *buf, size_t size);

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
