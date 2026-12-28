/* Runner entry and progress accounting for the linked C and C++ suites. */
#include <errno.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <pthread.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <signal.h>
#include <sys/syscall.h>
#include <sys/utsname.h>
#include <time.h>
#include <unistd.h>

extern const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[];
/* Run threaded cases on the worker. Mark resource-heavy or known
 * failures for a fresh process before the next case. */
enum { T_THREADS = 1, T_FILLS = 2 };
extern const char *t_skips[][2], *t_known[][2];
extern volatile int t_status;

/* Why the case `name` is known to fail on NONOS (build-libc-test.sh), or 0. */
static const char *known_why(const char *name)
{
	for (int i = 0; t_known[i][0]; i++)
		if (!strcmp(t_known[i][0], name)) return t_known[i][1];
	return 0;
}

#include "runner_stubs.h"

/* Another suite linked around this runner (libcxx-test) keeps its own place. */
#ifndef AT_FILE
#define AT_FILE "/tmp/libc-test.at"
#define DONE_FILE "/tmp/libc-test.done"
#endif
#define TEST_SECONDS 120
#define BATCH_SECONDS 240

#include "runner_records.h"
#include "runner_session.h"
#include "runner_resume.h"
#include "runner_workspace.h"

#include "runner_worker.h"
#include "runner_done.h"

/* Memory held back while a test fills the rest, and given back before the
 * runner writes its mark: touched, so it is backed and not merely reserved. */
#define SPARE_BYTES (1 << 20)
static void *held_back(void)
{
	void *p = mmap(0, SPARE_BYTES, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
	if (p == MAP_FAILED) return 0;
	memset(p, 1, SPARE_BYTES);
	return p;
}

int main(int argc, char **argv)
{
	int from = 0, n = 0, first = 1, skip = 0;
	while (t_table[n].name) n++;
	setvbuf(stdout, 0, _IOLBF, 0);
	start_records();
	if (argc > 1 && !strcmp(argv[1], "resume")) {
		if (!access(DONE_FILE, F_OK)) {
			said_again();
			return 0;
		}
		from = resume(n, &first);
	} else if (argc > 1) {
		from = atoi(argv[1]);
	}
#ifdef RUNNER_ROOT_WORKSPACE
	if (prepare_root_workspace()) {
		record("could not prepare the test workspace: %s\n", strerror(errno));
		return 2;
	}
#endif
	at_fd = open(AT_FILE, O_RDWR | O_CREAT, 0644);
	if (start_worker()) {
		record("could not start the worker thread for tests that start threads\n");
		return 2;
	}
	for (int r = 0; r < RLIM_NLIMITS; r++) getrlimit(r, &saved[r]);
	for (int i = 0; t_skips[i][0]; i++, skip++)
		if (first) record("SKIP %s: %s\n", t_skips[i][0], t_skips[i][1]);
	for (int i = 0; first && t_known[i][0]; i++) record("KNOWN %s: %s\n", t_known[i][0], t_known[i][1]);
	long batch = now();
	for (int i = from; i < n; i++) {
		if (i > from && now() - batch > BATCH_SECONDS) {
			mark(i, 'n');
			record("BATCH stops before %d %s: run libc-test resume\n", i, t_table[i].name);
			return 0;
		}
		record("RUN %d %s\n", i, t_table[i].name);
		t_status = 0;
		started = now();
		mark(i, 'r');
		void *spare = t_table[i].flags & T_FILLS ? held_back() : 0;
		int r = run(i);
		if (spare) munmap(spare, SPARE_BYTES);
		fflush(stdout);
		for (int r2 = 0; r2 < RLIM_NLIMITS; r2++) setrlimit(r2, &saved[r2]);
		if (r == -2) { counts[C_CRASH]++; record("CRASH %s (its thread died)\n", t_table[i].name); }
		else if (r < 0) { counts[C_TIMEOUT]++; record("FAIL %s (timed out after %d s)\n", t_table[i].name, TEST_SECONDS); }
		else if (known_why(t_table[i].name)) {
			/* A known failure is counted apart; one that passes is a
			 * failure of the list, which then names a case that no
			 * longer fails. */
			if (r == 0 && t_status == 0) {
				counts[C_FAIL]++;
				record("FAIL %s (passed, but the known list says it fails: take it off the list)\n",
					t_table[i].name);
			} else {
				counts[C_KNOWN]++;
				record("XFAIL %s (status %d): %s\n", t_table[i].name, r ? r : t_status,
					known_why(t_table[i].name));
			}
		}
		else if (r == 0 && t_status == 0) { counts[C_PASS]++; record("PASS %s\n", t_table[i].name); }
		else { counts[C_FAIL]++; record("FAIL %s (status %d)\n", t_table[i].name, r ? r : t_status); }
		if (i + 1 < n && ((t_table[i].flags & T_FILLS) || lost_standard_streams())) {
			mark(i + 1, 'n');
			record("BATCH stops after %d %s: run libc-test resume\n", i, t_table[i].name);
			return 0;
		}
	}
	char summary[160];
	snprintf(summary, sizeof summary, "SUMMARY total %d pass %d fail %d known %d crash %d timeout %d skip %d\n",
		n + skip, counts[C_PASS], counts[C_FAIL], counts[C_KNOWN], counts[C_CRASH], counts[C_TIMEOUT], skip);
	record("%s", summary);
	mark(n, 'd');
	close(at_fd);
	keep_summary(summary);
	return counts[C_FAIL] + counts[C_CRASH] + counts[C_TIMEOUT] != 0;
}
