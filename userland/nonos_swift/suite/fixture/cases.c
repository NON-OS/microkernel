/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The fixture of check.sh: cases in the shape gen.py writes, each a C main
 * whose output and code exercise one rule of case.h and check.h, and a
 * case that ends the process, which a resume records as a CRASH.
 */
#include <stdio.h>
#include <unistd.h>

#include "cases.h"

static int both(int c, char **v) { (void)c; (void)v; printf("a\nb  c\n"); return 0; }
static int code(int c, char **v) { (void)c; (void)v; printf("a\n"); return 3; }
static int missing(int c, char **v) { (void)c; (void)v; printf("x\n"); return 0; }
static int not_seen(int c, char **v) { (void)c; (void)v; printf("a\nbad\nc\n"); return 0; }
static int ends(int c, char **v) { (void)c; (void)v; fflush(stdout); _exit(9); }
static int same(int c, char **v) { (void)c; (void)v; printf("a\tb\n\nc\n"); return 0; }
static int next(int c, char **v) { (void)c; (void)v; printf("a\n\nb\n"); return 0; }
static int empty(int c, char **v) { (void)c; (void)v; printf("a\nx\nc\n"); return 0; }
static int on_line(int c, char **v) { (void)c; (void)v; printf("a\nb\n"); return 0; }
static int not_after(int c, char **v) { (void)c; (void)v; printf("a\nb\nbad\n"); return 0; }

const struct swift_case swift_cases[] = {
	{ "both.swift", both, "C a\nN b c\n" },
	{ "code.swift", code, "C a\n" },
	{ "missing.swift", missing, "C y\n" },
	{ "not_seen.swift", not_seen, "C a\nX bad\nC c\n" },
	{ "ends.swift", ends, "C a\n" },
	{ "same.swift", same, "C a\nS b\nE\nN c\n" },
	{ "next.swift", next, "C a\nN b\n" },
	{ "empty.swift", empty, "C a\nE\nC c\n" },
	{ "on_line.swift", on_line, "C a\nS b\n" },
	{ "not_after.swift", not_after, "C b\nX bad\n" },
};
const int swift_n_cases = 10;
const struct swift_skip swift_skips[] = {
	{ "left.swift", "it requires OS=macosx, which the build does not meet" },
	{ 0, 0 },
};
const int swift_n_skips = 1;
