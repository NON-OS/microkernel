/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Symbolic links (links.c), for the system calls of fd.c.
 */
#ifndef NONOS_LINKS_H
#define NONOS_LINKS_H

#include <stddef.h>

/* symlinkat and readlinkat: 0, a count, or -errno, as Linux answers. */
long __nonos_symlinkat(const char *target, int dirfd, const char *upath);
long __nonos_readlinkat(int dirfd, const char *upath, char *buf, size_t size);

#endif
