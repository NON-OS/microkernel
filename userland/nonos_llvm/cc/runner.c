/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * cc-test: one run. The run directory is made by one exclusive mkdir, the
 * carried files are written out under <run>/tool, then the steps of
 * steps.c run in order, one record each (RUN, then PASS or FAIL with its
 * reason) and a SUMMARY line in the form tools/nonos_libc_compare reads,
 * and the run directory is removed whole.
 *
 *   cc-test            every step
 *   cc-test N          from step N, in a fresh run
 *   cc-test mark W     the probe call W of the boot self-test (mark.c)
 *
 * The run is CC_TEST_WORK on the build machine, else the working directory,
 * which on NONOS is the root the kernel gave this start. A run directory
 * already there is never used: the runner prints why and exits 2. */
#define _XOPEN_SOURCE 700
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "cc.h"
#include "unpack.h"

extern const unsigned char cc_test_pack[], cc_test_pack_end[];
static FILE *records;

/* The tree at `path` (a buffer of `cap` bytes) removed depth first, with no
 * recursion, one directory open at a time and no link followed, so no depth
 * stops it as the descriptor limit of musl nftw would. 0, or -1 and errno. */
static int rm_tree(char *path, size_t cap)
{
	size_t root = strlen(path);
	for (;;) {
		struct stat st;
		struct dirent *e = 0;
		DIR *d = 0;
		size_t n = strlen(path);
		if (lstat(path, &st)) return -1;
		if (S_ISDIR(st.st_mode)) {
			if (!(d = opendir(path))) return -1;
			do errno = 0, e = readdir(d);
			while (e && (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")));
		}
		if (e) {
			int len = snprintf(path + n, cap - n, "/%s", e->d_name);
			closedir(d);
			if (len >= (int)(cap - n)) return path[n] = 0, errno = ENAMETOOLONG, -1;
			continue;
		}
		int err = d ? errno : 0;
		if (d) closedir(d);
		if (err) return errno = err, -1;
		if (d ? rmdir(path) : unlink(path)) return -1;
		if (n == root) return 0;
		*strrchr(path, '/') = 0;
	}
}

/* The run removed whole; `code` when it went, else 2 with the reason. */
static int end_run(char *run, size_t cap, int code)
{
	if (!rm_tree(run, cap)) return code;
	fprintf(records, "cc-test: the run directory was not removed: %s\n", strerror(errno));
	return 2;
}

/* The absolute path of the run in `run`; 0, or -1 with errno set. */
static int run_path(char *run, size_t len)
{
	const char *work = getenv("CC_TEST_WORK");
	if (work && work[0] == '/') return snprintf(run, len, "%s", work) < (int)len ? 0 : (errno = ENAMETOOLONG, -1);
	if (!getcwd(run, len)) return -1;
	if (!work) return 0;
	size_t n = strlen(run);
	return snprintf(run + n, len - n, "/%s", work) < (int)(len - n) ? 0 : (errno = ENAMETOOLONG, -1);
}

int main(int argc, char **argv)
{
	int fd = dup(STDOUT_FILENO);
	if (fd < 0 || !(records = fdopen(fd, "w"))) return 2;
	if (argc > 1 && !strcmp(argv[1], "mark")) return cc_test_mark(records, argc, argv);
	int from = 0;
	if (argc > 1) {
		char *end;
		long n = strtol(argv[1], &end, 10);
		if (!*argv[1] || *end || n < 0 || n >= cc_test_steps || argc > 2) {
			fprintf(records, "usage: cc-test [N], N below %d\n", cc_test_steps);
			return 2;
		}
		from = (int)n;
	}
	char run[4096], tool[4200];
	if (run_path(run, sizeof run) || mkdir(run, 0700)) {
		fprintf(records, "cc-test: the run directory was not made: %s\n", strerror(errno));
		return 2;
	}
	snprintf(tool, sizeof tool, "%s/tool", run);
	if (unpack_suite(tool, cc_test_pack, (unsigned long)(cc_test_pack_end - cc_test_pack))
	    || mkdir("out", 0755)) {
		fprintf(records, "cc-test: the carried files were not written: %s\n", strerror(errno));
		return end_run(run, sizeof run, 2);
	}
	int pass = 0, fail = 0;
	for (int i = from; i < cc_test_steps; i++) {
		char why[512] = "";
		fprintf(records, "RUN %d %s\n", i, cc_test_step_name(i));
		fflush(records);
		int rc = cc_test_step(i, why, sizeof why);
		if (rc == CC_PASS) pass++;
		else fail++;
		fprintf(records, "%s %s%s%s\n", rc == CC_PASS ? "PASS" : "FAIL", cc_test_step_name(i), *why ? ": " : "", why);
		fflush(records);
	}
	fprintf(records, "SUMMARY total %d pass %d fail %d crash 0 timeout 0 skip 0\n", pass + fail, pass, fail);
	fflush(records);
	return end_run(run, sizeof run, fail != 0);
}
