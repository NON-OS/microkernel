/*
 * The calls the Zig std tests reach, through __nonos_syscall as a program
 * reaches them (sys.c dispatch): epoll, fadvise64, fallocate, preadv,
 * pwritev and their v2 forms, the memory locks and sysinfo reach their
 * files; futex_wake (futex2) wakes through the futex wake with the checks
 * Linux makes; futex_waitv reaches futex_waitv.c; io_uring_setup answers
 * ENOSYS, as a kernel without it.
 * eventfd2 reaches eventfd.c, and the descriptor it gives is read and
 * written through the same entry.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/sysinfo.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

static long sc(long n, long a, long b, long c, long d)
{
	return __nonos_syscall(n, a, b, c, d, 0, 0);
}

int zig_calls_routed(void)
{
	static int word[2];
	char *odd = (char *)word + 1;
	struct sysinfo si;
	long e = sc(SYS_epoll_create1, 0, 0, 0, 0);
	CHECK(e >= 0, "epoll_create1: %ld", e);
	CHECK(sc(SYS_fadvise64, 99, 0, 0, 0) == -EBADF, "fadvise64 not reached");
	CHECK(sc(SYS_fallocate, 99, 0, 0, 1) == -EBADF, "fallocate not reached");
	CHECK(sc(SYS_preadv, 99, 0, 0, 0) == -EBADF && sc(SYS_pwritev2, 99, 0, 0, 0) == -EBADF, "vectored.c not reached");
	CHECK(sc(SYS_mlockall, 0, 0, 0, 0) == -EINVAL, "mlockall not reached");
	CHECK(sc(SYS_sysinfo, (long)&si, 0, 0, 0) == 0 && si.mem_unit == 1, "sysinfo not reached");
	CHECK(sc(SYS_futex_wake, (long)word, 1, 1, 2) == 0, "futex_wake with no waiter");
	CHECK(sc(SYS_futex_wake, (long)word, 1, 1, 2 | 128) == 0, "a private futex_wake");
	CHECK(sc(SYS_futex_wake, (long)word, 1, 1, 0) == -EINVAL, "an 8-bit word");
	CHECK(sc(SYS_futex_wake, (long)word, 1, 1, 2 | 4) == -EINVAL, "a NUMA word");
	CHECK(sc(SYS_futex_wake, (long)word, 1, 1, 2 | 8) == -EINVAL, "an unknown flag");
	CHECK(sc(SYS_futex_wake, (long)word, 0, 1, 2) == -EINVAL, "an empty mask");
	CHECK(sc(SYS_futex_wake, (long)word, 1L << 32, 1, 2) == -EINVAL, "a mask wider than the word");
	CHECK(sc(SYS_futex_wake, (long)odd, 1, 1, 2) == -EINVAL, "an unaligned word");
	CHECK(sc(SYS_futex_waitv, 0, 0, 0, 0) == -EINVAL, "futex_waitv with no entry");
	CHECK(sc(SYS_io_uring_setup, 1, 0, 0, 0) == -ENOSYS, "io_uring_setup");
	return 0;
}

int eventfd_routed(void)
{
	unsigned long long v = 6, got = 0;
	long e = sc(SYS_eventfd2, 1, 04000, 0, 0);
	CHECK(e >= 0, "eventfd2: %ld", e);
	CHECK(sc(SYS_eventfd, 0, 0, 0, 0) >= 0, "eventfd not reached");
	CHECK(sc(SYS_write, e, (long)&v, 8, 0) == 8 && sc(SYS_read, e, (long)&got, 8, 0) == 8 && got == 7,
	      "the counter through the entry: %llu", got);
	CHECK(sc(SYS_read, e, (long)&got, 8, 0) == -EAGAIN, "an empty counter read");
	return 0;
}
