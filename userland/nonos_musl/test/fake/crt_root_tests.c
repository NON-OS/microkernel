/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The start rule of crt1.c (start_root.h), for crt_tests: a header with no
 * cwd= starts a process that holds IPC in the root MkFileRoot answers; a
 * cwd= wins; without IPC MkFileRoot is never called; a failure changes
 * nothing.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "fake_root.h"

void _start_c(long *p);
extern char __nonos_start_cwd[256];

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static const unsigned char bare[] = "cc-test\0-v";
static const unsigned char no_cwd[] = "\x01nonos-start/1\0env=K=V\0\x01\0cc-test";
static const unsigned char with_cwd[] = "\x01nonos-start/1\0cwd=/work\0\x01\0cc-test";

static void start(const unsigned char *blob, size_t len, int ipc, const char *root, long answer)
{
	memset(__nonos_start_cwd, 0, sizeof __nonos_start_cwd);
	fake_ipc = ipc;
	fake_root_path = root;
	fake_root_answer = answer;
	fake_root_asks = 0;
	fake_args(blob, len, 0);
	_start_c(0);
}

int c6_rooted_start(void)
{
	start(bare, sizeof bare - 1, 1, "/tmp/cc-test/1.2", 0);
	CHECK(!strcmp(__nonos_start_cwd, "/tmp/cc-test/1.2"), "no header: starts in \"%s\"", __nonos_start_cwd);
	start(no_cwd, sizeof no_cwd - 1, 1, "/tmp/cc-test/1.2", 0);
	CHECK(!strcmp(__nonos_start_cwd, "/tmp/cc-test/1.2"), "a header with no cwd=: \"%s\"", __nonos_start_cwd);
	CHECK(fake_root_asks == 1, "MkFileRoot asked %ld times", fake_root_asks);
	return 0;
}

int c7_cwd_wins(void)
{
	start(with_cwd, sizeof with_cwd - 1, 1, "/tmp/cc-test/1.2", 0);
	CHECK(!strcmp(__nonos_start_cwd, "/work"), "starts in \"%s\", not the cwd= of the header", __nonos_start_cwd);
	CHECK(fake_root_asks == 0, "MkFileRoot asked %ld times with a cwd=", fake_root_asks);
	return 0;
}

int c8_no_ipc_no_ask(void)
{
	start(bare, sizeof bare - 1, 0, "/tmp/cc-test/1.2", 0);
	CHECK(fake_root_asks == 0, "MkFileRoot asked %ld times without IPC", fake_root_asks);
	CHECK(!__nonos_start_cwd[0], "starts in \"%s\" without IPC", __nonos_start_cwd);
	return 0;
}

/* Unrooted (0), refused (EPERM, ESRCH), too long (ERANGE), an answer past
 * the buffer, and a root that is not absolute: each starts as before. */
int c9_root_failure(void)
{
	static const struct { const char *root; long answer; } cases[] = {
		{ 0, 0 }, { "/tmp/x", -EPERM }, { "/tmp/x", -ESRCH }, { "/tmp/x", 4096 }, { "tmp/x", 0 },
	};
	static char long_root[300];
	memset(long_root, 'a', sizeof long_root - 1);
	long_root[0] = '/';
	for (size_t i = 0; i < sizeof cases / sizeof cases[0]; i++) {
		start(bare, sizeof bare - 1, 1, cases[i].root, cases[i].answer);
		CHECK(fake_root_asks == 1 && !__nonos_start_cwd[0], "case %zu: starts in \"%s\"", i, __nonos_start_cwd);
	}
	start(bare, sizeof bare - 1, 1, long_root, 0);
	CHECK(!__nonos_start_cwd[0], "a %zu-byte root: starts in \"%.20s\"", strlen(long_root), __nonos_start_cwd);
	return 0;
}
