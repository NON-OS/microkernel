/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * OPEN, SETTIMES, UNLINK, RENAME and RMDIR at a link of the fake vfs. OPEN
 * and SETTIMES follow it for its maker, as STAT does (fake_links.c); OPEN
 * asked not to follow is ELOOP, and SETTIMES sets the link itself for its
 * maker (store/fdtable/link_times.rs); the others act on the link itself
 * (capsule_vfs server/link_rules.rs refuse_at_link): UNLINK takes the
 * link away, whoever made it (store/fdtable/unlink.rs), RENAME
 * moves it for its maker alone, EACCES to any other (server/link_walk.rs),
 * a rename onto a link replaces it, and RMDIR is ENOTDIR
 * (store/fdtable/rmdir.rs). Any other path goes on to the store of fake.c.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "fake_links.h"

long fake_link_unlinks;

int32_t fake_link_moves(const unsigned char *tx, size_t tx_len, unsigned char *body, size_t *blen,
                        fake_vfs_fn *vfs)
{
	uint16_t op, flags;
	const unsigned char *a = tx + 24, *b = a + 1 + a[0];
	char path[256], to[256], *l;
	int mine, other;
	memcpy(&op, tx + 6, 2), memcpy(&flags, tx + 8, 2);
	snprintf(path, sizeof path, "%.*s", a[0], (const char *)a + 1);
	snprintf(to, sizeof to, "%.*s", op == 10 ? b[0] : 0, (const char *)b + 1);
	if (!(l = fake_link_find(path, &mine))) {
		char *there = op == 10 ? fake_link_find(to, &other) : 0;
		if (there && !other) return -EACCES;
		int32_t rc = vfs(op, tx + 20, tx_len - 20, body, blen);
		if (there && rc >= 0) there[0] = 0;
		return rc;
	}
	*blen = 0;
	if (op == 1 && (flags & 1)) return -ELOOP;
	if (op == 27 && (flags & 1)) {
		uint64_t w[2], *t = fake_link_times(path);
		if (!mine) return -EACCES;
		memcpy(w, b, 16);
		if (w[0] != UINT64_MAX) t[1] = w[0];
		if (w[1] != UINT64_MAX) t[0] = w[1];
		return 0;
	}
	if (op == 1 || op == 27) {
		unsigned char pl[600];
		char *t = l + 256;
		size_t n = t[0] == '/' ? (size_t)snprintf(to, sizeof to, "%s", t)
		                       : (size_t)snprintf(to, sizeof to, "%.*s/%s", (int)(strrchr(path, '/') - path), path, t);
		if (!mine) return -EACCES;
		memcpy(pl, tx + 20, 4);
		pl[4] = n;
		memcpy(pl + 5, to, n);
		memcpy(pl + 5 + n, b, tx_len - (b - tx));
		return vfs(op, pl, 5 + n + tx_len - (b - tx), body, blen);
	}
	if (op == 11) return -ENOTDIR;
	if (op == 9) return fake_link_unlinks++, l[0] = 0, 0;
	if (!mine) return -EACCES;
	char *there = fake_link_find(to, &other);
	if (there) there[0] = 0;
	snprintf(l, 256, "%s", to);
	return 0;
}
