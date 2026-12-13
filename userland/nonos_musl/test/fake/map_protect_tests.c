/*
 * mprotect to the protection a range the library mapped already has
 * (map.c, __nonos_mprotect): Linux answers 0 and leaves the pages and what
 * they hold as they are, so the library answers 0 and makes no call. The
 * fallback barrier of the .NET GC asks this of its helper page
 * (gcenv.unix.cpp:462 of .NET 10.0.16, userland/nonos_dotnet/README.md).
 * Any other change of a range the library mapped is still ENOSYS.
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

int map_protect_same(void)
{
	fake_arena_start();
	long p = mm(0, 3, RW, ANON);
	CHECK(p > 0, "mmap: %ld", p);
	memset((void *)p, 0x5c, 3 * PG);
	CHECK(protect_pages(p, 3, RW) == 0, "mprotect to the protection it has");
	CHECK(protect_pages(p + PG, 1, RW) == 0, "mprotect of a page inside to the protection it has");
	CHECK(fake_unmaps() == 0, "%ld unmaps for a change of nothing", fake_unmaps());
	CHECK(pages_hold(p, 3, 0x5c), "the contents are gone");
	for (long i = 0; i < 3; i++) {
		struct fake_page f = fake_page_at(page_of(p) + i);
		CHECK(f.mapped && f.prot == RW && f.fresh == 1, "page %ld: mapped %d prot %d fresh %d", i, f.mapped, f.prot, f.fresh);
	}
	/* A real change of a written range: nothing NONOS can do, the range kept. */
	CHECK(protect_pages(p, 3, PROT_NONE) == -ENOSYS, "mprotect of a writable range to PROT_NONE");
	CHECK(protect_pages(p, 3, PROT_READ) == -ENOSYS, "mprotect of a writable range to read");
	CHECK(pages_hold(p, 3, 0x5c) && !fake_unmaps(), "a refused mprotect changed the range");
	return 0;
}

int map_protect_same_read(void)
{
	fake_arena_start();
	long p = mm(0, 2, PROT_READ, ANON);
	CHECK(p > 0, "mmap: %ld", p);
	CHECK(protect_pages(p, 2, PROT_READ) == 0, "mprotect of a read-only range to read");
	CHECK(protect_pages(p, 2, RW) == -ENOSYS, "mprotect of a read-only range to write");
	CHECK(fake_page_at(page_of(p)).prot == PROT_READ && !fake_unmaps(), "the range changed");
	return 0;
}
