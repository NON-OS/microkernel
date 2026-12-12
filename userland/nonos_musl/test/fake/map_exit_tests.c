/*
 * The map lock after the thread leaving is the last but one. pthread_exit
 * of musl sets need_locks to -1 before __unmapself, and the first LOCK after
 * that turns locking off for good; the forget of its stack ranges
 * (__nonos_map_forget) then runs while the other thread maps. The map lock
 * (map_lock.c) must hold the forget off all the same. include/lock.h plays
 * need_locks as musl reads it (fake_need_locks).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <time.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_tests.h"
#include "map_util.h"

#define ROUNDS 200

extern volatile int fake_need_locks;
void __nonos_map_forget(uintptr_t addr, size_t len);
void __nonos_map_take(void), __nonos_map_give(void);

static long range;
static int forgotten;

static void *leaver(void *arg)
{
	(void)arg;
	__nonos_map_forget(range, 2 * PG);
	__atomic_store_n(&forgotten, 1, __ATOMIC_SEQ_CST);
	return 0;
}

int map_lock_last_thread(void)
{
	fake_arena_start();
	range = mm(0, 2, PROT_NONE, ANON);
	fake_need_locks = -1;
	__nonos_map_take();
	pthread_t t;
	pthread_create(&t, 0, leaver, 0);
	nanosleep(&(struct timespec){ 0, 50000000 }, 0);
	int early = __atomic_load_n(&forgotten, __ATOMIC_SEQ_CST);
	__nonos_map_give();
	pthread_join(t, 0);
	fake_need_locks = 1;
	CHECK(!early, "the forget ran while the map lock was held");
	CHECK(forgotten, "the forget never ran");
	/* Forgotten: MAP_FIXED over it is a fresh map the kernel refuses. */
	CHECK(mm(range, 2, RW, ANON | MAP_FIXED) == -ENOMEM, "the range is still kept");
	return 0;
}

static void *forgetter(void *arg)
{
	(void)arg;
	for (int i = 0; i < ROUNDS; i++) __nonos_map_forget(range + 8 * PG, 2 * PG);
	return 0;
}

int map_forget_while_mapping(void)
{
	fake_arena_start();
	range = mm(0, 2, RW, ANON);
	fake_need_locks = -1;
	pthread_t t;
	pthread_create(&t, 0, forgetter, 0);
	long bad = 0;
	for (int i = 0; i < ROUNDS && !bad; i++) {
		long q = mm(0, 2, RW, ANON);
		if (q < 0 || unmap_pages(q, 2)) bad = q < 0 ? q : -1;
	}
	pthread_join(t, 0);
	fake_need_locks = 1;
	CHECK(!bad, "a map or unmap of the main thread answered %ld", bad);
	return 0;
}
