/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case: the main of one test module, called as lit runs the program of
 * the test, its standard input an empty file, its standard output in
 * OUT_FILE and its standard error in ERR_FILE, the descriptors 0 to 2 put
 * back after it. The case passes when its main returns 0 and its standard
 * output meets its CHECK directives (check.h), which is what
 * `%target-run %t/a.out | %FileCheck %s` holds a test to. An output over
 * OUT_MAX bytes fails the case. Included by runner.c.
 */
#include "check.h"

#define OUT_FILE "swift-embedded-test.out"
#define ERR_FILE "swift-embedded-test.err"
#define IN_FILE "swift-embedded-test.in"
#define OUT_MAX (1 << 20)

enum verdict { V_PASS, V_FAIL };
static int saved_std[3] = { -1, -1, -1 };
static char out_buf[OUT_MAX + 1];

static void keep_std(void)
{
	for (int fd = 0; fd < 3; fd++) {
		saved_std[fd] = fcntl(fd, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
		if (saved_std[fd] < 0) {
			record("swift-embedded-test: descriptor %d cannot be kept: %s\n", fd, strerror(errno));
			_exit(2);
		}
	}
}

static void put_back_std(void)
{
	fflush(stdout);
	fflush(stderr);
	for (int fd = 0; fd < 3; fd++)
		if (dup2(saved_std[fd], fd) < 0) {
			record("swift-embedded-test: descriptor %d cannot be put back: %s\n", fd,
				strerror(errno));
			_exit(2);
		}
}

/* The output of the case into out_buf: its size, or -1 with errno. */
static long read_back(void)
{
	int fd = open(OUT_FILE, O_RDONLY | O_CLOEXEC);
	size_t got = 0;
	if (fd < 0) return -1;
	for (;;) {
		ssize_t r = read(fd, out_buf + got, OUT_MAX + 1 - got);
		if (r < 0 && errno == EINTR) continue;
		if (r <= 0 || (got += (size_t)r) > OUT_MAX) {
			int e = r < 0 ? errno : EFBIG;
			close(fd);
			if (r == 0) return (long)got;
			errno = e;
			return -1;
		}
	}
}

static enum verdict run_case(int i, char *why, size_t size)
{
	char *args[] = { "swift-embedded-test", 0 };
	int in = open(IN_FILE, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	int fd = open(OUT_FILE, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	int err = open(ERR_FILE, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	int ok = in >= 0 && fd >= 0 && err >= 0 && dup2(in, 0) >= 0 && dup2(fd, 1) >= 0 &&
		dup2(err, 2) >= 0;
	int e = errno;
	if (in >= 0) close(in);
	if (fd >= 0) close(fd);
	if (err >= 0) close(err);
	if (!ok) {
		put_back_std();
		snprintf(why, size, "the case cannot be set up: %s", strerror(e));
		return V_FAIL;
	}
	int code = swift_cases[i].entry(1, args);
	put_back_std();
	if (code != 0) {
		snprintf(why, size, "exit %d", code);
		return V_FAIL;
	}
	long n = read_back();
	if (n < 0) {
		snprintf(why, size, "the output cannot be read back: %s", strerror(errno));
		return V_FAIL;
	}
	out_buf[n] = 0;
	return meets(out_buf, (size_t)n, swift_cases[i].checks, why, size) ? V_FAIL : V_PASS;
}
