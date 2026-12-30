/*
 * The table of kept ranges (overlay/src/nonos/map_table.c) alone, over
 * addresses it only records: a reservation committed a page at a time,
 * upwards as a JVM grows its heap and downwards as a stack grows, and the
 * holes of a half committed range filled, each kept in a few ranges, so
 * the table still has room for the ranges after them, and two reservations
 * side by side never joined. Before the pieces
 * were joined each took a range of its own: past 1024 the rest of the
 * reservation went unkept and MAP_FIXED over it was refused. A process of
 * more ranges than the first room (the heap of OCaml grows by thousands)
 * keeps every one, and a reservation cut among them keeps both parts.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include "map_table.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define PG 4096UL
#define BASE ((uintptr_t)1 << 40)
#define PAGES 2048UL
#define RW (PROT_READ | PROT_WRITE)

void __nonos_map_take(void) {}
void __nonos_map_give(void) {}
/* The room of the table, as map.c takes it from the kernel. */
static int rooms_out;
void *__nonos_map_room(size_t bytes) { rooms_out++; return calloc(1, bytes); }
void __nonos_map_unroom(void *at, size_t bytes) { (void)bytes; rooms_out--; free(at); }

/* Whether pages [from, to) of the reservation are kept as one origin, all
 * with prot. */
static int kept_as(unsigned long from, unsigned long to, int prot)
{
	int got = -2;
	uint64_t origin;
	return __nonos_map_find(BASE + from * PG, (to - from) * PG, &got, &origin) && got == prot;
}

/* Room left: whether n more ranges of their own are all kept. */
static int room_for(unsigned long n)
{
	uintptr_t at = BASE + 2 * PAGES * PG;
	for (unsigned long i = 0; i < n; i++) __nonos_map_add(at + 2 * i * PG, PG, RW, 0);
	int got;
	uint64_t origin;
	return __nonos_map_find(at + 2 * (n - 1) * PG, PG, &got, &origin);
}

static int map_table_up(void)
{
	__nonos_map_add(BASE, PAGES * PG, PROT_NONE, 0);
	for (unsigned long i = 0; i < PAGES - 1; i++) __nonos_map_reprot(BASE + i * PG, PG, RW);
	CHECK(kept_as(0, PAGES - 1, RW | MAP_KEPT), "the committed pages are not kept as one read-write run");
	CHECK(kept_as(PAGES - 1, PAGES, PROT_NONE), "the last page of the reservation is not kept");
	CHECK(room_for(MAP_TABLE_MAX - 4), "no room left after the commits");
	return 0;
}

static int map_table_down(void)
{
	__nonos_map_add(BASE, PAGES * PG, PROT_NONE, 0);
	for (unsigned long i = PAGES - 1; i > 0; i--) __nonos_map_reprot(BASE + i * PG, PG, RW);
	CHECK(kept_as(1, PAGES, RW | MAP_KEPT), "the committed pages are not kept as one read-write run");
	CHECK(kept_as(0, 1, PROT_NONE), "the first page of the reservation is not kept");
	CHECK(room_for(MAP_TABLE_MAX - 4), "no room left after the commits");
	return 0;
}

static int map_table_origins(void)
{
	/* Two reservations side by side, a page committed on each side of where
	 * they meet: two runs of two origins, never one. */
	__nonos_map_add(BASE, 10 * PG, PROT_NONE, 0);
	__nonos_map_add(BASE + 10 * PG, 10 * PG, PROT_NONE, 0);
	__nonos_map_reprot(BASE + 9 * PG, PG, RW);
	__nonos_map_reprot(BASE + 10 * PG, PG, RW);
	int got;
	uint64_t origin;
	CHECK(!__nonos_map_find(BASE + 9 * PG, 2 * PG, &got, &origin), "the pages of two reservations kept as one");
	CHECK(kept_as(9, 10, RW | MAP_KEPT) && kept_as(10, 11, RW | MAP_KEPT), "a committed page is not kept");
	return 0;
}

static int map_table_holes(void)
{
	/* Every other page, 400 ranges each side; then the holes between. */
	__nonos_map_add(BASE, PAGES * PG, PROT_NONE, 0);
	for (unsigned long i = 0; i < 800; i += 2) __nonos_map_reprot(BASE + i * PG, PG, RW);
	for (unsigned long i = 1; i < 799; i += 2) __nonos_map_reprot(BASE + i * PG, PG, RW);
	CHECK(kept_as(0, 799, RW | MAP_KEPT), "the filled pages are not kept as one read-write run");
	CHECK(room_for(MAP_TABLE_MAX - 4), "no room left after the holes were filled");
	return 0;
}

static int map_table_many(void)
{
	/* Three times the first room of ranges of their own, a page apart, then
	 * a reservation cut in its middle as MAP_FIXED of another protection
	 * cuts it (map.c remap): every range kept, both parts of the cut. */
	unsigned long many = 3UL * MAP_TABLE_MAX;
	uintptr_t far = BASE + 4 * PAGES * PG;
	for (unsigned long i = 0; i < many; i++) __nonos_map_add(far + 2 * i * PG, PG, RW, 0);
	__nonos_map_add(BASE, 32 * PG, PROT_NONE, 0);
	int got;
	uint64_t origin, kept_origin;
	CHECK(__nonos_map_find(BASE, 32 * PG, &got, &kept_origin), "the reservation after the ranges is not kept");
	__nonos_map_cut(BASE + 8 * PG, 8 * PG);
	__nonos_map_add(BASE + 8 * PG, 8 * PG, RW, kept_origin);
	CHECK(kept_as(16, 32, PROT_NONE), "the part above the cut is not kept");
	CHECK(kept_as(8, 16, RW), "the cut part mapped again is not kept");
	for (unsigned long i = 0; i < many; i++)
		CHECK(__nonos_map_find(far + 2 * i * PG, PG, &got, &origin), "range %lu of %lu not kept", i, many);
	CHECK(rooms_out == 1, "%d rooms held, the room before the last given back is", rooms_out);
	return 0;
}

static const struct { const char *name; int (*fn)(void); } tests[] = {
	{ "map_table_up", map_table_up },
	{ "map_table_down", map_table_down },
	{ "map_table_origins", map_table_origins },
	{ "map_table_holes", map_table_holes },
	{ "map_table_many", map_table_many },
	{ 0, 0 },
};

int main(int argc, char **argv)
{
	for (int i = 0; tests[i].name; i++) {
		if (argc < 2 || strcmp(argv[1], tests[i].name)) continue;
		int r = tests[i].fn();
		printf("%s %s\n", r ? "FAIL" : "PASS", tests[i].name);
		return r;
	}
	return 2;
}
