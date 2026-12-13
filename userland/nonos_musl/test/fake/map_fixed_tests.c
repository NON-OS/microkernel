/*
 * MAP_FIXED over a range inside one mapping the library made, through
 * __nonos_syscall as a program reaches it, against the arena of the fake
 * kernel (fake_mem.c): the range comes back zeroed with the new protection
 * and the pages around it keep what they held.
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

long mm(long addr, long n, int prot, int flags) { return __nonos_syscall(SYS_mmap, addr, n * PG, prot, flags, -1, 0); }
long unmap_pages(long addr, long n) { return __nonos_syscall(SYS_munmap, addr, n * PG, 0, 0, 0, 0); }
long protect_pages(long addr, long n, int prot) { return __nonos_syscall(SYS_mprotect, addr, n * PG, prot, 0, 0, 0); }
long page_of(long addr) { return (addr - (long)fake_arena) / PG; }

int pages_hold(long addr, long n, unsigned char byte)
{
	for (long i = 0; i < n * PG; i++)
		if (((unsigned char *)addr)[i] != byte) return 0;
	return 1;
}

int map_fixed_new_prot(void)
{
	fake_arena_start();
	long p = mm(0, 4, RW, ANON);
	CHECK(p > 0, "mmap: %ld", p);
	memset((void *)p, 0x11, 4 * PG);
	long r = mm(p + PG, 2, PROT_NONE, ANON | MAP_FIXED);
	CHECK(r == p + PG, "MAP_FIXED PROT_NONE over a live range: %ld", r);
	CHECK(fake_unmaps() == 1, "%ld unmaps, not one", fake_unmaps());
	for (long i = 1; i <= 2; i++) {
		struct fake_page f = fake_page_at(page_of(p) + i);
		CHECK(f.mapped && f.prot == PROT_NONE && f.fresh == 2, "page %ld: mapped %d prot %d fresh %d", i, f.mapped, f.prot, f.fresh);
	}
	CHECK(pages_hold(p + PG, 2, 0), "the replaced pages are not zero");
	CHECK(pages_hold(p, 1, 0x11) && pages_hold(p + 3 * PG, 1, 0x11), "the pages around it changed");
	/* The library now knows the middle as PROT_NONE: mprotect serves it. */
	CHECK(protect_pages(p + PG, 1, RW) == 0, "mprotect of the replaced range");
	CHECK(fake_page_at(page_of(p) + 1).prot == RW, "mprotect left the page as it was");
	return 0;
}

int map_fixed_same_prot_zeroes(void)
{
	fake_arena_start();
	long p = mm(0, 4, RW, ANON);
	memset((void *)p, 0x22, 4 * PG);
	CHECK(mm(p + PG, 2, RW, ANON | MAP_FIXED) == p + PG, "MAP_FIXED with the same protection");
	CHECK(pages_hold(p + PG, 2, 0), "the range was not zeroed");
	CHECK(pages_hold(p, 1, 0x22) && pages_hold(p + 3 * PG, 1, 0x22), "the pages around it changed");
	CHECK(fake_unmaps() == 0, "zeroed in place, yet unmapped %ld times", fake_unmaps());
	CHECK(fake_page_at(page_of(p) + 1).fresh == 1, "the page was mapped again");
	return 0;
}

int map_fixed_none_stays(void)
{
	fake_arena_start();
	long p = mm(0, 4, PROT_NONE, ANON);
	CHECK(mm(p, 4, PROT_NONE, ANON | MAP_FIXED) == p, "PROT_NONE over PROT_NONE");
	CHECK(fake_unmaps() == 0, "a PROT_NONE range was unmapped to be mapped PROT_NONE again");
	CHECK(fake_page_at(page_of(p)).mapped, "the range is gone");
	return 0;
}

int map_fixed_mprotect(void)
{
	fake_arena_start();
	long p = mm(0, 4, PROT_NONE, ANON);
	CHECK(mm(p + PG, 1, RW, ANON | MAP_FIXED) == p + PG, "commit by MAP_FIXED");
	/* Pages 0, 2 and 3 are still PROT_NONE; page 1 is not. */
	CHECK(protect_pages(p + 2 * PG, 2, PROT_READ) == 0, "mprotect of the PROT_NONE rest");
	CHECK(protect_pages(p + PG, 1, PROT_READ) == 0, "mprotect of a writable page");
	CHECK(protect_pages(p, 2, PROT_READ) == 0, "mprotect across two ranges");
	return 0;
}

int map_fixed_remap_fails(void)
{
	fake_arena_start();
	long p = mm(0, 2, PROT_NONE, ANON);
	fake_map_fail_next();
	CHECK(mm(p, 2, RW, ANON | MAP_FIXED) == -ENOMEM, "no frames for the map: not ENOMEM");
	CHECK(!fake_page_at(page_of(p)).mapped, "the range is still mapped");
	/* The library forgot the range: execute is asked of the kernel, which
	 * finds nothing there, and not served by a fresh map over PROT_NONE. */
	CHECK(protect_pages(p, 2, PROT_READ | PROT_EXEC) == -ENOMEM, "mprotect of a range no longer mapped");
	CHECK(mm(p, 2, RW, ANON | MAP_FIXED) == p, "a fresh MAP_FIXED where it was");
	return 0;
}

int map_fixed_pieces(void)
{
	fake_arena_start();
	long p = mm(0, 4, PROT_NONE, ANON);
	CHECK(mm(p, 2, RW, ANON | MAP_FIXED) == p && mm(p + 2 * PG, 2, RW, ANON | MAP_FIXED) == p + 2 * PG, "two commits");
	memset((void *)p, 0x3c, 4 * PG);
	/* An uncommit across both pieces of the one reservation. */
	CHECK(mm(p, 4, PROT_NONE, ANON | MAP_FIXED) == p, "MAP_FIXED across two pieces of one mapping");
	CHECK(pages_hold(p, 4, 0) && fake_page_at(page_of(p) + 3).prot == PROT_NONE, "not zeroed PROT_NONE");
	CHECK(mm(p + PG, 1, RW, ANON | MAP_FIXED) == p + PG, "a commit of one page");
	memset((void *)(p + PG), 0x3c, PG);
	/* Pieces of two protections: all mapped again. */
	CHECK(mm(p, 4, RW, ANON | MAP_FIXED) == p, "MAP_FIXED across pieces of two protections");
	CHECK(pages_hold(p, 4, 0) && fake_page_at(page_of(p)).prot == RW, "not zeroed and writable");
	return 0;
}
