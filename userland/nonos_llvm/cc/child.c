/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The directory a program cc-test built runs in: <run>/child/<k> for run
 * step k, beside <run>/tool, the working directory runner.c leaves after
 * the unpack. It is made by one exclusive mkdir, with an empty out/ and a
 * copy of each file the step names at the same relative path, so the
 * program reads nothing of the tool. On NONOS it is the root the tool form
 * asks for the child, which the kernel refuses unless it is strictly below
 * <run>/child/ (adr/0006-clang-lld-image-bound-plan-side-child.md).
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "cc.h"

/* The file at rel under the working directory copied to dir/rel, the
 * directories between made; 0, or -1 with errno set. */
static int copy_in(const char *dir, const char *rel)
{
	char to[CC_PATH_MAX], buf[4096];
	if (snprintf(to, sizeof to, "%s/%s", dir, rel) >= (int)sizeof to) return errno = ENAMETOOLONG, -1;
	for (char *s = to + strlen(dir) + 1; (s = strchr(s, '/')); *s++ = '/') {
		*s = 0;
		if (mkdir(to, 0700) && errno != EEXIST) return -1;
	}
	int from = open(rel, O_RDONLY | O_CLOEXEC);
	if (from < 0) return -1;
	int fd = open(to, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
	ssize_t r = fd < 0 ? -1 : 0;
	while (fd >= 0 && (r = read(from, buf, sizeof buf)) > 0)
		if (write(fd, buf, (size_t)r) != r) {
			r = -1;
			break;
		}
	int err = errno;
	close(from);
	if (fd >= 0 && close(fd) && r >= 0) r = -1, err = errno;
	return r < 0 ? (errno = err, -1) : 0;
}

int cc_test_child(int k, const char *const *in, char *dir, char *why, size_t len)
{
	char *at;
	if (!getcwd(dir, CC_PATH_MAX - 32) || !(at = strrchr(dir, '/')) || at == dir)
		return snprintf(why, len, "no run directory above the working directory"), CC_FAIL;
	strcpy(at, "/child");
	if (mkdir(dir, 0700) && errno != EEXIST) return snprintf(why, len, "%s: %s", dir, strerror(errno)), CC_FAIL;
	snprintf(dir + strlen(dir), 24, "/%d", k);
	int rc = mkdir(dir, 0700);
	if (!rc) {
		size_t n = strlen(dir);
		strcpy(dir + n, "/out");
		rc = mkdir(dir, 0700);
		dir[n] = 0;
	}
	for (int i = 0; !rc && in[i]; i++) rc = copy_in(dir, in[i]);
	return rc ? (snprintf(why, len, "%s: %s", dir, strerror(errno)), CC_FAIL) : CC_PASS;
}
