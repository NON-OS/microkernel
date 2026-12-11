/*
 * utimensat and stat (overlay/src/nonos/fd.c do_utimens, vfs_stat): an
 * access time set to 0 reads back as 0 even when the modification time is
 * now, as libc-test functional/utime checks; only a store whose STAT sends
 * no access time at all has it read as the modification time.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <time.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

int utime_times(void)
{
	struct stat st;
	fake_dir("/tmp");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/f", O_RDWR | O_CREAT, 0644);
	CHECK(fd >= 0, "create: %ld", fd);
	struct timespec zero[2] = { { 0, 0 }, { 0, 0 } };
	struct timespec keep_a_now_m[2] = { { 0, UTIME_OMIT }, { 0, UTIME_NOW } };
	time_t t = time(0);
	CHECK(fs(SYS_utimensat, fd, 0, (long)zero, 0) == 0, "futimens to 0");
	CHECK(fs(SYS_utimensat, fd, 0, (long)keep_a_now_m, 0) == 0, "futimens, the modification now");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0, "fstat");
	CHECK(st.st_atim.tv_sec == 0 && st.st_atim.tv_nsec == 0, "access time %lld, not 0", (long long)st.st_atim.tv_sec);
	CHECK(st.st_mtim.tv_sec >= t, "modification time %lld, before %lld", (long long)st.st_mtim.tv_sec, (long long)t);
	struct timespec set[2] = { { 7, 0 }, { 9, 5000000 } };
	CHECK(fs(SYS_utimensat, AT_FDCWD, (long)"/tmp/f", (long)set, 0) == 0, "utimensat by path");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0, "fstat");
	CHECK(st.st_atim.tv_sec == 7 && st.st_mtim.tv_sec == 9 && st.st_mtim.tv_nsec == 5000000,
	      "times %lld %lld.%09ld", (long long)st.st_atim.tv_sec, (long long)st.st_mtim.tv_sec, st.st_mtim.tv_nsec);
	/* A store that keeps no access time: The 20 bytes of STAT, modified 3 s. */
	static unsigned char old[20] = { [12] = 0xb8, [13] = 0x0b };
	fake_lie((struct fake_lie){ .op = 5, .body = old, .body_len = sizeof old, .set_body = 1 });
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0, "fstat on the old store");
	CHECK(st.st_atim.tv_sec == 3 && st.st_mtim.tv_sec == 3, "old store: %lld %lld",
	      (long long)st.st_atim.tv_sec, (long long)st.st_mtim.tv_sec);
	return 0;
}
