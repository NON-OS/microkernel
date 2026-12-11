/*
 * statfs and fstatfs (overlay/src/nonos/fd.c do_statfs): the store byte
 * budget and what is free of it in 4 KiB blocks, its name ceiling and the
 * names not taken, as vfs USAGE answers; a path that is not there is
 * refused as stat refuses it, a descriptor that is not open is EBADF, and a
 * store whose answer has no budget, or more free than budget, is EIO.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/statfs.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

int statfs_store(void)
{
	struct statfs f;
	fake_dir("/tmp");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/tmp/f", O_RDWR | O_CREAT, 0644);
	CHECK(fd >= 0, "create: %ld", fd);
	static char block[8192];
	CHECK(fs(SYS_write, fd, (long)block, sizeof block, 0) == (long)sizeof block, "write");
	memset(&f, 0xa5, sizeof f);
	long r = fs(SYS_statfs, (long)"/tmp/f", (long)&f, 0, 0);
	CHECK(r == 0, "statfs returned %ld", r);
	CHECK(f.f_bsize == 4096 && f.f_frsize == 4096, "block size %ld", (long)f.f_bsize);
	CHECK(f.f_blocks == (16 << 20) / 4096 && f.f_bfree == f.f_blocks - 2 && f.f_bavail == f.f_bfree,
	      "blocks %llu free %llu", (unsigned long long)f.f_blocks, (unsigned long long)f.f_bfree);
	CHECK(f.f_files == 64 && f.f_ffree == 62, "files %llu free %llu", (unsigned long long)f.f_files, (unsigned long long)f.f_ffree);
	CHECK(f.f_namelen == 255 && f.f_type == 0x4e4f4e53, "namelen %ld type %lx", (long)f.f_namelen, (long)f.f_type);
	struct statfs g;
	CHECK(fs(SYS_fstatfs, fd, (long)&g, 0, 0) == 0 && g.f_bfree == f.f_bfree, "fstatfs differs");
	CHECK(fs(SYS_statfs, (long)"/tmp/none", (long)&g, 0, 0) == -ENOENT, "a missing path was taken");
	CHECK(fs(SYS_statfs, (long)"/tmp/f/x", (long)&g, 0, 0) == -ENOTDIR, "a path through a file was taken");
	CHECK(fs(SYS_fstatfs, 900, (long)&g, 0, 0) == -EBADF, "a closed descriptor was taken");
	return 0;
}

int statfs_lies(void)
{
	struct statfs f;
	static const unsigned char old[16] = { 1 }, more_free[32] = { [16] = 1, [24] = 2 };
	fake_lie((struct fake_lie){ .op = 14, .body = old, .body_len = sizeof old, .set_body = 1 });
	long r = fs(SYS_statfs, (long)"/", (long)&f, 0, 0);
	CHECK(r == -EIO, "an answer with no budget gave %ld", r);
	fake_lie((struct fake_lie){ .op = 14, .body = more_free, .body_len = sizeof more_free, .set_body = 1 });
	r = fs(SYS_statfs, (long)"/", (long)&f, 0, 0);
	CHECK(r == -EIO, "more free than budget gave %ld", r);
	return 0;
}
