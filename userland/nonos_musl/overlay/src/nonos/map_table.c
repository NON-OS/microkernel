/*
 * The ranges this library mapped, each with its protection (map_table.h).
 * A plain array: the callers hold the map lock (map_lock.c), and a lookup
 * walks it. It starts with room for MAP_TABLE_MAX ranges and doubles when
 * full, into memory taken straight from the kernel (__nonos_map_room of
 * map.c), which the table itself never keeps, so a process of many
 * mappings keeps every one of them. Each kept range carries the origin of the MkMmap range it came from,
 * and a piece cut from it or mapped again in its place keeps it, so ranges
 * of one origin that meet end to end lie inside that one MkMmap range:
 * what the kernel gives back in part and lets be mapped again at its
 * address (src/process/mmap_va/release.rs, reserve.rs).
 */
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "nonos.h"
#include "map_table.h"

typedef struct { uintptr_t base; size_t len; int prot; uint64_t origin; } kept_range;
static kept_range first[MAP_TABLE_MAX];
static kept_range *maps = first;
static int cap = MAP_TABLE_MAX;

/* Twice the room, the kept ranges where they were; 0 when the kernel gave
 * none, and the table stays as it was. */
static int grow(void)
{
	int more = cap * 2;
	kept_range *bigger = __nonos_map_room(more * sizeof *bigger);
	if (!bigger) return 0;
	memcpy(bigger, maps, cap * sizeof *bigger);
	memset(bigger + cap, 0, (more - cap) * sizeof *bigger);
	if (maps != first) __nonos_map_unroom(maps, cap * sizeof *maps);
	maps = bigger;
	cap = more;
	return 1;
}
/* 64 bits: at one map a nanosecond it would take centuries to come round
 * to an origin a live range still holds. */
static uint64_t origins;

/* The kept range holding address a, or -1. */
static int holding(uintptr_t a)
{
	for (int i = 0; i < cap; i++)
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
	for (int i = 0; i < cap; i++)
		if (maps[i].len && base < maps[i].base + maps[i].len && maps[i].base < base + len) return 1;
	return 0;
}

/* Join [base, base + len) to the kept ranges of origin and prot that meet
 * it end to end, one below, one above or both: 1 when it joined. A JVM
 * commits its heap a piece at a time inside one reservation, and a piece
 * kept alone each time would fill the table. */
static int join(uintptr_t base, size_t len, int prot, uint64_t origin)
{
	int below = -1, above = -1;
	for (int i = 0; i < cap; i++) {
		if (!maps[i].len || maps[i].origin != origin || maps[i].prot != prot) continue;
		if (maps[i].base + maps[i].len == base) below = i;
		else if (maps[i].base == base + len) above = i;
	}
	if (below >= 0 && above >= 0) {
		maps[below].len += len + maps[above].len;
		maps[above].len = 0;
	} else if (below >= 0) {
		maps[below].len += len;
	} else if (above >= 0) {
		maps[above].base = base;
		maps[above].len += len;
	}
	return below >= 0 || above >= 0;
}

hidden void __nonos_map_add(uintptr_t base, size_t len, int prot, uint64_t origin)
{
	if (origin && join(base, len, prot, origin)) return;
	int i = 0;
	while (i < cap && maps[i].len) i++;
	if (i == cap && !grow()) return;
	maps[i].base = base;
	maps[i].len = len;
	maps[i].prot = prot;
	maps[i].origin = origin ? origin : ++origins;
}

hidden void __nonos_map_cut(uintptr_t base, size_t len)
{
	uintptr_t end = base + len;
	for (int i = 0; i < cap; i++) {
		uintptr_t rb = maps[i].base, re = rb + maps[i].len;
		if (!maps[i].len || end <= rb || re <= base) continue;
		maps[i].len = rb < base ? base - rb : 0;      /* the part below stays */
		if (end < re) __nonos_map_add(end, re - end, maps[i].prot, maps[i].origin);   /* the part above */
	}
}

/* The parts of kept ranges inside [base, base + len) marked MAP_KEPT, with
 * the protection prot, or with their own when prot is -1 (map_table.h). */
static void mark(uintptr_t base, size_t len, int prot)
{
	uintptr_t end = base + len;
	for (int i = 0; i < cap; i++) {
		uintptr_t rb = maps[i].base, re = rb + maps[i].len;
		int was = maps[i].prot, now = (prot < 0 ? was : prot) | MAP_KEPT;
		if (!maps[i].len || end <= rb || re <= base || (was & ~MAP_KEPT) == prot || was == now) continue;
		uintptr_t lo = rb > base ? rb : base, hi = re < end ? re : end;
		uint64_t origin = maps[i].origin;
		maps[i].len = lo - rb;                        /* the part below stays */
		__nonos_map_add(lo, hi - lo, now, origin);
		if (hi < re) __nonos_map_add(hi, re - hi, was, origin);   /* the part above */
	}
}

hidden void __nonos_map_reprot(uintptr_t base, size_t len, int prot) { mark(base, len, prot); }
hidden void __nonos_map_keep(uintptr_t base, size_t len) { mark(base, len, -1); }
