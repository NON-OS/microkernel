/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * perl-test: the NONOS perl with chosen files of its test suite, the
 * library they load and the case list carried inside as one pack (pack.c,
 * written out by unpack.h of userland/nonos_ruby/suite), one file of t/ a
 * case, each in a perl of its own (interp.c). `perl-test` starts from the
 * first case, `perl-test N` from case N (the counts are then of the cases
 * from N on, the total still of the whole list), `perl-test resume` from
 * the place the last run left. Records: RUN N NAME, then PASS NAME (N
 * tests), FAIL NAME (WHY) or SKIP NAME: WHY; SKIP for each file the list
 * leaves out, with its reason; CRASH NAME on a resume, for a case that
 * ended the process or was stopped; BATCH where a batch stops; and a final
 * SUMMARY. The place and the files live under /tmp (PERL_TEST_ROOT names
 * another directory).
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#include "interp.h"
#include "records.h"
#include "cases.h"
#include "place.h"
#include "unpack.h"
#include "tap.h"
#include "env.h"
#include "case.h"
#include "start.h"

/* A batch stops at a case boundary once it has run this long. */
#define BATCH_SECONDS 240

extern const unsigned char perl_test_pack[], perl_test_pack_end[];

static int say_summary(void)
{
	record("SUMMARY total %d pass %d fail %d crash %d timeout 0 skip %d\n", n_cases + n_skips,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], counts[C_SKIP] + n_skips);
	mark(n_cases, 'd');
	int fd = open(done_path, O_WRONLY | O_CREAT, 0644);
	if (fd < 0 || close(fd)) record("DONE mark not written: %s\n", strerror(errno));
	return counts[C_FAIL] + counts[C_CRASH] != 0;
}

int main(int argc, char **argv, char **env)
{
	const char *root = getenv("PERL_TEST_ROOT");
	char work[96], here[160];
	int first = 1;
	long batch_seconds = whole(getenv("PERL_TEST_BATCH"), BATCH_SECONDS);
	perl_test_init(&argc, &argv, &env);
	if (!root || !root[0]) root = "/tmp";
	if (strlen(root) > 64) return 2;
	snprintf(work, sizeof work, "%s/perl-test", root);
	snprintf(at_path, sizeof at_path, "%s/perl-test.at", root);
	snprintf(done_path, sizeof done_path, "%s/perl-test.done", root);
	setvbuf(stdout, 0, _IOLBF, 0);
	start_records();
	keep_std();
	if (keep_env()) {
		record("perl-test: no memory to keep the environment\n");
		return 2;
	}
	unsigned long len = (unsigned long)(perl_test_pack_end - perl_test_pack);
	if (unpack_suite(work, perl_test_pack, len) || !getcwd(here, sizeof here)) {
		record("perl-test: could not write the suite under %s: %s\n", work, strerror(errno));
		return 2;
	}
	if (read_cases()) {
		record("perl-test: the carried case list is not readable\n");
		return 2;
	}
	if (argc > 1 && !strcmp(argv[1], "resume") && !access(done_path, F_OK)) {
		record("SUMMARY already complete in this boot\n");
		return 0;
	}
	int from = start(argc, argv, &first);
	if (from < 0) return 2;
	at_fd = open(at_path, O_RDWR | O_CREAT | O_CLOEXEC, 0644);
	if (at_fd < 0) {
		record("perl-test: the place file %s is not writable: %s\n", at_path, strerror(errno));
		return 2;
	}
	for (int i = 0; first && i < n_skips; i++) record("SKIP %s: %s\n", skips[i].name, skips[i].why);
	long batch = now();
	if (batch < 0) {
		record("perl-test: no monotonic clock: %s\n", strerror(errno));
		return 2;
	}
	for (int i = from; i < n_cases; i++) {
		char why[200];
		/* A clock that stops answering ends the batch as well. */
		long t = i > from ? now() : batch;
		if (i > from && (t < 0 || t - batch >= batch_seconds)) {
			mark(i, 'n');
			record("BATCH stops before %d %s: run perl-test resume\n", i, cases[i].name);
			return 0;
		}
		if (chdir(here)) {
			record("perl-test: the work directory %s is gone: %s\n", here, strerror(errno));
			return 2;
		}
		record("RUN %d %s\n", i, cases[i].name);
		mark(i, 'r');
		enum verdict v = run_case(cases[i].name, why, sizeof why);
		counts[v == V_PASS ? C_PASS : v == V_SKIP ? C_SKIP : C_FAIL]++;
		if (v == V_PASS) record("PASS %s (%s)\n", cases[i].name, why);
		else if (v == V_SKIP) record("SKIP %s: %s\n", cases[i].name, why);
		else record("FAIL %s (%s)\n", cases[i].name, why);
	}
	return say_summary();
}
