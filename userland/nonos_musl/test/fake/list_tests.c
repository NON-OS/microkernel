/*
 * A directory whose children pass what one LIST carries (overlay/src/nonos/
 * fd.c list_dir), as the vendor directory of a cargo build does: readdir
 * asks for its children a page at a time, each LIST after the last child
 * the one before gave, and sees every child once. A full page that adds
 * no child, from a store that pages nothing or ignores the name, left
 * children out: EIO, never a short listing. A 255-byte directory has no
 * one-byte length for "<dir>/": ENAMETOOLONG before any LIST.
 */
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define WIDE 2000

/* 2000 children of /wide, about 85 KiB of names: a file, or a directory
 * holding one, in turn, stored in reverse name order. */
static void wide(void)
{
	static char store[WIDE][96];
	static const char *names[WIDE];
	for (int i = 0; i < WIDE; i++) {
		int k = WIDE - 1 - i;
		snprintf(store[i], sizeof store[i], "/wide/c%04d_%s%s", k, "padding_for_a_long_crate_name_", k % 2 ? "/src/lib.rs" : "");
		names[i] = store[i];
	}
	fake_names = names;
	fake_nnames = WIDE;
	fake_dir("/wide");
}

/* How many children readdir of /wide sees, and how many are directories;
 * -1 when it sees one twice or one not stored, or the open fails. */
static int seen(int *dirs)
{
	static char out[65536];
	static char twice[WIDE];
	int kids = 0, k;
	long r, fd = fs(SYS_openat, AT_FDCWD, (long)"/wide", O_RDONLY | O_DIRECTORY, 0);
	if (fd < 0) return -1;
	memset(twice, 0, sizeof twice);
	*dirs = 0;
	while ((r = fs(SYS_getdents64, fd, (long)out, sizeof out, 0)) > 0)
		for (long p = 0; p < r; p += ((struct dirent *)(out + p))->d_reclen) {
			struct dirent *d = (void *)(out + p);
			if (!strcmp(d->d_name, ".") || !strcmp(d->d_name, "..")) continue;
			if (sscanf(d->d_name, "c%4d_", &k) != 1 || k < 0 || k >= WIDE || twice[k]++) return -1;
			kids++;
			*dirs += d->d_type == DT_DIR;
		}
	fs(SYS_close, fd, 0, 0, 0);
	return r ? -1 : kids;
}

int wide_listing(void)
{
	int dirs, kids;
	wide();
	kids = seen(&dirs);
	CHECK(kids == WIDE && dirs == WIDE / 2, "readdir saw %d children, %d directories, not %d", kids, dirs, WIDE);
	CHECK(fake_list_calls >= 2 && fake_list_calls <= 3, "the listing took %ld LIST calls", fake_list_calls);
	return 0;
}

int wide_listing_no_pages(void)
{
	wide();
	fake_list_no_pages = 1;
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/wide", O_RDONLY | O_DIRECTORY, 0);
	CHECK(fd == -EIO, "a store without pages gave %ld, not EIO", fd);
	CHECK(fake_list_calls == 2, "the listing took %ld LIST calls, not 2", fake_list_calls);
	return 0;
}

int wide_listing_stuck(void)
{
	wide();
	fake_list_stuck = 1;
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/wide", O_RDONLY | O_DIRECTORY, 0);
	CHECK(fd == -EIO, "a full page with no new child gave %ld, not EIO", fd);
	CHECK(fake_list_calls == 2, "the listing took %ld LIST calls, not 2", fake_list_calls);
	return 0;
}

int long_dir_listing(void)
{
	static char dir[256], name[260];
	static const char *names[1] = { name };
	memset(dir, 'l', 255);
	dir[0] = '/';
	snprintf(name, sizeof name, "%s/x", dir);
	fake_names = names;
	fake_nnames = 1;
	fake_dir(dir);
	long fd = fs(SYS_openat, AT_FDCWD, (long)dir, O_RDONLY | O_DIRECTORY, 0);
	CHECK(fd == -ENAMETOOLONG, "a 255-byte directory gave %ld, not ENAMETOOLONG", fd);
	CHECK(fake_list_calls == 0, "it sent %ld LIST calls", fake_list_calls);
	return 0;
}
