/*
 * A second thread maps and unmaps while the first replaces a range with
 * another protection, MkMunmap then MkMmap (map.c). The fake kernel holds
 * each unmap open for 2 ms and hands an allocator-chosen map the lowest free
 * pages, so a map that could run between the two calls lands in the hole and
 * the replace then fails. Every replace must answer its address and no map of
 * the second thread may fall inside the range. Under ThreadSanitizer the
 * table of map_table.c, read and written by both, shows any race.
 */
#define _GNU_SOURCE
#include <pthread.h>
#include <stdio.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_tests.h"
#include "map_util.h"

#define ROUNDS 40

static long range;
static int stop, inside, failed;

static void *mapper(void *arg)
{
	(void)arg;
	while (!__atomic_load_n(&stop, __ATOMIC_SEQ_CST)) {
		long q = mm(0, 2, RW, ANON);
		if (q < 0) { __atomic_store_n(&failed, 1, __ATOMIC_SEQ_CST); continue; }
		if (q < range + 2 * PG && range < q + 2 * PG) __atomic_store_n(&inside, 1, __ATOMIC_SEQ_CST);
		unmap_pages(q, 2);
	}
	return 0;
}

int map_fixed_hole_held(void)
{
	fake_arena_start();
	range = mm(0, 2, RW, ANON);
	CHECK(range == (long)fake_arena, "the range is not the lowest pages: %ld", range);
	fake_unmap_sleep_us(2000);
	pthread_t t;
	pthread_create(&t, 0, mapper, 0);
	long bad = 0;
	for (int i = 0; i < ROUNDS && !bad; i++) {
		long r = mm(range, 2, i % 2 ? RW : PROT_NONE, ANON | MAP_FIXED);
		if (r != range) bad = r;
	}
	__atomic_store_n(&stop, 1, __ATOMIC_SEQ_CST);
	pthread_join(t, 0);
	CHECK(!bad, "a replace answered %ld", bad);
	CHECK(!inside, "the other thread was handed pages of the range being replaced");
	CHECK(!failed, "a map of the other thread failed");
	return 0;
}

/* The same mapper while the first thread changes the protection of its
 * range back and forth (protect.c): under ThreadSanitizer the table,
 * changed by both, shows an mprotect made outside the map lock. */
int map_protect_while_mapping(void)
{
	fake_arena_start();
	range = mm(0, 2, RW, ANON);
	pthread_t t;
	pthread_create(&t, 0, mapper, 0);
	long bad = 0;
	for (int i = 0; i < ROUNDS * 5 && !bad; i++) bad = protect_pages(range, 2, i % 2 ? RW : PROT_READ);
	__atomic_store_n(&stop, 1, __ATOMIC_SEQ_CST);
	pthread_join(t, 0);
	CHECK(!bad, "an mprotect answered %ld", bad);
	CHECK(!inside && !failed, "the other thread was handed the range, or a map failed");
	return 0;
}
