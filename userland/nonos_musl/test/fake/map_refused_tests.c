/*
 * MAP_FIXED over a live range map.c cannot replace truthfully, against the
 * arena of the fake kernel (fake_mem.c): each is refused with the errno
 * Linux gives for that refusal, and the memory there keeps what it held.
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

int map_fixed_noreplace(void)
{
	fake_arena_start();
	long p = mm(0, 2, RW, ANON);
	memset((void *)p, 0x33, 2 * PG);
	CHECK(mm(p, 1, RW, ANON | MAP_FIXED_NOREPLACE) == -EEXIST, "MAP_FIXED_NOREPLACE over a live range");
	CHECK(mm(p, 1, RW, ANON | MAP_FIXED | MAP_FIXED_NOREPLACE) == -EEXIST, "with MAP_FIXED too");
	CHECK(pages_hold(p, 2, 0x33) && !fake_unmaps(), "the range changed");
	return 0;
}

int map_fixed_part_free(void)
{
	fake_arena_start();
	long p = mm(0, 3, RW, ANON);
	memset((void *)p, 0x44, 3 * PG);
	CHECK(unmap_pages(p + 2 * PG, 1) == 0, "munmap of the last page");
	/* Page 1 is mapped, page 2 is free: no one range holds both. */
	CHECK(mm(p + PG, 2, PROT_NONE, ANON | MAP_FIXED) == -ENOMEM, "MAP_FIXED over part of a range and a free page");
	CHECK(pages_hold(p, 2, 0x44) && fake_unmaps() == 1, "the range changed");
	return 0;
}

int map_fixed_two_maps(void)
{
	fake_arena_start();
	long p = mm(0, 1, RW, ANON), q = mm(0, 1, RW, ANON);
	CHECK(q == p + PG, "the fake gave %ld after %ld", q, p);
	memset((void *)p, 0x55, 2 * PG);
	CHECK(mm(p, 2, PROT_NONE, ANON | MAP_FIXED) == -ENOMEM, "MAP_FIXED across two mappings");
	CHECK(pages_hold(p, 2, 0x55) && !fake_unmaps(), "the mappings changed");
	return 0;
}

int map_fixed_unrecorded(void)
{
	fake_arena_start();
	/* Mapped by MkMmap straight, as the start code maps: not in the table. */
	long p = __nonos_trap(MK_MMAP, 0, PG, RW, 0, -1, 0);
	memset((void *)p, 0x66, PG);
	CHECK(mm(p, 1, RW, ANON | MAP_FIXED) == -ENOMEM, "MAP_FIXED over a range the library did not map");
	CHECK(mm(p, 1, RW, ANON | MAP_FIXED_NOREPLACE) == -EEXIST, "MAP_FIXED_NOREPLACE over it");
	CHECK(pages_hold(p, 1, 0x66), "the range changed");
	return 0;
}

int map_fixed_wx_kept(void)
{
	fake_arena_start();
	long p = mm(0, 2, RW, ANON);
	memset((void *)p, 0x77, 2 * PG);
	CHECK(mm(p, 1, RW | PROT_EXEC, ANON | MAP_FIXED) == -EINVAL, "write and execute over a live range");
	CHECK(pages_hold(p, 2, 0x77) && !fake_unmaps(), "the range was unmapped for a map MkMmap refuses");
	long q = mm(0, 1, PROT_NONE, ANON);
	CHECK(protect_pages(q, 1, RW | PROT_EXEC) == -EINVAL, "mprotect to write and execute");
	CHECK(fake_page_at(page_of(q)).mapped && !fake_unmaps(), "mprotect unmapped the range");
	return 0;
}

int map_fixed_file(void)
{
	fake_arena_start();
	long p = mm(0, 1, RW, ANON);
	memset((void *)p, 0x18, PG);
	CHECK(mm(p, 1, RW, MAP_PRIVATE | MAP_FIXED) == -EBADF, "a file of no descriptor over a live range");
	CHECK(mm(p, 1, RW, MAP_SHARED | MAP_FIXED) == -ENODEV, "a shared file over it");
	CHECK(pages_hold(p, 1, 0x18) && !fake_unmaps(), "the range changed");
	return 0;
}
