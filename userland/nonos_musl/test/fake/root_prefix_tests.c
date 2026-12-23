/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The root realpath asks and the prefixes it asks no readlink of
 * (overlay/src/nonos/root_prefix.c), for crt_tests, whose MkFileRoot is
 * fake_root.c: the root is asked as the crt asks it, only with IPC, and
 * any failure, "/" or a root that does not fit reads as none; a prefix is
 * held when it is the root or a folder above it, by whole names.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "fake_root.h"

size_t __nonos_file_root(char *root, size_t cap);
int __nonos_root_holds(const char *p, size_t q, const char *root, size_t rl);

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define ROOT "/tmp/rustc/33a93dd8b18fa628.0"

static size_t ask(int ipc, const char *path, long answer, char *buf, size_t cap)
{
	fake_ipc = ipc;
	fake_root_path = path;
	fake_root_answer = answer;
	fake_root_asks = 0;
	memset(buf, 0, cap);
	return __nonos_file_root(buf, cap);
}

int r1_file_root(void)
{
	char buf[256];
	size_t n = ask(1, ROOT, 0, buf, sizeof buf);
	CHECK(n == strlen(ROOT) && !strcmp(buf, ROOT) && fake_root_asks == 1, "rooted: %zu \"%s\"", n, buf);
	CHECK(!ask(0, ROOT, 0, buf, sizeof buf) && !fake_root_asks, "without IPC: asked %ld times", fake_root_asks);
	static const struct { const char *root; long answer; } none[] = {
		{ 0, 0 }, { "/", 0 }, { ROOT, -EPERM }, { ROOT, -ERANGE }, { ROOT, 4096 }, { "tmp/x", 0 },
	};
	for (size_t i = 0; i < sizeof none / sizeof none[0]; i++)
		CHECK(!ask(1, none[i].root, none[i].answer, buf, sizeof buf), "case %zu read as a root", i);
	CHECK(!ask(1, ROOT, 0, buf, 8), "a root past the buffer read as one");
	return 0;
}

int r2_root_holds(void)
{
	static const struct { const char *p; int held; } cases[] = {
		{ "/", 1 }, { "/tmp", 1 }, { "/tmp/", 1 }, { "/tmp/rustc", 1 }, { ROOT, 1 }, { ROOT "/", 1 },
		{ ROOT "/tool", 0 }, { "/tmp/rust", 0 }, { "/tmp/rustc/33a93dd8b18fa628", 0 }, { "/tm", 0 },
		{ "tmp", 0 }, { "/usr", 0 }, { ROOT "x", 0 },
	};
	size_t rl = strlen(ROOT);
	for (size_t i = 0; i < sizeof cases / sizeof cases[0]; i++) {
		int held = __nonos_root_holds(cases[i].p, strlen(cases[i].p), ROOT, rl);
		CHECK(held == cases[i].held, "%s: held %d", cases[i].p, held);
	}
	CHECK(!__nonos_root_holds("/tmp", 4, "", 0), "with no root, / and /tmp are held");
	return 0;
}
