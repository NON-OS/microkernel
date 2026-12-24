/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The steps of cc-test, run in the work directory runner.c unpacked: hello
 * world and the SQLite amalgamation compiled and linked by the carried
 * clang and ld.lld, each program checked as the loader takes it, then run;
 * then testfixture of SQLite built from the drive and its suite run in it
 * (sqlite.c); last, the links of run.links (links.c).
 * NONOS takes `--target=x86_64-nonos-user` (the driver config beside the
 * carried clang); the Linux reference (CC_TEST_HOST set, test/host.sh)
 * the host target, a static PIE of glibc and its libm.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "cc.h"

/* steps_run.c: run a program built here as run step k, in <run>/child/<k>
 * with the files of in, its output against a file. */
int cc_test_run(int k, const char *const *in, const char *const *argv, const char *again, const char *expected,
                char *why, size_t len);

#define SQLITE_DEFS "-DSQLITE_OMIT_LOAD_EXTENSION", "-DSQLITE_THREADSAFE=1", "-Iwork"
#define END ((const char *)0)

struct step {
	const char *name;
	char kind;                 /* c compile or link, e check, r run, l links */
	const char *words[12];
};

static const struct step steps[] = {
	{ "hello.compile", 'c', { "-O2", "-c", "work/hello.c", "-o", "out/hello.o", END } },
	{ "hello.link", 'c', { "out/hello.o", "-o", "out/hello", END } },
	{ "hello.elf", 'e', { "out/hello", END } },
	{ "sqlite3.compile", 'c', { "-O1", SQLITE_DEFS, "-c", "work/sqlite3.c", "-o", "out/sqlite3.o", END } },
	{ "shell.compile", 'c', { "-O1", SQLITE_DEFS, "-c", "work/shell.c", "-o", "out/shell.o", END } },
	{ "sqlite3.link", 'c', { "out/shell.o", "out/sqlite3.o", "-o", "out/sqlite3", END } },
	{ "sqlite3.elf", 'e', { "out/sqlite3", END } },
	{ "hello.run", 'r', { "work/hello.expected", "out/hello", END } },
	{ "sqlite3.memory", 'r', { "work/memory.expected", "out/sqlite3", ":memory:", ".read work/test.sql", END } },
	{ "sqlite3.file", 'r', { "work/file.expected", "out/sqlite3", "out/test.db", ".read work/test.sql", END } },
	{ "testfixture.build", 'x', { END } },
	{ "testfixture.elf", 'e', { "out/tf/testfixture", END } },
	{ "sqlite.veryquick", 't', { END } },
	{ "run.links", 'l', { END } },
};

const int cc_test_steps = sizeof steps / sizeof steps[0];

const char *cc_test_step_name(int i)
{
	return steps[i].name;
}

/* The carried clang, under the working directory; 0, or 1 with why. */
static int clang_path(char *clang, size_t cap, char *why, size_t len)
{
	if (!getcwd(clang, cap - 16)) return snprintf(why, len, "no working directory"), CC_FAIL;
	strcat(clang, "/llvm/bin/clang");
	return CC_PASS;
}

static int compile(const struct step *s, int host, char *why, size_t len)
{
	const char *args[24];
	char clang[4096];
	int n = 0, link = strstr(s->name, ".link") != 0;
	if (clang_path(clang, sizeof clang, why, len)) return CC_FAIL;
	args[n++] = host ? "-fPIE" : "--target=x86_64-nonos-user";
	for (int k = 0; s->words[k]; k++) args[n++] = s->words[k];
	if (host && link) { args[n++] = "-static-pie"; args[n++] = "-lm"; }
	return cc_test_drive(clang, n, args, why, len);
}

int cc_test_step(int i, char *why, size_t len)
{
	const struct step *s = &steps[i];
	int host = getenv("CC_TEST_HOST") != 0;
	long relocs = 0;
	char clang[4096];
	switch (s->kind) {
	case 'c':
		return compile(s, host, why, len);
	case 'x':
		return clang_path(clang, sizeof clang, why, len) ? CC_FAIL : cc_test_sqlite_build(clang, host, why, len);
	case 'l':
		return clang_path(clang, sizeof clang, why, len) ? CC_FAIL : cc_test_links(clang, i, host, why, len);
	case 't':
		return cc_test_sqlite_tests(i, why, len);
	case 'e':
		if (cc_test_elf(s->words[0], host, &relocs, why, len)) return CC_FAIL;
		snprintf(why, len, host ? "static PIE, %ld relocations, relative or IRELATIVE"
		                        : "static PIE, %ld relative relocations and no other", relocs);
		return CC_PASS;
	default: {
		/* The files a step names, each `.read FILE`, are copied into the
		 * child made for it. A database file starts empty there, and is
		 * opened again after the script to read what it left. */
		const char *in[12] = { 0 };
		for (int k = 2, n = 0; s->words[k]; k++)
			if (!strncmp(s->words[k], ".read ", 6)) in[n++] = s->words[k] + 6;
		const char *db = s->words[2] && !strncmp(s->words[2], "out/", 4) ? s->words[2] : 0;
		return cc_test_run(i, in, s->words + 1, db ? "SELECT count(*), max(name) FROM t;" : 0, s->words[0], why, len);
	}
	}
}
