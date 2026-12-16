/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The lookup a ".." makes. Linux walks a path a name at a time, so
 * "name/.." fails when the name is missing (ENOENT) or is not a directory
 * (ENOTDIR). fd.c normalise drops the pair by its text and asks here first,
 * else "file/.." reads as the directory of the file: filelib:wildcard of
 * Erlang then lists "@a/.." for a file @a. The prefix holds no "..", so
 * the stat it makes does not come back here.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include "kstat.h"
#include "nonos.h"
#include "fd.h"

hidden int __nonos_dotdot_dir(const char *prefix)
{
	struct kstat k;
	long rc = __nonos_fstatat(AT_FDCWD, prefix, &k, 0);
	if (rc) return rc;
	return S_ISDIR(k.st_mode) ? 0 : -ENOTDIR;
}
