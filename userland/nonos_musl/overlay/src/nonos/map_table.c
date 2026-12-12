/*
 * The ranges this library mapped, each with its protection (map_table.h).
 * A plain array: the callers hold the map lock (map_lock.c), and a lookup
 * walks it. Each kept range carries the origin of the MkMmap range it came from,
 * and a piece cut from it or mapped again in its place keeps it, so ranges
 * of one origin that meet end to end lie inside that one MkMmap range:
 * what the kernel gives back in part and lets be mapped again at its
 * address (src/process/mmap_va/release.rs, reserve.rs).
 */
#include <stddef.h>
#include <stdint.h>
#include "nonos.h"
#include "map_table.h"

static struct { uintptr_t base; size_t len; int prot; uint64_t origin; } maps[MAP_TABLE_MAX];
/* 64 bits: at one map a nanosecond it would take centuries to come round
 * to an origin a live range still holds. */
static uint64_t origins;

/* The kept range holding address a, or -1. */
static int holding(uintptr_t a)
{
	for (int i = 0; i < MAP_TABLE_MAX; i++)
		if (maps[i].len && a >= maps[i].base && a - maps[i].base < maps[i].len) return i;
	return -1;
}

hidden int __nonos_map_find(uintptr_t base, size_t len, int *prot, uint64_t *origin)
{
	int i = holding(base);
	if (i < 0) return 0;
	*prot = maps[i].prot;
	*origin = maps[i].origin;
	for (uintptr_t at = maps[i].base + maps[i].len; at < base + len; at = maps[i].base + maps[i].len) {
		i = holding(at);
		if (i < 0 || maps[i].origin != *origin) return 0;
		if (maps[i].prot != *prot) *prot = -1;
	}
	return 1;
}

hidden int __nonos_map_touches(uintptr_t base, size_t len)
{
	for (int i = 0; i < MAP_TABLE_MAX; i++)
		if (maps[i].len && base < maps[i].base + maps[i].len && maps[i].base < base + len) return 1;
	return 0;
}

hidden void __nonos_map_add(uintptr_t base, size_t len, int prot, uint64_t origin)
{
	for (int i = 0; i < MAP_TABLE_MAX; i++) {
		if (maps[i].len) continue;
		maps[i].base = base;
		maps[i].len = len;
		maps[i].prot = prot;
		maps[i].origin = origin ? origin : ++origins;
		return;
	}
}

hidden void __nonos_map_cut(uintptr_t base, size_t len)
{
	uintptr_t end = base + len;
	for (int i = 0; i < MAP_TABLE_MAX; i++) {
		uintptr_t rb = maps[i].base, re = rb + maps[i].len;
		if (!maps[i].len || end <= rb || re <= base) continue;
		maps[i].len = rb < base ? base - rb : 0;      /* the part below stays */
		if (end < re) __nonos_map_add(end, re - end, maps[i].prot, maps[i].origin);   /* the part above */
	}
}
