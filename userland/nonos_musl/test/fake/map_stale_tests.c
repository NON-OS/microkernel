/*
 * Ranges the library kept that a thread unmaps without munmap: a detached
 * thread frees its own stack by MkMunmap straight (__unmapself.s). It
 * forgets them first (__nonos_map_forget), and a later map the kernel
 * gives at that address drops any it still kept, so a kept range never
 * speaks for memory that is no longer mapped or is mapped anew.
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
	/* q is writable: mprotect has nothing it may change there. */
	CHECK(protect_pages(q, 2, RW) == -ENOSYS, "mprotect took q for the PROT_NONE range it replaced");
	CHECK(pages_hold(q, 2, 0x5c), "the contents of q are gone");
	return 0;
}
