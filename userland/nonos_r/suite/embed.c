/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * R inside r-test, one R a process, started as `R --vanilla < FILE` starts
 * under make check: what Rf_initEmbeddedR of Rembedded.h does, with
 * R_Interactive left false (Rf_initEmbeddedR sets it true, and an error
 * at top level would then not end R with status 1), the cleanup hook of
 * end.c set before the main loop. tools::Rdiff gives the verdict of the
 * case before, with useDiff = FALSE: R code alone, no diff program.
 */
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include <Rembedded.h>
#include <Rinterface.h>
#include <Rinternals.h>
#include <R_ext/Parse.h>

void r_test_hook_cleanup(void);

int r_test_start_r(void)
{
	static char name[] = "R", vanilla[] = "--vanilla";
	char *args[] = { name, vanilla, NULL };
	if (Rf_initialize_R(2, args)) return -1;
	R_Interactive = FALSE;
	r_test_hook_cleanup();
	setup_Rmainloop();
	return 0;
}

void r_test_run(void)
{
	run_Rmainloop();
}

/* Standard output and error to /dev/null while R gives a verdict, so the
 * transcript of the case to come holds only its own output; restored
 * after. The descriptors kept are returned in saved. */
static int quiet(int on, int saved[2])
{
	fflush(stdout);
	fflush(stderr);
	if (!on) {
		int bad = dup2(saved[0], STDOUT_FILENO) < 0 || dup2(saved[1], STDERR_FILENO) < 0;
		close(saved[0]);
		close(saved[1]);
		return bad ? -1 : 0;
	}
	int null = open("/dev/null", O_WRONLY | O_CLOEXEC);
	saved[0] = fcntl(STDOUT_FILENO, F_DUPFD_CLOEXEC, 3);
	saved[1] = fcntl(STDERR_FILENO, F_DUPFD_CLOEXEC, 3);
	int bad = null < 0 || saved[0] < 0 || saved[1] < 0 || dup2(null, STDOUT_FILENO) < 0
		|| dup2(null, STDERR_FILENO) < 0;
	if (null >= 0) close(null);
	return bad ? -1 : 0;
}

/* 0 when out is the same as save under tools::Rdiff, 1 when it differs
 * (first then holds the first lines Rdiff printed), -1 when R gave no
 * answer. */
int r_test_rdiff(const char *out, const char *save, char *first, size_t size)
{
	char expr[640];
	int saved[2], err = 1, r = -1;
	ParseStatus st;
	first[0] = 0;
	if (strpbrk(out, "\"\\") || strpbrk(save, "\"\\")) return -1;
	snprintf(expr, sizeof expr, "local({ z <- textConnection(\"o\", \"w\", local = TRUE); sink(z); "
		"r <- tryCatch(suppressWarnings(tools::Rdiff(\"%s\", \"%s\", useDiff = FALSE)), "
		"finally = { sink(); close(z) }); c(as.character(r), o) })", out, save);
	if (quiet(1, saved)) return -1;
	SEXP text = PROTECT(mkString(expr));
	SEXP ex = PROTECT(R_ParseVector(text, -1, &st, R_NilValue));
	SEXP v = st == PARSE_OK && LENGTH(ex) == 1 ? R_tryEval(VECTOR_ELT(ex, 0), R_GlobalEnv, &err) : R_NilValue;
	if (!err && TYPEOF(v) == STRSXP && LENGTH(v) >= 1) {
		r = strcmp(CHAR(STRING_ELT(v, 0)), "0") != 0;
		for (int i = 1; i < LENGTH(v) && i < 4; i++) {
			size_t at = strlen(first);
			snprintf(first + at, size - at, "%s%s", i > 1 ? " | " : "", CHAR(STRING_ELT(v, i)));
		}
	}
	UNPROTECT(2);
	return quiet(0, saved) ? -1 : r;
}
