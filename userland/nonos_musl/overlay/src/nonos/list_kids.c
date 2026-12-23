/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The children of a directory from LIST answers (list_kids.h). Asked with
 * LIST_LINKS, the store ends each link this process made in a NUL that the
 * length counts, and leaves out any name holding one, so a NUL inside a
 * name is no entry the store could have meant and is dropped here too
 * (capsule_vfs store/fdtable/shown.rs). Only the maker of a link follows
 * it, so to any other process it is listed as a plain name, a file.
 */
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include "nonos.h"
#include "list_kids.h"

static size_t kid_name(const unsigned char *e)
{
	return e[0] - (kid_kind(e) != KID_FILE);
}

/* A directory wins over a link or file of its name, as a name stored below
 * it says it is one. A link trades its mark for the '/', so only a file
 * grows, by the byte the caller left room for. */
static size_t make_dir(unsigned char *buf, size_t at, size_t len)
{
	size_t el = buf[at];
	if (kid_kind(buf + at) == KID_DIR) return len;
	if (kid_kind(buf + at) == KID_LINK) { buf[at + el] = '/'; return len; }
	memmove(buf + at + 1 + el + 1, buf + at + 1 + el, len - (at + 1 + el));
	buf[at + 1 + el] = '/';
	buf[at]++;
	return len + 1;
}

static size_t find(const unsigned char *buf, size_t len, const char *c, size_t cl)
{
	for (size_t at = 0; at < len; at += 1 + buf[at])
		if (kid_name(buf + at) == cl && !memcmp(buf + at + 1, c, cl)) return at;
	return (size_t)-1;
}

/* Each entry is "<dir>/<component>[/<more>][/ or NUL]", read and written
 * over the same buffer: an entry kept is never longer than the one it
 * came from, which held "<dir>/" too, so the write never passes the read. */
hidden size_t children(const char *dir, unsigned char *buf, size_t len)
{
	size_t dl = strlen(dir), in = 0, out = 0;
	if (dl == 1) dl = 0;            /* the root: names start "/" */
	while (in < len) {
		size_t l = buf[in];
		if (in + 1 + l > len) break;
		const char *name = (const char *)buf + in + 1;
		in += 1 + l;
		/* the mark is only ever last, so a NUL anywhere else is no name */
		int link = l && !name[l - 1];
		l -= link;
		if (memchr(name, 0, l)) continue;
		if (l < dl + 2 || memcmp(name, dir, dl) || name[dl] != '/') continue;
		const char *c = name + dl + 1;
		size_t rest = l - dl - 1, cl = 0;
		while (cl < rest && c[cl] != '/') cl++;
		if (!cl) continue;
		int kind = cl < rest ? KID_DIR : link ? KID_LINK : KID_FILE;
		size_t found = find(buf, out, c, cl);
		if (found != (size_t)-1) {
			if (kind == KID_DIR) out = make_dir(buf, found, out);
			continue;
		}
		memmove(buf + out + 1, c, cl);
		buf[out] = cl + (kind != KID_FILE);
		if (kind != KID_FILE) buf[out + 1 + cl] = kind == KID_DIR ? '/' : 0;
		out += 1 + buf[out];
	}
	return out;
}

hidden int listing_add(struct listing *k, const unsigned char *name, size_t nl, int kind)
{
	while (k->len + 2 + nl > k->cap) {
		unsigned char *g = realloc(k->buf, k->cap * 2);
		if (!g) return -ENOMEM;
		k->buf = g; k->cap *= 2;
	}
	size_t found = find(k->buf, k->len, (const char *)name, nl);
	if (found != (size_t)-1) {
		if (kind == KID_DIR) k->len = make_dir(k->buf, found, k->len);
		return 0;
	}
	k->buf[k->len] = nl + (kind != KID_FILE);
	memcpy(k->buf + k->len + 1, name, nl);
	if (kind != KID_FILE) k->buf[k->len + 1 + nl] = kind == KID_DIR ? '/' : 0;
	k->len += 1 + k->buf[k->len];
	return 0;
}
