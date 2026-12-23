/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * readdir of a directory of links over two LIST pages (overlay/src/nonos/
 * list_kids.c, fd.c list_dir): the next page is asked after the bare name
 * of the last child, and a directory on it wins over a link of its name.
 * The mark sits inside the length byte, so a page of LIST_FULL bytes with
 * links in it is still the last.
 */
#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "fake_links.h"
#include "link_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* Marked links "/p/l00000" on, then a file of a's, then `tail`: len bytes. */
static size_t fill(char *page, size_t len, const char *tail, size_t tl)
{
	size_t at = 0, r;
	for (int i = 0; at + 11 + tl + 26 <= len; i++) at += sprintf(page + at, "%c/p/l%05d", 10, i) + 1;
	r = len - at - tl;
	page[at] = r - 1;
	memcpy(page + at + 1, "/p/", 3);
	memset(page + at + 4, 'a', r - 4);
	memcpy(page + at + r, tail, tl);
	return len;
}

int list_link_pages(void)
{
	static char page[65536], seen[65536];
	static const char next[] = "\5/p/x/" "\4/p/z";
	fake_dir("/p");
	list_serve(0, page, fill(page, 65400, "\5/p/x\0" "\5/p/y/", 12));
	list_serve(1, next, sizeof next - 1);
	CHECK(list_kinds("/p", seen, sizeof seen, 0, 0) == 0, "readdir failed");
	CHECK(strstr(seen, "l00000=l ") && strstr(seen, " x=d y=d z=f "), "readdir saw \"...%s\"", seen + strlen(seen) - 40);
	CHECK(!fake_list_after_nul && !strcmp(fake_list_after, "y"), "the second page was asked after \"%s\"", fake_list_after);
	CHECK(fake_list_frames == 2, "the listing took %ld LIST calls, not 2", fake_list_frames);
	return 0;
}

int list_link_full(void)
{
	static char page[65536], seen[65536];
	fake_dir("/p");
	list_serve(0, page, fill(page, 65536 - 1 - 255, "", 0));
	CHECK(list_kinds("/p", seen, sizeof seen, 0, 0) == 0, "readdir failed");
	CHECK(strstr(seen, "l00000=l ") && strstr(seen, " aaaaaaaaaaa"), "readdir saw \"...%s\"", seen + strlen(seen) - 40);
	CHECK(fake_list_frames == 1, "a page at LIST_FULL took %ld LIST calls, not 1", fake_list_frames);
	return 0;
}
