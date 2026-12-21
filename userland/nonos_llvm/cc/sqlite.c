/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The test suite of SQLite itself (release row O-R10): testfixture, the Tcl
 * interpreter its test scripts run in, compiled and linked by the carried
 * clang and ld.lld from the sources on the drive, then veryquick run in it.
 * The drive is /pkg/sqlite on NONOS and CC_TEST_SQLITE for the Linux
 * reference; userland/nonos_llvm/sqlite/build.sh makes its tree, with
 * cc-args.txt, the arguments SQLite's own makefile built testfixture with,
 * each path of the drive written @D (tools/nonos_llvm/sqlite_args.py).
 * libtcl8.6.a and libz.a come from sqlite/ of the run, as the pack carries
 * them. A run of the suite writes far more than a pipe step reads, so its
 * output goes to a file and only its last result line is taken. testfixture
 * gets a directory of its own: the suite runs its shell tests with a sqlite3
 * found beside it, and out/sqlite3 of the earlier steps is another release.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#include "cc.h"

extern char **environ;

#define ARGS_MAX 512
#define ARG_BYTES 262144
#define FIXTURE_DIR "out/tf"
#define FIXTURE FIXTURE_DIR "/testfixture"

static const char *drive(void)
{
	const char *d = getenv("CC_TEST_SQLITE");
	return d && *d ? d : "/pkg/sqlite";
}

int cc_test_sqlite_build(const char *clang, int host, char *why, size_t len)
{
	static char text[ARG_BYTES], words[ARG_BYTES];
	static const char *args[ARGS_MAX];
	char path[CC_PATH_MAX], inc[CC_PATH_MAX], lib[CC_PATH_MAX], cwd[CC_PATH_MAX];
	const char *d = drive();
	size_t used = 0, put = 0;
	int n = 0;
	if (snprintf(path, sizeof path, "%s/cc-args.txt", d) >= (int)sizeof path)
		return snprintf(why, len, "%s: too long a path", d), CC_FAIL;
	FILE *f = fopen(path, "r");
	if (!f) return snprintf(why, len, "%s: %s", path, strerror(errno)), CC_FAIL;
	used = fread(text, 1, sizeof text - 1, f);
	int big = !feof(f);
	fclose(f);
	if (big) return snprintf(why, len, "%s: past %d bytes", path, ARG_BYTES - 1), CC_FAIL;
	text[used] = 0;
	if (!getcwd(cwd, sizeof cwd)) return snprintf(why, len, "no working directory"), CC_FAIL;
	snprintf(inc, sizeof inc, "-I%s/sqlite/include", cwd);
	snprintf(lib, sizeof lib, "-L%s/sqlite/lib", cwd);
	args[n++] = host ? "-fPIE" : "--target=x86_64-nonos-user";
	args[n++] = "-O1";
	args[n++] = inc;
	/* Each line one argument, @D at its start or after -I the drive. */
	for (char *line = strtok(text, "\n"); line; line = strtok(0, "\n")) {
		int i = !strncmp(line, "-I@D", 4) ? 2 : !strncmp(line, "@D", 2) ? 0 : -1;
		const char *pre = i == 2 ? "-I" : "", *rest = i >= 0 ? line + i + 2 : line;
		int w = snprintf(words + put, sizeof words - put, "%s%s%s", pre, i >= 0 ? d : "", rest);
		if (w < 0 || (size_t)w >= sizeof words - put || n >= ARGS_MAX - 12)
			return snprintf(why, len, "%s: too many arguments", path), CC_FAIL;
		args[n++] = words + put;
		put += (size_t)w + 1;
	}
	if (mkdir(FIXTURE_DIR, 0700) && errno != EEXIST)
		return snprintf(why, len, "%s: %s", FIXTURE_DIR, strerror(errno)), CC_FAIL;
	const char *tail[] = { "-o", FIXTURE, lib, "-ltcl8.6", "-lz", "-lm", "-lpthread" };
	for (size_t i = 0; i < sizeof tail / sizeof tail[0]; i++) args[n++] = tail[i];
	if (host) { args[n++] = "-static-pie"; args[n++] = "-ldl"; }
	return cc_test_drive(clang, n, args, why, len);
}

/* The last "N errors out of M tests" of the file at path; 0 when found.
 * The last line that is not empty goes to last (bytes of cap), to say where
 * a run that wrote no result stopped. */
static int result(const char *path, long *errors, long *tests, char *last, size_t cap)
{
	char line[512];
	int found = 0;
	FILE *f = fopen(path, "r");
	last[0] = 0;
	if (!f) return -1;
	while (fgets(line, sizeof line, f)) {
		if (sscanf(line, "%ld errors out of %ld tests", errors, tests) == 2) found = 1;
		line[strcspn(line, "\r\n")] = 0;
		if (line[0]) snprintf(last, cap, "%s", line);
	}
	fclose(f);
	return found ? 0 : -1;
}

int cc_test_sqlite_tests(int k, char *why, size_t len)
{
	static const char *const none[] = { 0 };
	char dir[CC_PATH_MAX], image[CC_PATH_MAX], script[CC_PATH_MAX], log[CC_PATH_MAX], tcl[CC_PATH_MAX];
	const char *d = drive();
	if (cc_test_child(k, none, dir, why, len)) return CC_FAIL;
	size_t at = getcwd(image, sizeof image) ? strlen(image) : 0;
	if (!at || snprintf(image + at, sizeof image - at, "/" FIXTURE) >= (int)(sizeof image - at) ||
	    snprintf(script, sizeof script, "%s/test/veryquick.test", d) >= (int)sizeof script ||
	    snprintf(log, sizeof log, "%s/out/veryquick.log", dir) >= (int)sizeof log ||
	    snprintf(tcl, sizeof tcl, "%s/tcl8.6", d) >= (int)sizeof tcl)
		return snprintf(why, len, "too long a path"), CC_FAIL;
	/* The Tcl library is on the drive, not where the carried Tcl was built. */
	if (setenv("TCL_LIBRARY", tcl, 1)) return snprintf(why, len, "TCL_LIBRARY: %s", strerror(errno)), CC_FAIL;
	char *argv[] = { image, script, 0 };
	posix_spawn_file_actions_t fa;
	pid_t pid;
	int status = 0, rc;
	posix_spawn_file_actions_init(&fa);
	rc = posix_spawn_file_actions_addchdir_np(&fa, dir);
	if (!rc) rc = posix_spawn_file_actions_addopen(&fa, 1, log, O_WRONLY | O_CREAT | O_TRUNC, 0600);
	if (!rc) rc = posix_spawn_file_actions_adddup2(&fa, 1, 2);
	if (!rc) rc = posix_spawn(&pid, image, &fa, 0, argv, environ);
	posix_spawn_file_actions_destroy(&fa);
	if (rc) return snprintf(why, len, "posix_spawn testfixture: %s", strerror(rc)), CC_FAIL;
	if (waitpid(pid, &status, 0) != pid) return snprintf(why, len, "waitpid: %s", strerror(errno)), CC_FAIL;
	long errors = 0, tests = 0;
	char last[160];
	if (result(log, &errors, &tests, last, sizeof last))
		return snprintf(why, len, "no result line; testfixture ended with status %d after: %s", status, last),
		       CC_FAIL;
	snprintf(why, len, "%ld errors out of %ld tests", errors, tests);
	return errors ? CC_FAIL : CC_PASS;
}
