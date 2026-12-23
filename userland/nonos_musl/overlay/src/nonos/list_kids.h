/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The children of a directory as fd.c keeps them for readdir (list_kids.c):
 * one entry each, `<u8 len><name><kind>`, where the kind is a '/' for a
 * directory, a NUL for a link this process made, and nothing for a file.
 * A NUL is only ever that mark, as a listed name holding one is dropped.
 */
#ifndef NONOS_LIST_KIDS_H
#define NONOS_LIST_KIDS_H

#include <stddef.h>

/* The flags byte of LIST (capsule_vfs protocol/types.rs). */
#define LIST_CHILDREN 1
#define LIST_LINKS 2

enum { KID_FILE, KID_DIR, KID_LINK };

struct listing {
	unsigned char *buf;
	size_t len, cap;
};

/* e begins with its length byte, so its kind is its last byte. */
static inline int kid_kind(const unsigned char *e)
{
	return !e[0] ? KID_FILE : e[e[0]] == '/' ? KID_DIR : !e[e[0]] ? KID_LINK : KID_FILE;
}

#define children __nonos_list_children
#define listing_add __nonos_listing_add

/* Over buf itself, as an entry kept is never longer than its source: the
 * length of the children of dir that the LIST answer in buf names. */
size_t children(const char *dir, unsigned char *buf, size_t len);

/* Keep a child once in k, a directory if any sighting says so: 0 or -ENOMEM. */
int listing_add(struct listing *k, const unsigned char *name, size_t nl, int kind);

#endif
