/*
 * __map_file (src/time/__map_file.c, src/nonos/map_whole.c) against the
 * arena of the fake kernel and the store of fake.c: a file comes back
 * whole, in pages a munmap of the size it gives frees, and what a copy
 * cannot serve is refused with an errno, with no page left mapped.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_util.h"
#include "../../overlay/src/nonos/map_whole.h"

const unsigned char *__map_file(const char *pathname, size_t *size);
int zone_mapped_pages(void);
long zone_put(const char *path, const unsigned char *body, long len);

int zone_mapped_pages(void)
{
	int n = 0;
	for (long i = 0; i < FAKE_PAGES; i++) n += fake_page_at(i).mapped;
	return n;
}

long zone_put(const char *path, const unsigned char *body, long len)
{
	long fd = __nonos_syscall(SYS_openat, AT_FDCWD, (long)path, O_RDWR | O_CREAT | O_TRUNC, 0644, 0, 0);
	if (fd < 0) return fd;
	long n = len ? __nonos_syscall(SYS_pwrite64, fd, (long)body, len, 0, 0, 0) : 0;
	__nonos_syscall(SYS_close, fd, 0, 0, 0, 0, 0);
	return n == len ? 0 : -1;
}

int map_whole_copies(void)
{
	static unsigned char body[PG + 300];
	fake_arena_start();
	for (long i = 0; i < (long)sizeof body; i++) body[i] = (unsigned char)(i * 13 + i / PG);
	CHECK(!zone_put("/whole", body, sizeof body), "the file");
	size_t size = 0;
	const unsigned char *p = __map_file("/whole", &size);
	CHECK(p && size == sizeof body, "the copy: %p of %zu", (void *)p, size);
	CHECK(!memcmp(p, body, sizeof body), "the copy is not the file");
	CHECK(fake_page_at(page_of((long)p)).prot == PROT_READ, "the copy can be written");
	CHECK(!__nonos_syscall(SYS_munmap, (long)p, (long)size, 0, 0, 0, 0), "munmap of the copy");
	CHECK(!zone_mapped_pages(), "a page stayed mapped");
	return 0;
}

int map_whole_refusals(void)
{
	fake_arena_start();
	size_t size = 7;
	CHECK(!zone_put("/empty", 0, 0), "the empty file");
	errno = 0;
	CHECK(!__map_file("/empty", &size) && errno == EINVAL, "an empty file: errno %d", errno);
	errno = 0;
	CHECK(!__map_file("/missing", &size) && errno == ENOENT, "a missing file: errno %d", errno);
	errno = 0;
	CHECK(!__map_file("/usr/share/zoneinfo/Area/City", &size) && errno == ENOENT,
	      "a zone with no pack: errno %d", errno);
	CHECK(size == 7, "a refusal wrote the size");
	CHECK(__nonos_map_copy(0, 0, (16L << 20) + 1, &size) == -EFBIG, "a copy over 16 MiB");
	/* The arena of the fake holds 64 pages: 16 MiB is not too big, only more than it maps. */
	CHECK(__nonos_map_copy(0, 0, 16L << 20, &size) == -ENOMEM, "a copy of 16 MiB was not mapped as asked");
	CHECK(!zone_put("/whole", (const unsigned char *)"not a zone", 10), "the file");
	fake_protect_fail_next(ENOMEM);
	errno = 0;
	CHECK(!__map_file("/whole", &size) && errno == ENOMEM, "a copy that stayed writable: errno %d", errno);
	CHECK(!zone_mapped_pages(), "a refusal left a page mapped");
	return 0;
}

int map_whole_short(void)
{
	static const unsigned char body[300] = "not a zone";
	fake_arena_start();
	CHECK(!zone_put("/short", body, sizeof body), "the file");
	fake_lie((struct fake_lie){ .op = 3, .set_body = 1, .body = body, .body_len = 0 });
	size_t size = 0;
	errno = 0;
	CHECK(!__map_file("/short", &size) && errno == EIO, "a file shorter than its size: errno %d", errno);
	CHECK(!zone_mapped_pages(), "the short copy stayed mapped");
	fake_lie((struct fake_lie){ .op = 3, .status = -EINTR, .set_status = 1 });
	CHECK(__map_file("/short", &size) && size == sizeof body, "an interrupted read ended the copy");
	return 0;
}

int map_whole_errors(void)
{
	static const unsigned char body[60] = "not a zone";
	fake_arena_start();
	CHECK(!zone_put("/usr/share/zoneinfo/UTC", body, sizeof body), "the zone file");
	size_t size = 0;
	errno = 0;
	fake_lie((struct fake_lie){ .op = 1, .status = -EACCES, .set_status = 1 });
	CHECK(!__map_file("/usr/share/zoneinfo/UTC", &size) && errno == EACCES, "a refused open: errno %d", errno);
	CHECK(!zone_put("/whole", body, sizeof body), "the file");
	/* The stat of open is answered honestly, the fstat after it fails. */
	errno = 0;
	fake_lie((struct fake_lie){ .op = 5, .status = 0, .set_status = 1 });
	fake_lie((struct fake_lie){ .op = 5, .status = -EIO, .set_status = 1 });
	CHECK(!__map_file("/whole", &size) && errno == EIO, "a refused fstat: errno %d", errno);
	long before = __nonos_syscall(SYS_openat, AT_FDCWD, (long)"/whole", O_RDONLY, 0, 0, 0);
	__nonos_syscall(SYS_close, before, 0, 0, 0, 0, 0);
	CHECK(__map_file("/whole", &size), "the copy");
	long after = __nonos_syscall(SYS_openat, AT_FDCWD, (long)"/whole", O_RDONLY, 0, 0, 0);
	CHECK(after == before, "a descriptor stayed open: %ld then %ld", before, after);
	return 0;
}
