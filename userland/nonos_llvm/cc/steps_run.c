/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A program cc-test built, started with posix_spawn, its standard output
 * and error read through one pipe and held to an expected file. Run step k
 * starts it in <run>/child/<k> (child.c) by a chdir action, the image read
 * from under <run>/tool by its absolute path. On NONOS a program linked
 * here has no certificate, so the C library of a rooted tool asks the tool
 * form, rooted at that directory
 * (userland/nonos_musl/overlay/src/nonos/spawn_form.c); until the kernel
 * admits it the step records the errno posix_spawn gives
 * (adr/0006-clang-lld-image-bound-plan-side-child.md).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#include "cc.h"

extern char **environ;

#define OUT_MAX 65536

/* Append what argv writes to out (at *have of OUT_MAX), started in dir; 0
 * when it ran and exited 0. */
static int one(const char *const *words, const char *dir, char *out, size_t *have, char *why, size_t len)
{
	/* posix_spawn takes the words as char *const[], and writes none. */
	char *const *argv;
	memcpy(&argv, &words, sizeof argv);
	int p[2], status = 0;
	pid_t pid;
	posix_spawn_file_actions_t fa;
	char image[CC_PATH_MAX];
	size_t at = getcwd(image, sizeof image) ? strlen(image) : 0;
	if (!at || snprintf(image + at, sizeof image - at, "/%s", argv[0]) >= (int)(sizeof image - at))
		return snprintf(why, len, "%s: no path under the working directory", argv[0]), CC_FAIL;
	if (pipe(p)) return snprintf(why, len, "pipe: %s", strerror(errno)), CC_FAIL;
	posix_spawn_file_actions_init(&fa);
	if (posix_spawn_file_actions_addchdir_np(&fa, dir)) {
		posix_spawn_file_actions_destroy(&fa);
		close(p[0]), close(p[1]);
		return snprintf(why, len, "%s: no chdir action", dir), CC_FAIL;
	}
	posix_spawn_file_actions_adddup2(&fa, p[1], 1);
	posix_spawn_file_actions_adddup2(&fa, p[1], 2);
	posix_spawn_file_actions_addclose(&fa, p[0]);
	posix_spawn_file_actions_addclose(&fa, p[1]);
	int rc = posix_spawn(&pid, image, &fa, 0, argv, environ);
	posix_spawn_file_actions_destroy(&fa);
	close(p[1]);
	if (rc) {
		close(p[0]);
		return snprintf(why, len, "posix_spawn %s: %s", argv[0], strerror(rc)), CC_FAIL;
	}
	ssize_t r;
	while ((r = read(p[0], out + *have, OUT_MAX - *have)) > 0 || (r < 0 && errno == EINTR))
		if (r > 0) *have += (size_t)r;
	close(p[0]);
	if (waitpid(pid, &status, 0) != pid) return snprintf(why, len, "waitpid: %s", strerror(errno)), CC_FAIL;
	if (!WIFEXITED(status) || WEXITSTATUS(status))
		return snprintf(why, len, "%s ended with status %d", argv[0], status), CC_FAIL;
	return CC_PASS;
}

static int same(const char *path, const char *out, size_t have, char *why, size_t len)
{
	char want[OUT_MAX];
	FILE *f = fopen(path, "rb");
	if (!f) return snprintf(why, len, "%s: %s", path, strerror(errno)), CC_FAIL;
	size_t n = fread(want, 1, sizeof want, f);
	fclose(f);
	if (n == have && !memcmp(want, out, n)) return CC_PASS;
	size_t at = 0;
	while (at < n && at < have && want[at] == out[at]) at++;
	return snprintf(why, len, "output differs from %s at byte %zu", path, at), CC_FAIL;
}

int cc_test_run(int k, const char *const *in, const char *const *argv, const char *again, const char *expected,
                char *why, size_t len)
{
	static char out[OUT_MAX];
	char dir[CC_PATH_MAX];
	size_t have = 0;
	if (cc_test_child(k, in, dir, why, len) || one(argv, dir, out, &have, why, len)) return CC_FAIL;
	if (again) {
		const char *second[] = { argv[0], argv[1], again, 0 };
		if (one(second, dir, out, &have, why, len)) return CC_FAIL;
	}
	return same(expected, out, have, why, len);
}
