/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The flags byte of LIST as capsule_vfs server/handlers/list.rs reads it:
 * an unknown bit, or a name after LINKS alone, is EINVAL, and an old
 * server knows no LINKS. The links of fake_links.c are listed below their
 * directory to every caller, as store/fdtable/children.rs lists them, and
 * end in a NUL that the length counts only for their maker, when asked
 * (store/fdtable/shown.rs). A name after which a page begins that holds a
 * NUL is counted, since the store reads it as a name and pages wrong. The
 * first two pages can be set whole, to answer what no store would.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "fake_links.h"

int fake_list_old;
long fake_list_frames, fake_list_after_nul;
char fake_list_after[256];
const unsigned char *fake_list_page[2];
size_t fake_list_page_len[2];

int fake_list_mine(const char *path, size_t len)
{
	const char *p;
	for (int i = 0, mine; (p = fake_link_nth(i, &mine)); i++)
		if (mine && strlen(p) == len && !memcmp(p, path, len)) return 1;
	return 0;
}

int32_t fake_list_marks(const unsigned char *tx, size_t tx_len, unsigned char *body, size_t *blen,
                        fake_vfs_fn *vfs)
{
	const unsigned char *pl = tx + 20, *a = pl + 4, *t = a + 1 + a[0];
	size_t plen = tx_len - 20, tl = plen - 5 - a[0], dl = a[0];
	int flags = tl ? t[0] : 0, mine;
	char dir[256], *after = fake_list_after;
	fake_list_frames++, *blen = 0, after[0] = 0;
	if (flags & ~(fake_list_old ? 1 : 3) || (flags == 2 && tl > 1)) return -EINVAL;
	if ((flags & 1) && tl > 1) {
		fake_list_after_nul += !!memchr(t + 2, 0, t[1]);
		snprintf(after, sizeof fake_list_after, "%.*s", t[1], (const char *)t + 2);
	}
	if (fake_list_frames <= 2 && fake_list_page[fake_list_frames - 1]) {
		*blen = fake_list_page_len[fake_list_frames - 1];
		return memcpy(body, fake_list_page[fake_list_frames - 1], *blen), 0;
	}
	int32_t st = vfs(6, pl, plen, body, blen);
	if (st) return st;
	memcpy(dir, a + 1, dl);
	while (dl && dir[dl - 1] == '/') dl--;
	dir[dl] = 0;
	const char *p;
	for (int i = 0; (p = fake_link_nth(i, &mine)); i++) {
		const char *c = p + dl + 1;
		if (strncmp(p, dir, dl) || p[dl] != '/') continue;
		if ((flags & 1) && (strchr(c, '/') || strcmp(c, after) <= 0)) continue;
		size_t l = strlen(p), m = mine && (flags & 2);
		if (*blen + 1 + l + m > 65536) break;
		body[*blen] = l + m;
		memcpy(body + *blen + 1, p, l);
		if (m) body[*blen + 1 + l] = 0;
		*blen += 1 + l + m;
	}
	return 0;
}
