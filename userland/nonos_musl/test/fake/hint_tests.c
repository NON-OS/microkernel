/*
 * fadvise64, fallocate (overlay/src/nonos/hints.c), the memory locks and
 * policy calls (memlock.c) and sysinfo (sysinfo.c): what each answers and
 * the refusals Linux gives, in its order; sysinfo held to the numbers the
 * kernel report gives, and to the clock alone when there is none.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/sysinfo.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_hint_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_mem_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_sysinfo(struct sysinfo *si);

static long hint(long n, long a, long b, long c, long d)
{
	int handled = 0;
	return __nonos_hint_syscall(n, a, b, c, d, 0, 0, &handled);
}

static long mem(long n, long a, long b, long c)
{
	int handled = 0;
	return __nonos_mem_syscall(n, a, b, c, 0, 0, 0, &handled);
}

static long size_of(long fd)
{
	struct stat st;
	return fs(SYS_fstat, fd, (long)&st, 0, 0) ? -1 : st.st_size;
}

int fadvise_cases(void)
{
	int p[2];
	fake_dir("/tmp");
	long f = fs(SYS_openat, AT_FDCWD, (long)"/tmp/a", O_RDWR | O_CREAT, 0644);
	CHECK(f >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	for (int a = POSIX_FADV_NORMAL; a <= POSIX_FADV_NOREUSE; a++)
		CHECK(hint(SYS_fadvise64, f, 0, 0, a) == 0, "advice %d refused", a);
	CHECK(hint(SYS_fadvise64, f, 0, 0, 6) == -EINVAL, "an unknown advice");
	CHECK(hint(SYS_fadvise64, f, 0, -1, POSIX_FADV_NORMAL) == -EINVAL, "a negative length");
	CHECK(hint(SYS_fadvise64, p[0], 0, 0, POSIX_FADV_NORMAL) == -ESPIPE, "a pipe");
	CHECK(hint(SYS_fadvise64, 99, 0, 0, POSIX_FADV_NORMAL) == -EBADF, "a bad descriptor");
	return 0;
}

int fallocate_cases(void)
{
	int p[2];
	fake_dir("/tmp");
	long f = fs(SYS_openat, AT_FDCWD, (long)"/tmp/g", O_RDWR | O_CREAT, 0644);
	long r = fs(SYS_openat, AT_FDCWD, (long)"/tmp/g", O_RDONLY, 0);
	long z = fs(SYS_openat, AT_FDCWD, (long)"/dev/null", O_WRONLY, 0);
	CHECK(f >= 0 && r >= 0 && z >= 0 && fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "setup");
	CHECK(fs(SYS_write, f, (long)"0123456789", 10, 0) == 10, "write");
	CHECK(hint(SYS_fallocate, f, 0, 0, 100) == 0 && size_of(f) == 100, "grow to 100: %ld", size_of(f));
	CHECK(hint(SYS_fallocate, f, 0, 10, 20) == 0 && size_of(f) == 100, "a range inside changed the size");
	CHECK(hint(SYS_fallocate, f, FALLOC_FL_KEEP_SIZE, 0, 500) == -EOPNOTSUPP && size_of(f) == 100,
	      "space kept past the end was claimed");
	CHECK(hint(SYS_fallocate, f, FALLOC_FL_PUNCH_HOLE, 0, 5) == -EOPNOTSUPP, "a hole without keep-size");
	CHECK(hint(SYS_fallocate, f, 0x08 | FALLOC_FL_KEEP_SIZE, 0, 5) == -EINVAL, "collapse with another bit");
	CHECK(hint(SYS_fallocate, f, 0x100, 0, 5) == -EOPNOTSUPP, "an unknown mode bit");
	CHECK(hint(SYS_fallocate, f, 0, 0, 0) == -EINVAL && hint(SYS_fallocate, f, 0, -1, 5) == -EINVAL,
	      "an empty or negative range");
	CHECK(hint(SYS_fallocate, r, 0, 0, 5) == -EBADF, "a read-only descriptor");
	CHECK(hint(SYS_fallocate, p[1], 0, 0, 5) == -ESPIPE, "a pipe");
	CHECK(hint(SYS_fallocate, z, 0, 0, 5) == -ENODEV, "a device");
	CHECK(hint(SYS_fallocate, f, 0, 0x7fffffffffffffffL, 5) == -EFBIG, "a range past the largest file");
	CHECK(hint(SYS_fallocate, 99, 0, 0, 5) == -EBADF, "a bad descriptor");
	return 0;
}

int memlock_cases(void)
{
	static char buf[8192];
	CHECK(mem(SYS_mlock, (long)buf, sizeof buf, 0) == 0 && mem(SYS_munlock, (long)buf, sizeof buf, 0) == 0,
	      "a lock refused");
	CHECK(mem(SYS_mlock, -4096L, 8192, 0) == -EINVAL, "a range past the end of memory");
	CHECK(mem(SYS_mlock2, (long)buf, 10, 2) == -EINVAL && mem(SYS_mlock2, (long)buf, 10, 1) == 0, "mlock2 flags");
	CHECK(mem(SYS_mlockall, 0, 0, 0) == -EINVAL && mem(SYS_mlockall, MCL_ONFAULT, 0, 0) == -EINVAL
	      && mem(SYS_mlockall, 8, 0, 0) == -EINVAL, "mlockall flags Linux refuses");
	CHECK(mem(SYS_mlockall, MCL_CURRENT | MCL_FUTURE, 0, 0) == 0 && mem(SYS_munlockall, 0, 0, 0) == 0, "mlockall");
	return 0;
}

/* No memory node: each policy call answered ENOSYS by memlock.c, as a
 * kernel without NUMA, not left to the end of dispatch. */
int mempolicy_cases(void)
{
	static const long calls[] = { SYS_get_mempolicy, SYS_set_mempolicy, SYS_mbind, SYS_migrate_pages, SYS_move_pages };
	for (unsigned i = 0; i < sizeof calls / sizeof *calls; i++) {
		int handled = 0;
		long r = __nonos_mem_syscall(calls[i], 0, 0, 0, 0, 0, 0, &handled);
		CHECK(handled && r == -ENOSYS, "call %ld: handled %d, %ld", calls[i], handled, r);
	}
	return 0;
}

int sysinfo_cases(void)
{
	struct sysinfo si;
	CHECK(__nonos_sysinfo(0) == -EFAULT, "a null buffer");
	fake_procstat_on = 1;
	CHECK(__nonos_sysinfo(&si) == 0, "sysinfo");
	CHECK(si.uptime == 5 && si.loads[0] == 65536 && si.loads[1] == 32768 && si.loads[2] == 0,
	      "uptime %ld loads %lu %lu", si.uptime, si.loads[0], si.loads[1]);
	CHECK(si.totalram == 1048576 && si.freeram == 524288 && si.mem_unit == 1 && si.procs == 7,
	      "memory %lu %lu unit %u procs %u", si.totalram, si.freeram, si.mem_unit, si.procs);
	CHECK(si.totalswap == 0 && si.sharedram == 0 && si.bufferram == 0, "a count NONOS keeps none of");
	fake_procstat_on = 0;
	CHECK(__nonos_sysinfo(&si) == 0 && si.totalram == 0 && si.mem_unit == 1 && si.uptime >= 0,
	      "without a kernel report");
	return 0;
}
