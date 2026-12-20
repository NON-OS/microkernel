/*
 * The mode of a directory (overlay/src/nonos/fd.c): chmod keeps it and stat
 * gives it back, as the store keeps the nine bits of a directory too, while
 * a mode that takes from the owner what the store does not refuse, a set-ID
 * or sticky bit it drops, or any mode on a store that gives none back, is
 * EPERM. A tar of Linux sets the mode of each directory it makes.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static long dir_chmod(int mode) { return fs(SYS_fchmodat, AT_FDCWD, (long)"/d", mode, 0); }

static int dir_mode(void)
{
	struct stat st;
	long rc = fs(SYS_newfstatat, AT_FDCWD, (long)"/d", (long)&st, 0);
	return rc ? (int)rc : S_ISDIR(st.st_mode) ? (int)(st.st_mode & 07777) : -1;
}

int chmod_dir_mode(void)
{
	/* A directory, writable, mode 0755: the stat of the store. */
	unsigned char reply[48] = { [8] = 3, [44] = 0xed, [45] = 1 };
	fake_dir("/d");
	CHECK(dir_chmod(0775) == -EPERM, "a mode on a store that gives none back was kept");
	CHECK(dir_mode() == 0755, "a directory with no mode stats as %o", dir_mode());
	fake_lie((struct fake_lie){ .op = 5, .set_body = 1, .body = reply, .body_len = sizeof reply });
	CHECK(dir_chmod(0775) == 0, "chmod 0775 of a directory refused");
	CHECK(dir_mode() == 0775, "a directory chmod 0775 stats as %o", dir_mode());
	CHECK(dir_chmod(0555) == -EPERM, "a directory without owner write was kept");
	CHECK(dir_chmod(01777) == -EPERM, "the sticky bit was kept");
	CHECK(dir_chmod(0700) == 0 && dir_mode() == 0700, "chmod 0700 stats as %o", dir_mode());
	return 0;
}
