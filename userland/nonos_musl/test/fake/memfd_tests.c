/*
 * memfd_create (overlay/src/nonos/memfd.c, reached through the route of
 * memlock.c): a descriptor read and written as a file, each one its own,
 * whose name under /tmp is gone once it is open, close-on-exec when asked,
 * and the refusals of a name or flags Linux does not take or the store
 * cannot honour.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_mem_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

static long memfd(const char *name, unsigned flags)
{
	int handled = 0;
	long r = __nonos_mem_syscall(SYS_memfd_create, (long)name, flags, 0, 0, 0, 0, &handled);
	return handled ? r : -ENOSYS;
}

int memfd_cases(void)
{
	char got[8] = "", name[260];
	struct stat st;
	fake_dir("/tmp");
	long a = memfd("test", 0), b = memfd("test", MFD_CLOEXEC);
	CHECK(a >= 0 && b >= 0 && a != b, "memfd_create answered %ld and %ld", a, b);
	/* The first file of this process, by the name memfd.c gives it. */
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/.nonos-memfd.100.1", (long)&st, 0) == -ENOENT,
	      "the name of the first is still there");
	CHECK(fs(SYS_pwrite64, a, (long)"test", 4, 0) == 4, "write to the first");
	CHECK(fs(SYS_pread64, a, (long)got, 4, 0) == 4 && !memcmp(got, "test", 4), "read back: %.4s", got);
	CHECK(fs(SYS_pread64, b, (long)got, 4, 0) == 0, "the second holds what the first was given");
	CHECK(fs(SYS_fstat, a, (long)&st, 0, 0) == 0 && S_ISREG(st.st_mode) && st.st_size == 4, "fstat");
	CHECK(fs(SYS_fcntl, a, F_GETFD, 0, 0) == 0, "close-on-exec without MFD_CLOEXEC");
	CHECK(fs(SYS_fcntl, b, F_GETFD, 0, 0) == FD_CLOEXEC, "no close-on-exec with MFD_CLOEXEC");
	fs(SYS_close, a, 0, 0, 0);
	fs(SYS_close, b, 0, 0, 0);
	CHECK(memfd("test", MFD_ALLOW_SEALING) == -EINVAL, "seals, which the store has not");
	CHECK(memfd("test", 0x100) == -EINVAL, "a flag Linux has not");
	CHECK(memfd(0, 0) == -EFAULT, "no name");
	memset(name, 'n', sizeof name - 1);
	name[250] = 0;
	CHECK(memfd(name, 0) == -EINVAL, "a name of 250 bytes");
	name[249] = 0;
	long c = memfd(name, 0);
	CHECK(c >= 0, "a name of 249 bytes: %ld", c);
	fs(SYS_close, c, 0, 0, 0);
	return 0;
}
