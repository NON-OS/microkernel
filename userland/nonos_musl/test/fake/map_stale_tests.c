/*
 * Ranges the library kept that a thread unmaps without munmap: a detached
 * thread frees its own stack by MkMunmap straight (__unmapself.s). It
 * forgets them first (__nonos_map_forget), and a later map the kernel
 * gives at that address drops any it still kept, so a kept range never
 * speaks for memory that is no longer mapped or is mapped anew. Nor for
 * pages an mprotect changed in part before the kernel answered ENOMEM
 * (protect.c): they are marked kept, so MAP_FIXED maps them afresh.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_tests.h"
#include "map_util.h"

void __nonos_map_forget(uintptr_t addr, size_t len);

int map_fixed_forgotten(void)
{
	fake_arena_start();
	long p = mm(0, 2, PROT_NONE, ANON);
	__nonos_map_forget(p, 2 * PG);
	CHECK(__nonos_trap(MK_MUNMAP, p, 2 * PG, 0, 0, 0, 0) == 0, "the unmap of the stack");
	/* Nothing is mapped there now: MAP_FIXED maps it, it does not keep it. */
	CHECK(mm(p, 2, PROT_NONE, ANON | MAP_FIXED) == p, "MAP_FIXED where the stack was");
	CHECK(fake_page_at(page_of(p)).mapped, "answered, yet nothing is mapped there");
	return 0;
}

int map_fixed_stale_dropped(void)
{
	fake_arena_start();
	long p = mm(0, 2, PROT_NONE, ANON);
	CHECK(__nonos_trap(MK_MUNMAP, p, 2 * PG, 0, 0, 0, 0) == 0, "an unmap the library does not see");
	long q = mm(0, 2, RW, ANON);
	CHECK(q == p, "the fake gave %ld, not the free range %ld", q, p);
	memset((void *)q, 0x5c, 2 * PG);
	/* q is written: execute is not mapped afresh over it, as over PROT_NONE. */
	CHECK(protect_pages(q, 2, PROT_READ | PROT_EXEC) == -EACCES, "mprotect took q for the PROT_NONE range it replaced");
	CHECK(pages_hold(q, 2, 0x5c), "the contents of q are gone");
	return 0;
}

int map_protect_part(void)
{
	fake_arena_start();
	long p = mm(0, 2, RW, ANON);
	fake_protect_part_next(1);
	CHECK(protect_pages(p, 2, PROT_READ) == -ENOMEM, "the kernel stopped after the first page");
	CHECK(fake_page_at(page_of(p)).prot == PROT_READ && fake_page_at(page_of(p) + 1).prot == RW, "the part");
	/* The first page is read only now: zeroed in place, it would fault. */
	CHECK(mm(p, 2, RW, ANON | MAP_FIXED) == p && fake_unmaps() == 1, "MAP_FIXED did not map afresh");
	CHECK(fake_page_at(page_of(p)).prot == RW && fake_page_at(page_of(p)).fresh == 2, "the first page");
	return 0;
}
