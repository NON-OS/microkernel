/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * lua-test: the Lua interpreter with its official test suite carried
 * inside, one file of the suite a case. `lua-test` starts from the first
 * case, `lua-test N` from case N (the counts are then of the cases from N
 * on, the total still of the whole list), `lua-test resume` from the place
 * the last run left. Records: RUN N NAME, then PASS NAME or FAIL NAME (WHY);
 * CRASH NAME on a resume, for a case that ended the process or was
 * stopped; BATCH where a batch stops; and a final SUMMARY. The place and
 * the suite live under /tmp (LUA_TEST_ROOT names another directory).
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#include "lua.h"
#include "lauxlib.h"
#include "lualib.h"

#include "suite.h"
#include "records.h"
#include "cases.h"
#include "place.h"
#include "unpack.h"
#include "run.h"
#include "shell_path.h"

#define BATCH_SECONDS 240 /* a batch stops at a case boundary after this long */

static long whole(const char *text, long otherwise)
{
	char *end;
	errno = 0;
	long v = text ? strtol(text, &end, 10) : otherwise;
	return text && (errno || end == text || *end || v < 0) ? otherwise : v;
}

static int say_summary(void)
{
	record("SUMMARY total %d pass %d fail %d crash %d timeout 0 skip %d\n", n_cases + n_skips,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], n_skips);
	mark(n_cases, 'd');
	int fd = open(done_path, O_WRONLY | O_CREAT, 0644);
	if (fd < 0 || close(fd)) record("DONE mark not written: %s\n", strerror(errno));
	return counts[C_FAIL] + counts[C_CRASH] != 0;
}

int main(int argc, char **argv)
{
	const char *root = getenv("LUA_TEST_ROOT");
	char work[96];
	int from = 0, first = 1;
	long batch_seconds = whole(getenv("LUA_TEST_BATCH"), BATCH_SECONDS);
	if (!root || !root[0]) root = "/tmp";
	if (strlen(root) > 64) return 2;
	snprintf(work, sizeof work, "%s/lua-test", root);
	snprintf(at_path, sizeof at_path, "%s/lua-test.at", root);
	snprintf(done_path, sizeof done_path, "%s/lua-test.done", root);
	setvbuf(stdout, 0, _IOLBF, 0);
	start_records();
	if (shell_path()) return record("lua-test: could not set PATH: %s\n", strerror(errno)), 2;
	if (read_cases()) {
		record("lua-test: the carried case list is not readable\n");
		return 2;
	}
	if (argc > 1 && !strcmp(argv[1], "resume")) {
		if (!access(done_path, F_OK)) {
			record("SUMMARY already complete in this boot\n");
			return 0;
		}
		from = resume(&first);
	} else {
		long n = argc > 1 ? whole(argv[1], -1) : 0;
		/* N one past the last case runs none and gives the summary: a new
		 * boot starts there once the last case was begun and not ended. */
		if (n < 0 || n > n_cases) {
			record("lua-test: usage: lua-test [resume | N], N from 0 to %d\n", n_cases);
			return 2;
		}
		from = (int)n;
		/* A new run: the done mark of an earlier one no longer holds. */
		if (unlink(done_path) && errno != ENOENT) {
			record("lua-test: could not clear %s: %s\n", done_path, strerror(errno));
			return 2;
		}
	}
	if (unpack_suite(work)) {
		record("lua-test: could not write the suite under %s: %s\n", work, strerror(errno));
		return 2;
	}
	at_fd = open(at_path, O_RDWR | O_CREAT, 0644);
	for (int i = 0; first && i < n_skips; i++) record("SKIP %s: %s\n", skips[i].name, skips[i].why);
	long batch = now();
	if (batch < 0) {
		record("lua-test: no monotonic clock: %s\n", strerror(errno));
		return 2;
	}
	for (int i = from; i < n_cases; i++) {
		char why[160];
		/* A clock that stops answering ends the batch as well. */
		long t = i > from ? now() : batch;
		if (i > from && (t < 0 || t - batch >= batch_seconds)) {
			mark(i, 'n');
			record("BATCH stops before %d %s: run lua-test resume\n", i, cases[i].name);
			return 0;
		}
		record("RUN %d %s\n", i, cases[i].name);
		mark(i, 'r');
		if (run_case(&cases[i], why, sizeof why)) {
			counts[C_FAIL]++;
			record("FAIL %s (%s)\n", cases[i].name, why);
		} else {
			counts[C_PASS]++;
			record("PASS %s\n", cases[i].name);
		}
	}
	return say_summary();
}
