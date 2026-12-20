/*
 * mmap of a file, MAP_PRIVATE (map_file.c), against the arena of the fake
 * kernel (fake_mem.c) and the store of fake.c: the pages hold the file
 * from the offset, zero past its end, with the protection asked, and what
 * is written to them never reaches the file; /dev/zero maps as anonymous
 * memory. What a copy cannot serve is refused with the errno of Linux,
 * and no page stays mapped.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_tests.h"
#include "map_util.h"

/* Not periodic in a page, so a copy from the wrong page shows. */
static unsigned char at(long i) { return (unsigned char)(i * 7 + 3 + i / PG * 29); }

/* A file of `size` bytes, byte i being at(i), open with `acc`. */
static long pattern_file(const char *path, long size, int acc)
{
	static unsigned char body[3 * PG];
	for (long i = 0; i < size; i++) body[i] = at(i);
	long fd = __nonos_syscall(SYS_openat, AT_FDCWD, (long)path, O_RDWR | O_CREAT | O_TRUNC, 0644, 0, 0);
	if (fd < 0 || __nonos_syscall(SYS_pwrite64, fd, (long)body, size, 0, 0, 0) != size) return -1;
	if (acc == O_RDWR) return fd;
	__nonos_syscall(SYS_close, fd, 0, 0, 0, 0, 0);
	return __nonos_syscall(SYS_openat, AT_FDCWD, (long)path, acc, 0, 0, 0);
}

static long map_fd(long len, int prot, int flags, long fd, long off)
{
	return __nonos_syscall(SYS_mmap, 0, len, prot, flags, fd, off);
}

int map_file_reads(void)
{
	fake_arena_start();
	long fd = pattern_file("/mf", PG + 100, O_RDONLY);
	CHECK(fd >= 0, "the file: %ld", fd);
	long p = map_fd(2 * PG, PROT_READ, MAP_PRIVATE, fd, 0);
	CHECK(p > 0, "mmap of the file: %ld", p);
	const unsigned char *b = (const unsigned char *)p;
	for (long i = 0; i < PG + 100; i++) CHECK(b[i] == at(i), "byte %ld is %u", i, b[i]);
	for (long i = PG + 100; i < 2 * PG; i++) CHECK(!b[i], "byte %ld past the end is %u", i, b[i]);
	CHECK(fake_page_at(page_of(p)).prot == PROT_READ, "the pages kept write");
	return 0;
}

int map_file_offset(void)
{
	fake_arena_start();
	long fd = pattern_file("/mo", 3 * PG, O_RDONLY);
	long p = map_fd(100, PROT_READ, MAP_PRIVATE, fd, PG);
	CHECK(p > 0, "mmap from one page in: %ld", p);
	const unsigned char *b = (const unsigned char *)p;
	CHECK(b[0] == at(PG) && b[PG - 1] == at(2 * PG - 1), "the page is not the second of the file");
	return 0;
}

int map_file_private(void)
{
	fake_arena_start();
	long fd = pattern_file("/mp", PG, O_RDWR);
	long p = map_fd(PG, PROT_READ | PROT_WRITE, MAP_PRIVATE, fd, 0);
	CHECK(p > 0, "mmap with write: %ld", p);
	memset((void *)p, 0xee, 16);
	unsigned char got = 0;
	CHECK(__nonos_syscall(SYS_pread64, fd, (long)&got, 1, 0, 0, 0) == 1 && got == at(0),
	      "a write to the mapping reached the file: %u", got);
	return 0;
}

int map_file_refused(void)
{
	fake_arena_start();
	long fd = pattern_file("/mr", PG, O_RDONLY), wo = pattern_file("/mw", PG, O_WRONLY);
	int p[2];
	CHECK(__nonos_syscall(SYS_pipe2, (long)p, 0, 0, 0, 0, 0) == 0, "a pipe");
	CHECK(map_fd(PG, PROT_READ, MAP_SHARED, fd, 0) == -ENODEV, "MAP_SHARED");
	CHECK(map_fd(PG, PROT_READ | PROT_EXEC, MAP_PRIVATE, fd, 0) == -ENODEV, "execute");
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, fd, 100) == -EINVAL, "an offset inside a page");
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, fd, -PG) == -EINVAL, "a negative offset");
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, -1, 0) == -EBADF, "no descriptor");
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, wo, 0) == -EACCES, "a file open for writing only");
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, p[0], 0) == -ENODEV, "a pipe");
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, fd, LONG_MAX & ~(PG - 1)) == -EOVERFLOW, "an offset past the largest");
	fake_protect_fail_next(ENOMEM);
	CHECK(map_fd(PG, PROT_READ, MAP_PRIVATE, fd, 0) == -ENOMEM, "the read-only protection refused");
	for (long i = 0; i < FAKE_PAGES; i++) CHECK(!fake_page_at(i).mapped, "page %ld was left mapped", i);
	return 0;
}

int map_file_zero(void)
{
	fake_arena_start();
	long z = __nonos_syscall(SYS_openat, AT_FDCWD, (long)"/dev/zero", O_RDWR, 0, 0, 0);
	CHECK(z >= 0, "open /dev/zero: %ld", z);
	long p = map_fd(PG, PROT_READ | PROT_WRITE, MAP_PRIVATE, z, 0);
	long q = map_fd(PG, PROT_READ | PROT_WRITE, MAP_SHARED, z, 0);
	CHECK(p > 0 && q > 0, "mmap of /dev/zero: %ld, shared %ld", p, q);
	CHECK(pages_hold(p, 1, 0) && pages_hold(q, 1, 0), "/dev/zero did not map zeroed");
	memset((void *)q, 0x5a, PG);
	CHECK(pages_hold(q, 1, 0x5a), "the shared mapping of /dev/zero is not writable");
	return 0;
}
