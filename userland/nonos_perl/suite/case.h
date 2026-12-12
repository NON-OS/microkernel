/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case: its perl run from t/ with the standard input on an empty file
 * and the standard output and error on CASE_OUT, which the next case
 * writes over, so the output of the whole suite never fills /tmp. The
 * descriptors 0, 1 and 2 of the runner are kept aside and put back after
 * it, whatever the case closed. A case that cannot be set up, has no
 * memory for its perl or whose output cannot be read back fails with the
 * reason: the system under test failed, so it is never a skip. Included
 * by runner.c after tap.h and env.h; runner.c makes the work directory
 * current again before each case.
 */
#define CASE_OUT "perl-test.out"
#define CASE_IN "perl-test.in"

static int kept[3] = { -1, -1, -1 };

static void keep_std(void)
{
	for (int i = 0; i < 3; i++) kept[i] = fcntl(i, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
}

static void put_back_std(void)
{
	for (int i = 0; i < 3; i++)
		if (kept[i] < 0 ? close(i) && errno != EBADF : dup2(kept[i], i) < 0)
			record("perl-test: descriptor %d not put back: %s\n", i, strerror(errno));
}

/* The verdict of t/NAME, run with the work directory current. */
static enum verdict run_case(const char *name, char *why, size_t n)
{
	int in = open(CASE_IN, O_RDONLY | O_CREAT | O_CLOEXEC, 0644);
	int out = open(CASE_OUT, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	int set = in >= 0 && out >= 0 && !chdir("t");
	int err = set ? 0 : errno;
	fflush(stdout);
	fflush(stderr);
	set = set && dup2(in, 0) == 0 && dup2(out, 1) == 1 && dup2(out, 2) == 2;
	if (!set && !err) err = errno;
	int status = set ? perl_test_file(name) : -1;
	if (!set) snprintf(why, n, "cannot run: %s", strerror(err));
	else if (status < 0) snprintf(why, n, "cannot run: no memory for a perl");
	put_back_std();
	if (put_back_env()) record("perl-test: the environment not put back: %s\n", strerror(errno));
	if (in >= 0) close(in);
	FILE *f = status >= 0 && !lseek(out, 0, SEEK_SET) ? fdopen(out, "r") : NULL;
	if (!f) {
		if (status >= 0) snprintf(why, n, "its output is not readable: %s", strerror(errno));
		if (out >= 0) close(out);
		return V_FAIL;
	}
	enum verdict v = grade(f, status, why, n);
	fclose(f);
	return v;
}
