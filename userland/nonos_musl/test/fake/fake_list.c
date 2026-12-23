/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * LIST over fake_names, as vfs answers a rooted process (fake.h). The path
 * names a directory, normalized as capsule_vfs handlers/path does; a ".."
 * in it is refused EACCES, as the root gate refuses a rooted caller
 * (fs_gate/rooted.rs), which a string prefix narrowed one character at a
 * time reached. Without CHILDREN the answer is every name below the
 * directory, in the order stored, leaving out what does not fit
 * (store/fdtable/query.rs). With it, the children alone, in name order,
 * after the name sent, up to the first that does not fit (children.rs).
 * With LINKS, a link of the caller ends in a NUL (fake_list_marks.c).
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "fake.h"
#include "fake_links.h"

#define LIST_MAX 65536
int fake_list_no_pages, fake_list_stuck;

/* The directory `in` names, "" for the root; -1 when a component is "..". */
static int dir_of(const char *in, char *out)
{
	size_t o = 0;
	for (const char *p = in, *e; *p; p = e) {
		while (*p == '/') p++;
		for (e = p; *e && *e != '/'; e++);
		size_t l = e - p;
		if (l == 2 && !memcmp(p, "..", 2)) return -1;
		if (l && !(l == 1 && *p == '.')) out[o++] = '/', memcpy(out + o, p, l), o += l;
	}
	out[o] = 0;
	return 0;
}

static size_t put(unsigned char *body, size_t at, const char *a, size_t al, const char *b, size_t bl)
{
	if (al + bl > 255 || at + 1 + al + bl > LIST_MAX) return 0;
	body[at] = al + bl;
	memcpy(body + at + 1, a, al);
	memcpy(body + at + 1 + al, b, bl);
	return 1 + al + bl;
}

struct kid { const char *name; size_t len; int dir; };

static int by_name(const void *x, const void *y)
{
	const struct kid *a = x, *b = y;
	int c = memcmp(a->name, b->name, a->len < b->len ? a->len : b->len);
	return c ? c : (a->len > b->len) - (a->len < b->len);
}

long fake_list_names(const unsigned char *a, size_t alen, unsigned char *body, size_t *blen)
{
	char path[256], dir[256], after[256] = "";
	const unsigned char *t = a + 1 + a[0];
	size_t tl = alen - 1 - a[0], at = 0, nk = 0;
	int pages = tl && (t[0] & 1) && !fake_list_no_pages, marks = tl && (t[0] & 2);
	memcpy(path, a + 1, a[0]);
	path[a[0]] = 0;
	if (pages && tl > 1 && !fake_list_stuck) memcpy(after, t + 2, t[1]), after[t[1]] = 0;
	if (++fake_list_calls > 1000) return -5;    /* a listing that never ends */
	if (dir_of(path, dir)) return -13;
	size_t dl = strlen(dir);
	struct kid *kids = malloc(fake_nnames * sizeof *kids);
	if (!kids) return -12;
	for (size_t i = 0; i < fake_nnames; i++) {
		const char *n = fake_names[i], *c = n + dl + 1, *e;
		if (strncmp(n, dir, dl) || n[dl] != '/' || !*c) continue;
		if (!pages) { size_t w = put(body, at, n, strlen(n), "", marks && fake_list_mine(n, strlen(n))); at += w; continue; }
		for (e = c; *e && *e != '/'; e++);
		size_t k = 0;
		while (k < nk && (kids[k].len != (size_t)(e - c) || memcmp(kids[k].name, c, e - c))) k++;
		if (k == nk) kids[nk++] = (struct kid){ c, e - c, 0 };
		kids[k].dir |= *e == '/';
	}
	qsort(kids, nk, sizeof *kids, by_name);
	for (size_t k = 0; pages && k < nk; k++) {
		struct kid key = { after, strlen(after), 0 };
		if (by_name(&kids[k], &key) <= 0) continue;
		char entry[512];
		size_t el = (size_t)snprintf(entry, sizeof entry, "%s/%.*s%s", dir, (int)kids[k].len, kids[k].name, kids[k].dir ? "/" : "");
		size_t w = put(body, at, entry, el, "", marks && !kids[k].dir && fake_list_mine(entry, el));
		if (!w) break;
		at += w;
	}
	free(kids);
	*blen = at;
	return 0;
}
