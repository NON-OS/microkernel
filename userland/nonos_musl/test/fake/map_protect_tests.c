/*
 * mprotect over MkMprotect (protect.c), against the fake kernel
 * (fake_protect.c): the pages keep what they hold, the table of the library
 * follows the change and splits a range it changes in part, a range it
 * changed is mapped afresh by MAP_FIXED of the same protection, and the
 * errors of the kernel come back as they are. The fallback barrier of the
 * .NET GC asks a read-write page to read-write and then to PROT_NONE
 * (gcenv.unix.cpp:462 and 469, userland/nonos_dotnet/README.md).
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

static int page_is(long p, long i, int prot, int fresh)
{
	struct fake_page f = fake_page_at(page_of(p) + i);
	return f.mapped && f.prot == prot && f.fresh == fresh;
}

int map_protect_same(void)
{
	fake_arena_start();
	long p = mm(0, 3, RW, ANON);
	memset((void *)p, 0x5c, 3 * PG);
	CHECK(protect_pages(p, 3, RW) == 0, "mprotect to the protection it has");
	CHECK(protect_pages(p, 3, PROT_NONE) == 0, "the barrier: mprotect of a written page to PROT_NONE");
	CHECK(fake_unmaps() == 0 && fake_protects() == 2, "%ld unmaps, %ld calls", fake_unmaps(), fake_protects());
	CHECK(page_is(p, 1, PROT_NONE, 1) && pages_hold(p, 3, 0x5c), "the pages were not kept");
	return 0;
}

int map_protect_keeps(void)
{
	fake_arena_start();
	long p = mm(0, 2, RW, ANON);
	memset((void *)p, 0x6d, 2 * PG);
	CHECK(protect_pages(p, 2, PROT_READ) == 0, "mprotect of written pages to read");
	CHECK(pages_hold(p, 2, 0x6d) && page_is(p, 0, PROT_READ, 1), "the contents or the page changed");
	/* The table knows them read only and changed: MAP_FIXED maps afresh. */
	CHECK(mm(p, 1, RW, ANON | MAP_FIXED) == p && page_is(p, 0, RW, 2), "MAP_FIXED RW was not a new map");
	CHECK(mm(p + PG, 1, PROT_READ, ANON | MAP_FIXED) == p + PG, "MAP_FIXED read over the kept page");
	CHECK(pages_hold(p + PG, 1, 0) && page_is(p, 1, PROT_READ, 2), "what mprotect kept shows through MAP_FIXED");
	return 0;
}

int map_protect_split(void)
{
	fake_arena_start();
	long p = mm(0, 4, RW, ANON);
	memset((void *)p, 0x7e, 4 * PG);
	CHECK(protect_pages(p + PG, 2, PROT_READ) == 0, "mprotect of the middle");
	CHECK(page_is(p, 0, RW, 1) && page_is(p, 1, PROT_READ, 1) && page_is(p, 3, RW, 1), "the pages");
	/* Each part as the table now holds it: the ends read-write, as mapped. */
	CHECK(mm(p, 1, RW, ANON | MAP_FIXED) == p && mm(p + 3 * PG, 1, RW, ANON | MAP_FIXED) == p + 3 * PG, "the ends");
	CHECK(!fake_unmaps() && pages_hold(p, 1, 0) && pages_hold(p + 3 * PG, 1, 0), "the ends not zeroed in place");
	CHECK(mm(p + PG, 2, PROT_READ, ANON | MAP_FIXED) == p + PG && fake_unmaps() == 1, "the middle not mapped afresh");
	return 0;
}

int map_protect_errors(void)
{
	fake_arena_start();
	long p = mm(0, 2, RW, ANON);
	memset((void *)p, 0x19, 2 * PG);
	fake_protect_fail_next(EACCES);
	CHECK(protect_pages(p, 2, PROT_READ) == -EACCES, "EACCES of the kernel");
	CHECK(protect_pages(p, 2, PROT_READ | PROT_EXEC) == -EACCES, "execute gained");
	/* Refused, the table still knows them read-write: zeroed in place. */
	CHECK(mm(p, 2, RW, ANON | MAP_FIXED) == p && !fake_unmaps() && pages_hold(p, 2, 0), "the table changed");
	/* ENOMEM may follow a change in part (map_protect_part): kept, mapped afresh. */
	fake_protect_fail_next(ENOMEM);
	CHECK(protect_pages(p, 2, PROT_READ) == -ENOMEM, "ENOMEM of the kernel");
	CHECK(mm(p, 2, RW, ANON | MAP_FIXED) == p && fake_unmaps() == 1, "ENOMEM left the range taken for known");
	return 0;
}

int map_protect_bounds(void)
{
	fake_arena_start();
	long p = mm(0, 1, RW, ANON);
	CHECK(__nonos_syscall(SYS_mprotect, p + 1, PG, PROT_READ, 0, 0, 0) == -EINVAL, "unaligned");
	CHECK(__nonos_syscall(SYS_mprotect, p, 0, 0x80, 0, 0, 0) == 0, "a length of 0, before the protection");
	CHECK(__nonos_syscall(SYS_mprotect, p, -1L, 0x80, 0, 0, 0) == -ENOMEM, "a length that wraps, before it");
	CHECK(__nonos_syscall(SYS_mprotect, p, -2 * PG, PROT_READ, 0, 0, 0) == -ENOMEM, "an end that wraps");
	CHECK(__nonos_syscall(SYS_mprotect, p, PG, 0x10, 0, 0, 0) == -EINVAL, "a bit past read, write and execute");
	CHECK(fake_protects() == 0, "%ld calls reached the kernel", fake_protects());
	CHECK(__nonos_syscall(SYS_mprotect, p, PG, PROT_READ | 0x8, 0, 0, 0) == 0, "PROT_SEM taken, as Linux");
	CHECK(fake_protect_last().prot == PROT_READ, "PROT_SEM reached the kernel");
	return 0;
}

int map_protect_image(void)
{
	static _Alignas(4096) char image[2 * 4096];
	fake_arena_start();
	CHECK(__nonos_syscall(SYS_mprotect, (long)image, PG + 1, RW, 0, 0, 0) == 0, "a page the library did not map");
	struct fake_protect_call c = fake_protect_last();
	CHECK(c.addr == (long)image && c.len == 2 * PG && c.prot == RW, "the call: %lx %ld %ld", c.addr, c.len, c.prot);
	return 0;
}

int map_protect_none(void)
{
	fake_arena_start();
	long p = mm(0, 2, PROT_NONE, ANON);
	CHECK(protect_pages(p, 1, RW) == 0 && page_is(p, 0, RW, 1) && !fake_unmaps(), "PROT_NONE to RW in place");
	CHECK(protect_pages(p + PG, 1, PROT_READ | PROT_EXEC) == 0, "execute on a range mapped PROT_NONE");
	CHECK(page_is(p, 1, PROT_READ | PROT_EXEC, 2) && fake_unmaps() == 1, "not mapped afresh");
	CHECK(protect_pages(p, 1, PROT_NONE) == 0, "back to PROT_NONE");
	CHECK(protect_pages(p, 1, PROT_READ | PROT_EXEC) == -EACCES, "execute on a page mprotect made PROT_NONE");
	return 0;
}
