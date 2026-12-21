/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * test262 with the suite of QuickJS-ng itself carried inside, the one
 * `make test` of the release runs as `run-test262 -c tests.conf`. That
 * suite runs with std, os and bjson loaded, so it is what holds the C
 * library under the modules `js` gives scripts. `test262 qjs [ARGS]`
 * writes it under /tmp/qjs-suite (QJS_SUITE_ROOT names another directory
 * than /tmp), makes that the current directory and runs it, ARGS after
 * (an index range, -v). Any other command line is run-test262 unchanged.
 * The suite is not read from /pkg because test_std.js writes files in the
 * current directory.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "qjs_suite.h"

#define MAX_ARGS 16
/* The Terminal starts a tool with no environment, so PATH is unset where
 * a shell would have set it; test_std.js runs programs by bare name, and
 * the C library looks for those in /capsules alone. */
#define SHELL_PATH "/capsules"

int run262_main(int argc, char **argv);

static int same_bytes(const char *path, const struct suite_file *f)
{
	struct stat st;
	if (stat(path, &st) || (unsigned long)st.st_size != f->size) return 0;
	int fd = open(path, O_RDONLY);
	if (fd < 0) return 0;
	unsigned long at = 0;
	char b[4096];
	ssize_t r;
	while (at < f->size && (r = read(fd, b, sizeof b)) > 0) {
		if ((unsigned long)r > f->size - at || memcmp(b, f->data + at, (size_t)r)) break;
		at += (unsigned long)r;
	}
	close(fd);
	return at == f->size;
}

/* 0 with every directory above `path` made. */
static int make_parents(const char *path)
{
	char dir[256];
	if (strlen(path) >= sizeof dir) return errno = ENAMETOOLONG, -1;
	strcpy(dir, path);
	for (char *s = strchr(dir, '/'); s; s = strchr(s + 1, '/')) {
		*s = 0;
		if (mkdir(dir, 0755) && errno != EEXIST) return -1;
		*s = '/';
	}
	return 0;
}

static int write_file(const struct suite_file *f)
{
	if (make_parents(f->path)) return -1;
	int fd = open(f->path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0) return -1;
	unsigned long at = 0;
	while (at < f->size) {
		ssize_t w = write(fd, f->data + at, f->size - at);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) {
			close(fd);
			return -1;
		}
		at += (unsigned long)w;
	}
	return close(fd);
}

/* 0 with the suite in `dir` and `dir` the current directory. A file
 * already there with the carried bytes is left alone. */
static int unpack_suite(const char *dir)
{
	if (mkdir(dir, 0755) && errno != EEXIST) return -1;
	if (chdir(dir)) return -1;
	for (const struct suite_file *f = suite_files; f->path; f++)
		if (!same_bytes(f->path, f) && write_file(f)) return -1;
	return 0;
}

int main(int argc, char **argv)
{
	if (argc < 2 || strcmp(argv[1], "qjs")) return run262_main(argc, argv);
	const char *root = getenv("QJS_SUITE_ROOT");
	char work[128];
	if (!root || !root[0]) root = "/tmp";
	if (snprintf(work, sizeof work, "%s/qjs-suite", root) >= (int)sizeof work) {
		fprintf(stderr, "test262 qjs: QJS_SUITE_ROOT too long: %s\n", root);
		return 2;
	}
	if (argc - 2 > MAX_ARGS) {
		fprintf(stderr, "test262 qjs: %d arguments, at most %d\n", argc - 2, MAX_ARGS);
		return 2;
	}
	if (setenv("PATH", SHELL_PATH, 0)) {
		fprintf(stderr, "test262 qjs: could not set PATH: %s\n", strerror(errno));
		return 2;
	}
	if (unpack_suite(work)) {
		fprintf(stderr, "test262 qjs: could not write the suite under %s: %s\n", work, strerror(errno));
		return 2;
	}
	char *args[MAX_ARGS + 4] = { argv[0], "-c", "tests.conf" };
	memcpy(args + 3, argv + 2, (size_t)(argc - 2) * sizeof *argv);
	return run262_main(argc + 1, args);
}
