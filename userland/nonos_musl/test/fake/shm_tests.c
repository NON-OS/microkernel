/*
 * shm_open and shm_unlink of the overlay (src/mman/shm_open.c) against the
 * store of fake.c: a name is a file in /tmp/shm, which a create makes
 * first, and the names musl refuses are still refused. The fake store
 * makes no directory, so the mkdir calls are watched here instead.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>
#include "fake.h"
#include "route_tests.h"

long __nonos_syscall(long, long, long, long, long, long, long);

static int as_errno(long r) { if (r < 0) { errno = (int)-r; return -1; } return (int)r; }
static int t_open(const char *p, int f, mode_t m) { return as_errno(__nonos_syscall(SYS_openat, AT_FDCWD, (long)p, f, m, 0, 0)); }
/* The mkdir calls made, and the errno the next answers, if any. */
static int mkdirs, mkdir_errno;
static char mkdir_path[64];
static int t_mkdir(const char *p, mode_t m)
{
	mkdirs++;
	snprintf(mkdir_path, sizeof mkdir_path, "%s", p);
	if (mkdir_errno) return errno = mkdir_errno, mkdir_errno = 0, -1;
	return as_errno(__nonos_syscall(SYS_mkdirat, AT_FDCWD, (long)p, m, 0, 0, 0));
}
static int t_unlink(const char *p) { return as_errno(__nonos_syscall(SYS_unlinkat, AT_FDCWD, (long)p, 0, 0, 0, 0)); }
static char *t_strchrnul(const char *s, int c) { char *m = strchr(s, c); return m ? m : (char *)s + strlen(s); }

#define open t_open
#define mkdir t_mkdir
#define unlink t_unlink
#define __strchrnul t_strchrnul
#define __shm_mapname t_shm_mapname
#define shm_open t_shm_open
#define shm_unlink t_shm_unlink
#include SHM_SOURCE
#undef open
#undef unlink

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static long size_of(const char *path)
{
	struct stat st;
	long r = __nonos_syscall(SYS_newfstatat, AT_FDCWD, (long)path, (long)&st, 0, 0, 0);
	return r ? r : st.st_size;
}

int shm_named(void)
{
	CHECK(t_shm_open("/seg", O_RDWR, 0) == -1 && errno == ENOENT, "a name never made opened");
	CHECK(!mkdirs, "an open without O_CREAT made a directory");
	int fd = t_shm_open("/seg", O_RDWR | O_CREAT | O_EXCL, 0600);
	CHECK(fd >= 0, "shm_open with O_CREAT: errno %d", errno);
	CHECK(mkdirs == 1 && !strcmp(mkdir_path, "/tmp/shm"), "the create made %d directories, %s", mkdirs, mkdir_path);
	CHECK(__nonos_syscall(SYS_write, fd, (long)"held", 4, 0, 0, 0) == 4, "a write");
	CHECK(size_of("/tmp/shm/seg") == 4, "the file is not /tmp/shm/seg: %ld", size_of("/tmp/shm/seg"));
	CHECK(t_shm_open("seg", O_RDWR | O_CREAT | O_EXCL, 0600) == -1 && errno == EEXIST, "O_EXCL over a name made");
	mkdir_errno = EEXIST;
	CHECK(t_shm_open("/two", O_RDWR | O_CREAT, 0600) >= 0, "a second name once /tmp/shm is there: errno %d", errno);
	mkdir_errno = EACCES;
	CHECK(t_shm_open("/three", O_RDWR | O_CREAT, 0600) == -1 && errno == EACCES, "a create where /tmp/shm cannot be made");
	int again = t_shm_open("seg", O_RDONLY, 0);
	char got[4] = {0};
	CHECK(again >= 0 && __nonos_syscall(SYS_read, again, (long)got, 4, 0, 0, 0) == 4 && !memcmp(got, "held", 4),
	      "the name opened again does not hold what was written");
	CHECK(t_shm_unlink("/seg") == 0 && size_of("/tmp/shm/seg") == -ENOENT, "shm_unlink left the file");
	return 0;
}

int shm_names_refused(void)
{
	/* The store holds a path of NONOS_PATH_MAX bytes, less than
	 * "/tmp/shm/" and NAME_MAX, so a name that long is ENAMETOOLONG too. */
	char longest[NAME_MAX + 2];
	memset(longest, 'n', sizeof longest - 1);
	longest[sizeof longest - 1] = 0;
	CHECK(t_shm_open(longest, O_RDWR | O_CREAT, 0600) == -1 && errno == ENAMETOOLONG, "a name past NAME_MAX");
	CHECK(t_shm_open("/a/b", O_RDWR | O_CREAT, 0600) == -1 && errno == EINVAL, "a name with a slash");
	CHECK(t_shm_open("/..", O_RDWR | O_CREAT, 0600) == -1 && errno == EINVAL, "the name ..");
	CHECK(t_shm_unlink("/") == -1 && errno == EINVAL, "shm_unlink of no name");
	return 0;
}
