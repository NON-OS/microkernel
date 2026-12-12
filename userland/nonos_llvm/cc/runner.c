/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * cc-test: the carried files written out under the work directory
 * (/tmp/cc, or CC_TEST_WORK), then the steps of steps.c in order, one
 * record each (RUN, then PASS or FAIL with its reason) and a SUMMARY line
 * in the form tools/nonos_libc_compare reads.
 *
 *   cc-test            every step
 *   cc-test N          from step N
 *   cc-test resume     after a step that ended the process: that step is a
 *                      CRASH and the run goes on from the next one
 *
 * The place (next step and counts) is kept in the file `at` of the work
 * directory, written before each step.
 */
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

enum { N_PASS, N_FAIL, N_CRASH };
static int counts[3];
static FILE *records;

static void place(int i)
{
	FILE *f = fopen("at", "w");
	if (!f || fprintf(f, "%d %d %d %d\n", i, counts[N_PASS], counts[N_FAIL], counts[N_CRASH]) < 0 || fclose(f))
		fprintf(records, "PLACE %d not written: %s\n", i, strerror(errno));
	fflush(records);
}

/* The step a resume starts from; -1 when no run left a place. */
static int resumed(void)
{
	int i = -1;
	FILE *f = fopen("at", "r");
	if (!f) return -1;
	if (fscanf(f, "%d %d %d %d", &i, &counts[N_PASS], &counts[N_FAIL], &counts[N_CRASH]) != 4) i = -1;
	fclose(f);
	if (i < 0 || i > cc_test_steps) return -1;
	if (i < cc_test_steps) {
		fprintf(records, "CRASH %s (it ended the process or was stopped)\n", cc_test_step_name(i));
		counts[N_CRASH]++;
		i++;
	}
	return i;
}

int main(int argc, char **argv)
{
	const char *work = getenv("CC_TEST_WORK");
	int fd = dup(STDOUT_FILENO);
	if (fd < 0 || !(records = fdopen(fd, "w"))) return 2;
	if (unpack_suite(work ? work : "/tmp/cc", cc_test_pack,
	                 (unsigned long)(cc_test_pack_end - cc_test_pack))
	    || (mkdir("out", 0755) && errno != EEXIST)) {
		fprintf(records, "cc-test: the carried files were not written: %s\n", strerror(errno));
		return 2;
	}
	int from = 0;
	if (argc > 1 && !strcmp(argv[1], "resume")) {
		if ((from = resumed()) < 0) from = 0;
		else if (from == cc_test_steps) {
			fprintf(records, "SUMMARY already complete in this boot\n");
			return 0;
		}
	} else if (argc > 1) {
		char *end;
		long n = strtol(argv[1], &end, 10);
		if (*end || n < 0 || n >= cc_test_steps) {
			fprintf(records, "usage: cc-test [N | resume], N below %d\n", cc_test_steps);
			return 2;
		}
		from = (int)n;
	}
	for (int i = from; i < cc_test_steps; i++) {
		char why[512] = "";
		place(i);
		fprintf(records, "RUN %d %s\n", i, cc_test_step_name(i));
		fflush(records);
		int rc = cc_test_step(i, why, sizeof why);
		counts[rc == CC_PASS ? N_PASS : N_FAIL]++;
		fprintf(records, "%s %s%s%s\n", rc == CC_PASS ? "PASS" : "FAIL", cc_test_step_name(i), *why ? ": " : "", why);
		fflush(records);
	}
	place(cc_test_steps);
	int total = counts[N_PASS] + counts[N_FAIL] + counts[N_CRASH];
	fprintf(records, "SUMMARY total %d pass %d fail %d crash %d timeout 0 skip 0\n", total,
	        counts[N_PASS], counts[N_FAIL], counts[N_CRASH]);
	return counts[N_FAIL] || counts[N_CRASH];
}
