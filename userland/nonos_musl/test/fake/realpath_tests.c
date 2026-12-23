/*
 * realpath of the overlay (src/misc/realpath.c) against the store of fake.c,
 * whose gate refuses a STAT above the root EACCES (fake_stat_root.c), as for
 * cargo in a rooted rustc: no prefix at or above the root asks readlink, and
 * every other one still does, so a link below it is followed, and an
 * EACCES there is decided by a stat that does not follow. The walk of an
 * unrooted process is in realpath_unrooted_tests.c, links met with readlink
 * refused in realpath_link_tests.c.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>
#include "fake.h"
#include "fake_stat_root.h"
#include "call_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define ROOT "/tmp/rustc/33a93dd8b18fa628.0"
#define RG ROOT "/tool/out/rg"
#define SHOW(r) ((r) ? (r) : "NULL")

/* What the walk calls: readlink answers a link at ROOT/tool/ln and EACCES at
 * ROOT/tool/locked and at ROOT/tool/hidden, which is not there, as the gate
 * may, and asks the library for the rest. */
static ssize_t t_readlink(const char *p, char *b, size_t n)
{
	if (!strcmp(p, ROOT "/tool/ln") && n >= 3) return memcpy(b, "out", 3), 3;
	if (!strcmp(p, ROOT "/tool/locked") || !strcmp(p, ROOT "/tool/hidden")) return errno = EACCES, -1;
	long r = fs(SYS_readlink, (long)p, (long)b, n, 0);
	return r < 0 ? (errno = (int)-r, -1) : r;
}
static char *t_getcwd(char *b, size_t n) { long r = fs(SYS_getcwd, (long)b, n, 0, 0); return r < 0 ? (errno = (int)-r, (char *)0) : b; }
static char *t_strchrnul(const char *s, int c) { char *m = strchr(s, c); return m ? m : (char *)s + strlen(s); }
/* MkFileRoot, as the gate of fake.c holds the process: fake_stat_root. */
size_t t_file_root(char *root, size_t cap)
{
	size_t n = fake_stat_root ? strlen(fake_stat_root) : 0;
	if (n >= cap) return 0;
	memcpy(root, fake_stat_root ? fake_stat_root : "", n + 1);
	return n;
}
/* The stat that decides an EACCES of readlink, through the library. */
static int t_fstatat(int d, const char *p, struct stat *st, int flags)
{
	long r = fs(SYS_newfstatat, d, (long)p, (long)st, flags);
	return r < 0 ? (errno = (int)-r, -1) : 0;
}
#ifndef SYMLOOP_MAX
#define SYMLOOP_MAX 40      /* musl limits.h; glibc has none */
#endif

#define readlink t_readlink
#define getcwd t_getcwd
#define __strchrnul t_strchrnul
#define __nonos_file_root t_file_root
#define fstatat t_fstatat
#define realpath t_realpath
#include REALPATH_SOURCE
#undef realpath

/* The tree of a cargo build inside the root, and the folders above it. */
void realpath_tree(void)
{
	static const char *const dirs[] = { "/tmp", "/tmp/rustc", ROOT, ROOT "/tool", ROOT "/tool/out", RG,
		ROOT "/tool/locked", ROOT "/tool/locked/x" };
	for (size_t i = 0; i < sizeof dirs / sizeof *dirs; i++) fake_dir(dirs[i]);
	long fd = fs(SYS_openat, AT_FDCWD, (long)RG "/memchr.d", O_WRONLY | O_CREAT, 0644);
	if (fd >= 0) fs(SYS_close, fd, 0, 0, 0);
	fake_stat_above = 0;
}

int realpath_rooted(void)
{
	char buf[PATH_MAX];
	realpath_tree();
	fake_stat_root = ROOT;
	char *r = t_realpath(RG, buf);
	CHECK(r == buf && !strcmp(buf, RG), "realpath(%s) gave %s, errno %d", RG, SHOW(r), errno);
	r = t_realpath(ROOT "/tool/out/./rg/", 0);
	CHECK(r && !strcmp(r, RG), "realpath of tool/out/./rg/ gave %s, errno %d", SHOW(r), errno);
	free(r);
	r = t_realpath(RG "/../rg/memchr.d", buf);
	CHECK(r && !strcmp(r, RG "/memchr.d"), "rg/../rg/memchr.d gave %s, errno %d", SHOW(r), errno);
	CHECK(fake_stat_above == 0, "%ld readlinks went above the root", fake_stat_above);
	errno = 0;
	CHECK(!t_realpath(ROOT "/tool/out/none", buf) && errno == ENOENT, "a missing path gave errno %d", errno);
	return 0;
}

/* A link below the root is still followed. An EACCES there is no link when
 * a stat that does not follow finds none, and a missing name is ENOENT. */
int realpath_link(void)
{
	char buf[PATH_MAX];
	realpath_tree();
	fake_stat_root = ROOT;
	char *r = t_realpath(ROOT "/tool/ln/rg/memchr.d", buf);
	CHECK(r && !strcmp(r, RG "/memchr.d"), "through the link: %s, errno %d", SHOW(r), errno);
	errno = 0;
	r = t_realpath(ROOT "/tool/locked/x", buf);
	CHECK(r && !strcmp(r, ROOT "/tool/locked/x"), "an EACCES below the root gave %s, errno %d", SHOW(r), errno);
	errno = 0;
	r = t_realpath(ROOT "/tool/hidden", buf);
	CHECK(!r && errno == ENOENT, "an EACCES at a missing path gave %s, errno %d", SHOW(r), errno);
	return 0;
}
