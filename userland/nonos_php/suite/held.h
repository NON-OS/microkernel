/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The NAME.case files of the pack, held in the program instead of written
 * under the work directory. Written out, the 6936 of them and the 220 other
 * names passed the 2048 names the vfs lets one client create
 * (NAMES_PER_OWNER, userland/capsule_vfs/src/store/fdtable/budget.rs), a
 * cap no memory size changes, and the unpack ended in ENOSPC. Their
 * directories are still made, as the scripts of a case are written there
 * (case.h). unpack.h asks hold_case for each file through UNPACK_HELD.
 * Included by runner.c before cases.h and unpack.h.
 */
#define MAX_HELD 8192

struct held {
	char name[120]; /* NAME.case, in the order of the pack */
	const unsigned char *at;
	unsigned long size;
};
static struct held held[MAX_HELD];
static int n_held;

/* 1 with NAME (and its SIZE bytes AT) held, 0 for a file to write, -1 with
 * errno set. The pack is sorted by name (tools/nonos_php/pack.py), so the
 * table is too, and find_case searches it by halves; one out of order is
 * refused rather than lost to a search. */
static int hold_case(const char *name, const unsigned char *at, unsigned long size)
{
	size_t n = strlen(name);
	if (n < 5 || strcmp(name + n - 5, ".case")) return 0;
	struct held *h = &held[n_held];
	if (n_held == MAX_HELD || n >= sizeof h->name) return errno = ENOSPC, -1;
	memcpy(h->name, name, n + 1);
	if (n_held && strcmp(held[n_held - 1].name, h->name) >= 0) return errno = EINVAL, -1;
	h->at = at;
	h->size = size;
	n_held++;
	return 1;
}
#define UNPACK_HELD hold_case

static int held_order(const void *key, const void *h)
{
	return strcmp(key, ((const struct held *)h)->name);
}

/* The held case NAME, or 0. */
static const struct held *find_case(const char *name)
{
	char key[sizeof held->name];
	if ((size_t)snprintf(key, sizeof key, "%s.case", name) >= sizeof key) return 0;
	return bsearch(key, held, (size_t)n_held, sizeof *held, held_order);
}
