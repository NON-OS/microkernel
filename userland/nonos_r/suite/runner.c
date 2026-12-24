/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * r-test: R 4.6.2 linked whole into one program (embed.c, end.c) with the
 * test files of the release as one pack in NONOS-TOOLS, R_TEST_PACK (default
 * /toolchains/r-test/r-test.pack, read by pack.h), written out under
 * R_TEST_ROOT/r-test (default /tmp) by userland/nonos_ruby/suite/unpack.h,
 * which becomes the current directory. One file of tests/ a process, as
 * `R --vanilla < FILE` runs it under make check: `r-test` starts from the
 * first line of cases.txt, `r-test N` from line N, `r-test resume` from
 * the place (userland/nonos_perl/suite/place.h, R_TEST_ROOT/r-test.at).
 * A resume first gives the verdict of the file the last process ran from
 * its end record (case.h), or CRASH when it left none; then SKIP for each
 * skip line up to the next run line, RUN, and that file runs until R ends
 * the process (end.c: BATCH). With no run line left: SUMMARY. R_TEST_HOME
 * names another R_HOME than the carried R/ (the Linux reference). A broken
 * pack or case list stops with status 2: never a skip.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#include "records.h"
#include "cases.h"
#include "place.h"
#include "unpack.h"
#include "start.h"
#include "case.h"
#include "pack.h"

static int current = -1;
static long began;

/* The end record, then the place past the case, then BATCH: called by
 * end.c as R ends the process with status. */
static void ended(int status)
{
	char b[32];
	int n = snprintf(b, sizeof b, "%d %d\n", current, status);
	int fd = open(end_path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	int ok = fd >= 0 && write(fd, b, (size_t)n) == n;
	if (fd >= 0 && close(fd)) ok = 0;
	if (ok) mark(current + 1, 'n');
	else record("END %s not written: %s\n", cases[current].name, strerror(errno));
	long t = now();
	record("BATCH ends after %d %s with status %d in %ld s: run r-test resume\n", current,
		cases[current].name, status, t < 0 || began < 0 ? -1L : t - began);
}

static int summary(void)
{
	record("SUMMARY total %d pass %d fail %d crash %d timeout 0 skip %d\n", n_cases,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], counts[C_SKIP]);
	mark(n_cases, 'd');
	int fd = open(done_path, O_WRONLY | O_CREAT, 0644);
	if (fd < 0 || close(fd)) record("DONE mark not written: %s\n", strerror(errno));
	if (unlink(end_path) && errno != ENOENT) record("END mark not cleared: %s\n", strerror(errno));
	return counts[C_FAIL] + counts[C_CRASH] != 0;
}

static int refuse(const char *what)
{
	record("r-test: %s: %s\n", what, strerror(errno));
	return 2;
}

int main(int argc, char **argv)
{
	const char *root = getenv("R_TEST_ROOT"), *home = getenv("R_TEST_HOME");
	char own_home[128], save[160], in[160], out[sizeof in];
	int first = 1, status = 0, started = 0;
	if (!root || !root[0]) root = "/tmp";
	if (strlen(root) > 64) return 2;
	snprintf(work, sizeof work, "%s/r-test", root);
	snprintf(at_path, sizeof at_path, "%s/r-test.at", root);
	snprintf(done_path, sizeof done_path, "%s/r-test.done", root);
	snprintf(end_path, sizeof end_path, "%s/r-test.end", root);
	snprintf(own_home, sizeof own_home, "%s/R", work);
	if (!home || !home[0]) home = own_home;
	setvbuf(stdout, 0, _IOLBF, 0);
	start_records();
	if (place_pack(work)) return refuse("could not place the pack");
	if (read_cases()) return refuse("the carried case list is not readable");
	int resuming = argc > 1 && !strcmp(argv[1], "resume");
	if (resuming && !access(done_path, F_OK)) {
		record("SUMMARY already complete in this boot\n");
		return 0;
	}
	char state = resuming ? place_state() : 0;
	int from = start(argc, argv, &first);
	if (from < 0) return 2;
	int pending = pending_case(state, from, &status);
	at_fd = open(at_path, O_RDWR | O_CREAT | O_CLOEXEC, 0644);
	if (at_fd < 0) return refuse("the place file is not writable");
	int j = from;
	while (j < n_cases && !cases[j].run) j++;
	int compare = pending >= 0 && needs_r(&cases[pending], status, save, sizeof save);
	const struct r_case *env = j < n_cases ? &cases[j] : pending >= 0 ? &cases[pending] : 0;
	paths(j, in, out, sizeof in);
	if (env && (set_env(env, home) || chdir("tests") || streams(in, out))) return refuse("could not set up the case");
	if (compare) {
		mark(pending, 'r');
		if (r_test_start_r()) return refuse("R did not start");
		started = 1;
	}
	if (pending >= 0) verdict(pending, status, compare, save);
	for (int i = from; i < j; i++, counts[C_SKIP]++) record("SKIP %s: %s\n", cases[i].name, cases[i].why);
	if (j == n_cases) return summary();
	mark(j, 'r');
	if (unlink(end_path) && errno != ENOENT) return refuse("could not clear the end record");
	record("RUN %d %s\n", j, cases[j].name);
	current = j;
	began = now();
	r_test_on_end(ended);
	if (!started && r_test_start_r()) return refuse("R did not start");
	r_test_run();
	return 2;
}
