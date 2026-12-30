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

/* Or'd into the protection of a range MkMprotect changed or may have
 * changed (protect.c): it holds what it held before, so it is not known
 * zero, and MAP_FIXED of the same protection over it maps it afresh
 * instead of keeping it. */
#define MAP_KEPT 0x1000

/* Room for this many ranges at first; a full table doubles (map_table.c).
 * Only when the kernel gives no room for that is a range not kept, and
 * then MAP_FIXED over it is refused, never served on a guess, and mprotect
 * of it goes to MkMprotect as is (protect.c), which refuses execute gained
 * where the table would have mapped it afresh. */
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
/* Keep a range; origin 0 gives it an origin of its own, any other joins it
 * to the kept ranges of that origin and protection it meets end to end. */
hidden void __nonos_map_add(uintptr_t base, size_t len, int prot, uint64_t origin);
/* Forget [base, base + len): a kept range keeps what lies outside it. */
hidden void __nonos_map_cut(uintptr_t base, size_t len);
/* Give the parts of kept ranges inside [base, base + len) the protection
 * prot | MAP_KEPT, each keeping its origin; a part that has prot already
 * stays as it is. */
hidden void __nonos_map_reprot(uintptr_t base, size_t len, int prot);
/* Mark the parts of kept ranges inside [base, base + len) MAP_KEPT, their
 * protection as it was: after ENOMEM of MkMprotect, which may have changed
 * the pages before the one it stopped at, what they hold and their
 * protection are not known, so MAP_FIXED over them maps afresh. */
hidden void __nonos_map_keep(uintptr_t base, size_t len);
/* [addr, addr + len), kept ranges of one origin, unmapped and mapped again
 * zeroed with prot (map.c). */
hidden long __nonos_map_remap(uintptr_t addr, size_t len, int prot, uint64_t origin);

/* Memory for the table itself, straight from the kernel and never kept in
 * it (map.c), and its return; 0 when the kernel gives none. */
hidden void *__nonos_map_room(size_t bytes);
hidden void __nonos_map_unroom(void *at, size_t bytes);

#endif
