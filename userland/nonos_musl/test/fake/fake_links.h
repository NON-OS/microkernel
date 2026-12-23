/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The symbolic links of the fake vfs (fake_links.c), served as capsule_vfs
 * serves SYMLINK, READLINK and a STAT at a link. fake.c hands every vfs
 * frame here first, with its own answer for the rest.
 */
#ifndef FAKE_LINKS_H
#define FAKE_LINKS_H

#include <stddef.h>
#include <stdint.h>

typedef int32_t fake_vfs_fn(uint16_t op, const unsigned char *pl, size_t plen, unsigned char *body,
                            size_t *blen);
int32_t fake_links_call(const unsigned char *tx, size_t tx_len, unsigned char *body, size_t *blen,
                        fake_vfs_fn *vfs);

/* No links; a link that process owner made, as another process would. */
void fake_links_reset(void);
void fake_link_of(const char *path, const char *target, uint32_t owner);
extern long fake_symlinks, fake_readlinks, fake_nofollow_stats;

#endif
