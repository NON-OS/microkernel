/*
 * The anonymous mappings this library made and the protection each has
 * (map_table.c). MAP_FIXED over a live range and mprotect read it to tell
 * what they may change (map.c). Every caller holds the map lock.
 */
#ifndef NONOS_MAP_TABLE_H
#define NONOS_MAP_TABLE_H

#include <features.h>   /* hidden */
#include <stddef.h>
#include <stdint.h>

/* Room for this many ranges. A range the table has no room for is not
 * kept, so MAP_FIXED over it is refused and mprotect of it is ENOSYS:
 * never served on a guess. */
#define MAP_TABLE_MAX 1024

/* The map lock (map_lock.c): always taken, whether or not musl still
 * takes its own locks. */
hidden void __nonos_map_take(void);
hidden void __nonos_map_give(void);

/* 1 when [base, base + len) is covered end to end by kept ranges of one
 * origin (map_table.c): *origin is that origin and *prot their protection,
 * or -1 when they differ. 0 otherwise. */
hidden int __nonos_map_find(uintptr_t base, size_t len, int *prot, uint64_t *origin);
/* Whether any kept range shares a page with [base, base + len). */
hidden int __nonos_map_touches(uintptr_t base, size_t len);
/* Keep a range; origin 0 gives it an origin of its own. */
hidden void __nonos_map_add(uintptr_t base, size_t len, int prot, uint64_t origin);
/* Forget [base, base + len): a kept range keeps what lies outside it. */
hidden void __nonos_map_cut(uintptr_t base, size_t len);

#endif
