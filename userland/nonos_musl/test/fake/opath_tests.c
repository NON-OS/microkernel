/*
 * open and openat with O_PATH (overlay/src/nonos/fd.c do_open): a read-only
 * open of what the path names, keeping only O_DIRECTORY, O_NOFOLLOW and
 * O_CLOEXEC of the flags, as Linux keeps them. The Zig std opens every
 * directory it does not list this way (lib/std/Io/Threaded.zig,
 * dirOpenDirPosix), std.testing.tmpDir first of all.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

#define DIR_PATH (O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_PATH)

/* std.testing.tmpDir from a working directory of /: open .zig-cache, make it
 * on ENOENT, open it again, then the same below it by its descriptor. The
 * fake store answers MKDIR without keeping a directory; fake_dir keeps what
 * vfs would (capsule_vfs store/fdtable/mkdir.rs). */
int opath_tmpdir(void)
{
	struct stat st;
	long r = fs(SYS_openat, AT_FDCWD, (long)".zig-cache", DIR_PATH, 0);
	CHECK(r == -ENOENT, "a missing directory opened with O_PATH gave %ld, not ENOENT", r);
	CHECK(fs(SYS_mkdirat, AT_FDCWD, (long)".zig-cache", 0755, 0) == 0, "mkdirat .zig-cache");
	fake_dir("/.zig-cache");
	long cache = fs(SYS_openat, AT_FDCWD, (long)".zig-cache", DIR_PATH, 0);
	CHECK(cache >= 0, "the directory made could not be opened with O_PATH: %ld", cache);
	CHECK(fs(SYS_openat, cache, (long)"tmp", DIR_PATH, 0) == -ENOENT, "tmp before it was made");
	CHECK(fs(SYS_mkdirat, cache, (long)"tmp", 0755, 0) == 0, "mkdirat tmp below the descriptor");
	fake_dir("/.zig-cache/tmp");
	long tmp = fs(SYS_openat, cache, (long)"tmp", DIR_PATH, 0);
	CHECK(tmp >= 0, "tmp could not be opened by its parent descriptor: %ld", tmp);
	CHECK(fs(SYS_fstat, tmp, (long)&st, 0, 0) == 0 && S_ISDIR(st.st_mode), "fstat of the O_PATH descriptor");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/.zig-cache/tmp", (long)&st, 0) == 0 && S_ISDIR(st.st_mode),
	      "/.zig-cache/tmp is not a directory");
	fs(SYS_close, tmp, 0, 0, 0);
	fs(SYS_close, cache, 0, 0, 0);
	return 0;
}

/* The flags O_PATH does not keep: no create, no truncate, no write, and the
 * access mode asks nothing of the file or directory. */
int opath_flags(void)
{
	struct stat st;
	fake_dir("/p");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/p/f", O_WRONLY | O_CREAT, 0644);
	CHECK(fd >= 0, "create");
	CHECK(fs(SYS_write, fd, (long)"abc", 3, 0) == 3, "write");
	fs(SYS_close, fd, 0, 0, 0);
	long r = fs(SYS_openat, AT_FDCWD, (long)"/p/new", O_PATH | O_CREAT | O_WRONLY, 0644);
	CHECK(r == -ENOENT, "O_PATH | O_CREAT gave %ld, not ENOENT", r);
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/p/new", (long)&st, 0) == -ENOENT, "O_PATH | O_CREAT made a file");
	CHECK(fs(SYS_fchmodat, AT_FDCWD, (long)"/p/f", 0444, 0) == 0, "chmod 0444");
	fd = fs(SYS_openat, AT_FDCWD, (long)"/p/f", O_PATH | O_WRONLY | O_TRUNC, 0);
	CHECK(fd >= 0, "O_PATH with O_WRONLY on a read-only file gave %ld", fd);
	CHECK(fs(SYS_write, fd, (long)"x", 1, 0) == -EBADF, "a write through an O_PATH descriptor");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0 && st.st_size == 3, "O_PATH | O_TRUNC cut the file");
	fs(SYS_close, fd, 0, 0, 0);
	r = fs(SYS_openat, AT_FDCWD, (long)"/p/f", O_PATH | O_DIRECTORY, 0);
	CHECK(r == -ENOTDIR, "O_PATH | O_DIRECTORY on a file gave %ld", r);
	fd = fs(SYS_openat, AT_FDCWD, (long)"/p", O_PATH | O_RDWR | O_DIRECTORY, 0);
	CHECK(fd >= 0, "O_PATH | O_RDWR on a directory gave %ld, not a descriptor", fd);
	fs(SYS_close, fd, 0, 0, 0);
	return 0;
}
