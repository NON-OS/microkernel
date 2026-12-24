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

/* The path buffer of the link at p, 256 bytes to rename it in or empty to
 * drop it, its target 256 bytes on, and whether this process made it; 0
 * for no link there. */
char *fake_link_find(const char *p, int *mine);
/* The path of link i, and whether this process made it; 0 past the last. */
const char *fake_link_nth(int i, int *mine);
/* The modified, accessed and birth times of the link at p, or 0. */
uint64_t *fake_link_times(const char *p);

/* LIST with its flags byte as capsule_vfs reads it, links marked for their
 * maker (fake_list_marks.c); an old server refuses LINKS EINVAL. */
int32_t fake_list_marks(const unsigned char *tx, size_t tx_len, unsigned char *body, size_t *blen,
                        fake_vfs_fn *vfs);
extern int fake_list_old;
extern long fake_list_frames, fake_list_after_nul;
extern char fake_list_after[256];   /* the name the last page was asked after */
extern const unsigned char *fake_list_page[2];   /* the first two answers, when set */
extern size_t fake_list_page_len[2];
int fake_list_mine(const char *path, size_t len);

/* OPEN, SETTIMES, UNLINK, RENAME and RMDIR at a link (fake_link_moves.c). */
int32_t fake_link_moves(const unsigned char *tx, size_t tx_len, unsigned char *body, size_t *blen,
                        fake_vfs_fn *vfs);
extern long fake_link_unlinks;   /* the links UNLINK took away */

#endif
