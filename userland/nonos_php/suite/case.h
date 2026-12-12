/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case, as run-tests.php runs a test: SKIPIF as NAME.skip.php, and a
 * test it skips ends there; then FILE as NAME.php, then CLEAN as
 * NAME.clean.php, its output left out; each in an engine of its own with
 * the INI settings of the test (sapi.c), and removed after. While it runs
 * 0 is on an empty file and 1 and 2 on CASE_OUT, read back after each
 * script, as run-tests.php reads both; all three are put back after. What
 * putenv() and umask() change the request puts back itself (the request
 * shutdown of ext/standard/basic_functions.c). A case that cannot be read,
 * written, started or read back (no memory for its output too) fails
 * with the reason: the system under test failed, so it is never a skip.
 * Included by runner.c after compare.h, with the work directory current.
 */
#define CASE_OUT "php-test.out"
#define CASE_IN "php-test.in"

static int kept[3] = { -1, -1, -1 };
static int case_fd = -1;
static struct php_test_out out, clean_out;

static void keep_std(void)
{
	for (int i = 0; i < 3; i++) kept[i] = fcntl(i, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
}

static void put_back_std(void)
{
	for (int i = 0; i < 3; i++)
		if (kept[i] < 0 ? close(i) && errno != EBADF : dup2(kept[i], i) < 0)
			record("php-test: descriptor %d not put back: %s\n", i, strerror(errno));
}

/* What the script wrote to 1 and 2 (CASE_OUT, also open as case_fd, so a
 * script that closes them takes nothing away) read into O; else -1, errno set. */
static int read_back(struct php_test_out *o)
{
	o->len = 0;
	o->over = 0;
	off_t end = lseek(case_fd, 0, SEEK_END);
	if (end < 0 || lseek(case_fd, 0, SEEK_SET)) return -1;
	size_t want = (size_t)end;
	if (want > PHP_TEST_OUT_MAX) {
		want = PHP_TEST_OUT_MAX;
		o->over = 1;
	}
	if (want + 1 > o->cap) {
		char *t = realloc(o->text, want + 1);
		if (!t) {
			errno = ENOMEM;
			return -1;
		}
		o->text = t;
		o->cap = want + 1;
	}
	while (o->len < want) {
		ssize_t r = read(case_fd, o->text + o->len, want - o->len);
		if (r < 0 && errno == EINTR) continue;
		if (r <= 0) return -1;
		o->len += (size_t)r;
	}
	return 0;
}

/* 0 once the script of B ran as PATH, its output in O; -1 with WHY. */
static int run_script(const char *path, const struct block *b, const struct block *ini,
	struct php_test_out *o, char *why, size_t n)
{
	if (write_script(path, b)) {
		snprintf(why, n, "cannot run: %s not written: %s", path, strerror(errno));
		return -1;
	}
	int r = lseek(case_fd, 0, SEEK_SET) || ftruncate(case_fd, 0) || dup2(case_fd, 1) != 1 || dup2(case_fd, 2) != 2 ? -2 : 0;
	if (!r) r = php_test_script(path, ini->at, ini->len);
	fflush(stdout);
	fflush(stderr);
	if (!r && read_back(o)) r = -2;
	if (r == -1) snprintf(why, n, "cannot run: the engine or its request did not start");
	if (r == -2) snprintf(why, n, "cannot run: the output of %s not set up or read back: %s", path, strerror(errno));
	unlink(path);
	return r;
}

static enum verdict run_steps(const char *name, char *why, size_t n)
{
	struct block b[B_N];
	char path[128];
	if (read_case(name, b)) {
		snprintf(why, n, "cannot run: the carried case is not readable");
		return V_FAIL;
	}
	if (b[B_SKIPIF].has) {
		snprintf(path, sizeof path, "%s.skip.php", name);
		if (run_script(path, &b[B_SKIPIF], &b[B_INI], &out, why, n)) return V_FAIL;
		if (skipped(&out, why, n)) return V_SKIP;
	}
	snprintf(path, sizeof path, "%s.php", name);
	if (run_script(path, &b[B_FILE], &b[B_INI], &out, why, n)) return V_FAIL;
	if (b[B_CLEAN].has) {
		snprintf(path, sizeof path, "%s.clean.php", name);
		if (run_script(path, &b[B_CLEAN], &b[B_INI], &clean_out, why, n)) return V_FAIL;
	}
	return grade(&out, b, why, n);
}

/* The verdict of the case NAME, run with the work directory current. */
static enum verdict run_case(const char *name, char *why, size_t n)
{
	int in = open(CASE_IN, O_RDONLY | O_CREAT | O_CLOEXEC, 0644);
	case_fd = open(CASE_OUT, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	fflush(stdout);
	fflush(stderr);
	int set = in >= 0 && case_fd >= 0 && dup2(in, 0) == 0;
	int err = errno;
	enum verdict v = V_FAIL;
	if (set) v = run_steps(name, why, n);
	else snprintf(why, n, "cannot run: %s", strerror(err));
	put_back_std();
	if (in >= 0) close(in);
	if (case_fd >= 0) close(case_fd);
	case_fd = -1;
	return v;
}
