/*
 * getppid (ppid.c): the parent the row of the caller in MkProcStat names,
 * found again when a process started between the count and the list, and
 * 0 when the row names none, the count is past belief, the list is refused
 * or the buffer cannot be mapped. The buffer goes back each time.
 */
#include <stdio.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);
extern long fake_rows, fake_grow, fake_lists;
extern uint32_t fake_parent;

static long getppid_now(long rows, long grow)
{
	__nonos_pid = 100;
	fake_arena_start();
	fake_procstat_on = 2;
	fake_rows = rows;
	fake_grow = grow;
	fake_parent = 42;
	return __nonos_syscall(SYS_getppid, 0, 0, 0, 0, 0, 0);
}

int ppid_named(void)
{
	long r = getppid_now(7, 0);
	CHECK(r == 42, "getppid gave %ld, not the parent 42 of the row of pid 100", r);
	CHECK(fake_lists == 1, "%ld lists, not one", fake_lists);
	CHECK(fake_unmaps() == 1, "%ld unmaps: the buffer was kept", fake_unmaps());
	return 0;
}

int ppid_after_start(void)
{
	long r = getppid_now(20, 30);
	CHECK(r == 42, "getppid gave %ld once 30 processes started after the count", r);
	CHECK(fake_lists == 2, "%ld lists, not two", fake_lists);
	CHECK(fake_unmaps() == 2, "%ld unmaps for two lists", fake_unmaps());
	return 0;
}

/* Eight processes start after the count: the list fills every row asked
 * for and ends at the caller, whose parent is 0. That is the answer, not a
 * reason to ask again. */
int ppid_zero_parent(void)
{
	fake_parent = 0;
	__nonos_pid = 100;
	fake_arena_start();
	fake_procstat_on = 2;
	fake_rows = 7;
	fake_grow = 8;
	long r = __nonos_syscall(SYS_getppid, 0, 0, 0, 0, 0, 0);
	CHECK(r == 0, "a row naming parent 0 gave %ld", r);
	CHECK(fake_lists == 1, "%ld lists: a full list ending at the caller was asked again", fake_lists);
	return 0;
}

int ppid_refusals(void)
{
	long r = getppid_now(1L << 61, 0);
	CHECK(r == 0 && fake_lists == 0, "a count of 2^61 gave %ld after %ld lists", r, fake_lists);
	fake_rows = 3000;
	r = __nonos_syscall(SYS_getppid, 0, 0, 0, 0, 0, 0);
	CHECK(r == 0 && fake_lists == 0, "a buffer past the arena gave %ld after %ld lists", r, fake_lists);
	fake_rows = 0;
	r = __nonos_syscall(SYS_getppid, 0, 0, 0, 0, 0, 0);
	CHECK(r == 0 && fake_lists == 0, "a count of 0 gave %ld after %ld lists", r, fake_lists);
	fake_procstat_on = 0;
	r = __nonos_syscall(SYS_getppid, 0, 0, 0, 0, 0, 0);
	CHECK(r == 0, "a refused MkProcStat gave %ld", r);
	return 0;
}
