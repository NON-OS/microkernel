/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The Haskell side of haskell-test: the runtime started once, with the
 * name of the program alone (no +RTS of the command line reaches it), and
 * the functions HaskellTest.hs exports to C: the count of the cases the
 * program holds, the run of case I, which returns its exit code (what the
 * case wrote through the stdio of C, putchar, flushed into its output),
 * and the settling after a case, with its output written to SINK: a major
 * collection and the finalizers it starts (a program ending runs none, so
 * their output is no part of the case, nor of the next one). Included by
 * runner.c.
 */
#include "HsFFI.h"

extern HsInt32 haskell_test_count(void);
extern HsInt32 haskell_test_run(HsInt32 i);
extern void haskell_test_settle(void);

static int haskell_start(char **argv)
{
	static char *only[2];
	only[0] = argv[0];
	int argc = 1;
	char **args = only;
	hs_init(&argc, &args);
	return haskell_test_count();
}

static int haskell_case(int i, const char *sink)
{
	HsInt32 code = haskell_test_run(i);
	fflush(stdout);
	fflush(stderr);
	int fd = open(sink, O_WRONLY | O_TRUNC | O_CLOEXEC);
	if (fd >= 0 && dup2(fd, 1) >= 0 && dup2(fd, 2) >= 0) haskell_test_settle();
	if (fd >= 0) close(fd);
	return code;
}
