# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A preloaded library for test_runner_ends.py of nonos_llvm and nonos_rustc
that drops an entry of a run the way the store may drop a link of an ended
child while the runner removes the run (ADR 0006, links bounds, run end).
FAKE_DROP names the call the entry goes just before, once: lstat or unlink
for tool/out/link, opendir or rmdir for the carried folder tool/work. Each
drop is written to the file FAKE_DROPPED names, so a test knows it took.
FAKE_DROP=ghost answers every stat of out/link ENOENT, as a name listed and
never found; refuse-unlink its unlink EPERM, refuse-rmdir the rmdir of work
EPERM; lose-run moves the run to run.lost just before its own rmdir. Every
other call goes to the C library."""

import os
import subprocess
from pathlib import Path

SOURCE = r"""#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

typedef int path_fn(const char *);
static int dropped;

static int ends(const char *path, const char *tail)
{
	size_t n = strlen(path), t = strlen(tail);
	return n >= t && !strcmp(path + n - t, tail);
}

static int asked(const char *what) { const char *want = getenv("FAKE_DROP"); return want && !strcmp(want, what); }

/* The drop FAKE_DROP asks at the call `at` on path, once; -1 with errno for
 * a call ghost or refuse answers in place of the C library, else 0. */
static int drop(const char *path, const char *at)
{
	int folder = !strcmp(at, "opendir") || !strcmp(at, "rmdir");
	char file[4096];
	if (!strcmp(at, "rmdir") && asked("lose-run") && ends(path, "/run") && snprintf(file, sizeof file, "%s.lost", path) < (int)sizeof file)
		return rename(path, file), 0;
	if (!ends(path, folder ? "/tool/work" : "/tool/out/link")) return 0;
	if ((asked("ghost") && !strcmp(at, "lstat")) || (asked("refuse-unlink") && !strcmp(at, "unlink"))
	    || (asked("refuse-rmdir") && !strcmp(at, "rmdir")))
		return errno = asked("ghost") ? ENOENT : EPERM, -1;
	if (dropped || !asked(at)) return 0;
	dropped = 1;
	path_fn *rm = (path_fn *)dlsym(RTLD_NEXT, folder ? "rmdir" : "unlink"), *rm_file = (path_fn *)dlsym(RTLD_NEXT, "unlink");
	if (folder && snprintf(file, sizeof file, "%s/a.txt", path) < (int)sizeof file) rm_file(file);
	const char *log = getenv("FAKE_DROPPED");
	FILE *f = log && !rm(path) ? fopen(log, "a") : 0;
	if (f) fprintf(f, "%s %s\n", at, path), fclose(f);
	return 0;
}

int lstat(const char *path, struct stat *st)
{
	int (*real)(const char *, struct stat *) = (int (*)(const char *, struct stat *))dlsym(RTLD_NEXT, "lstat");
	return drop(path, "lstat") ? -1 : real(path, st);
}

int lstat64(const char *path, struct stat64 *st)
{
	int (*real)(const char *, struct stat64 *) = (int (*)(const char *, struct stat64 *))dlsym(RTLD_NEXT, "lstat64");
	return drop(path, "lstat") ? -1 : real(path, st);
}

int statx(int dirfd, const char *path, int flags, unsigned mask, struct statx *st)
{
	int (*real)(int, const char *, int, unsigned, struct statx *) =
		(int (*)(int, const char *, int, unsigned, struct statx *))dlsym(RTLD_NEXT, "statx");
	return (flags & AT_SYMLINK_NOFOLLOW) && drop(path, "lstat") ? -1 : real(dirfd, path, flags, mask, st);
}

int unlink(const char *path)
{
	return drop(path, "unlink") ? -1 : ((path_fn *)dlsym(RTLD_NEXT, "unlink"))(path);
}

int rmdir(const char *path)
{
	return drop(path, "rmdir") ? -1 : ((path_fn *)dlsym(RTLD_NEXT, "rmdir"))(path);
}

void *opendir(const char *path)
{
	void *(*real)(const char *) = (void *(*)(const char *))dlsym(RTLD_NEXT, "opendir");
	return drop(path, "opendir") ? 0 : real(path);
}
"""


def build_drop(out):
    """The library built into the directory `out`; its path."""
    src, lib = Path(out) / "drop.c", Path(out) / "drop.so"
    src.write_text(SOURCE)
    subprocess.run([os.environ.get("CC", "cc"), "-O1", "-Wall", "-Wextra", "-Werror", "-shared", "-fPIC",
                    "-o", str(lib), str(src), "-ldl"], check=True, capture_output=True)
    return lib
