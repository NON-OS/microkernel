/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * swift-embedded-test: the executable tests of test/embedded of the pinned
 * Swift source that cases.txt runs, each compiled ahead by the pinned
 * compiler as Embedded Swift into a module of its own, all linked into one
 * NONOS program with the table of cases.c (cases.h), one test a case
 * (case.h). `swift-embedded-test` starts from the first case,
 * `swift-embedded-test N` from case N (the counts are then of the cases
 * from N on, the total still of the whole list), `swift-embedded-test
 * resume` from the place the last run left. Records: RUN N NAME, then PASS
 * NAME or FAIL NAME (WHY); SKIP for each test the list leaves out, with its
 * reason; CRASH NAME on a resume, for a case that ended the process or was
 * stopped; BATCH where a batch stops; and a final SUMMARY. The files live
 * under /tmp (SWIFT_EMBEDDED_TEST_ROOT names another directory).
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include "cases.h"
#include "records.h"

static const struct swift_case *const cases = swift_cases;
static int n_cases;

#include "place.h"
#include "start.h"
#include "case.h"

/* A batch stops at a case boundary once it has run this long. */
#define BATCH_SECONDS 240

static int say_summary(void)
{
	record("SUMMARY total %d pass %d fail %d crash %d timeout 0 skip %d\n",
		n_cases + swift_n_skips, counts[C_PASS], counts[C_FAIL], counts[C_CRASH], swift_n_skips);
	mark(n_cases, 'd');
	int fd = open(done_path, O_WRONLY | O_CREAT | O_CLOEXEC, 0644);
	if (fd < 0 || close(fd)) record("DONE mark not written: %s\n", strerror(errno));
	return counts[C_FAIL] + counts[C_CRASH] != 0;
}

int main(int argc, char **argv)
{
	const char *root = getenv("SWIFT_EMBEDDED_TEST_ROOT");
	int first = 1;
	long batch_seconds = whole(getenv("SWIFT_EMBEDDED_TEST_BATCH"), BATCH_SECONDS);
	if (!root || !root[0]) root = "/tmp";
	n_cases = swift_n_cases;
	setvbuf(stdout, 0, _IOLBF, 0);
	start_records();
	if (places(root) || chdir(root)) {
		record("swift-embedded-test: the directory %s is not usable: %s\n", root, strerror(errno));
		return 2;
	}
	keep_std();
	if (argc > 1 && !strcmp(argv[1], "resume") && !access(done_path, F_OK)) {
		record("SUMMARY already complete in this boot\n");
		return 0;
	}
	int from = start(argc, argv, &first);
	if (from < 0) return 2;
	at_fd = open(at_path, O_RDWR | O_CREAT | O_CLOEXEC, 0644);
	if (at_fd < 0) {
		record("swift-embedded-test: the place file %s is not writable: %s\n", at_path,
			strerror(errno));
		return 2;
	}
	for (int i = 0; first && i < swift_n_skips; i++)
		record("SKIP %s: %s\n", swift_skips[i].name, swift_skips[i].why);
	long batch = now();
	if (batch < 0) {
		record("swift-embedded-test: no monotonic clock: %s\n", strerror(errno));
		return 2;
	}
	for (int i = from; i < n_cases; i++) {
		char why[200] = "";
		/* A clock that stops answering ends the batch as well. */
		long t = i > from ? now() : batch;
		if (i > from && (t < 0 || t - batch >= batch_seconds)) {
			mark(i, 'n');
			record("BATCH stops before %d %s: run swift-embedded-test resume\n", i, cases[i].name);
			return 0;
		}
		record("RUN %d %s\n", i, cases[i].name);
		mark(i, 'r');
		enum verdict v = run_case(i, why, sizeof why);
		counts[v == V_PASS ? C_PASS : C_FAIL]++;
		if (v == V_PASS) record("PASS %s\n", cases[i].name);
		else record("FAIL %s (%s)\n", cases[i].name, why);
	}
	return say_summary();
}
