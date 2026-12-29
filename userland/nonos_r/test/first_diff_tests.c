/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * suite/first_diff.h on this host: each kind of first difference between a
 * .Rout and its .Rout.save is named with its line, the banner before the
 * first command echo is never compared, and the lines are shown with any
 * byte that is not printable ASCII escaped.
 *   bash userland/nonos_r/test/first_diff_check.sh [CC]
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../suite/first_diff.h"

static int fails;

static void error_is(const char *name, const char *got, int found, const char *says)
{
	char why[240];
	int f = r_test_error_of(got, strlen(got), why, sizeof why);
	if (f != found || strcmp(why, says)) {
		printf("FAIL %s: %d '%s', not %d with '%s'\n", name, f, why, found, says);
		fails++;
	}
}

static void want(const char *name, const char *got, const char *saved, int differs, const char *says)
{
	char first[160];
	int d = r_test_first_diff_of(got, strlen(got), saved, strlen(saved), first, sizeof first);
	if (d != differs || !strstr(first, says)) {
		printf("FAIL %s: %d '%s', not %d with '%s'\n", name, d, first, differs, says);
		fails++;
	}
}

#define HEAD "R version 4.4.1\nbanner\n\n> x <- 1\n"

int main(void)
{
	want("same", HEAD "> x\n[1] 1\n", HEAD "> x\n[1] 1\n", 0, "no difference past the banner");
	want("banner", "R version 9\nother\n> x\n[1] 1\n", HEAD "> x\n[1] 1\n", 1, "text at line 1");
	want("banner only", "R version 9\n> x <- 1\n> x\n", HEAD "> x\n", 0, "no difference");
	want("line end", HEAD "> x\r\n[1] 1\n", HEAD "> x\n[1] 1\n", 1, "line end at line 2: saved '> x', got '> x\\x0d'");
	want("trailing space", HEAD "> x\n[1] 1  \n", HEAD "> x\n[1] 1\n", 1, "trailing space at line 3");
	want("trailing tab", HEAD "[1] 1\t\n", HEAD "[1] 1\n", 1, "trailing space at line 2");
	want("encoding latin1", HEAD "caf\xe9\n", HEAD "caf\xc3\xa9\n", 1,
	     "encoding at line 2: saved 'caf\\xc3\\xa9', got 'caf\\xe9'");
	want("encoding utf8 both", HEAD "\xc3\xa9t\xc3\xa9\n", HEAD "\xc3\xa8t\xc3\xa9\n", 1, "encoding at line 2");
	want("encoding cut", HEAD "ab\xc3\n", HEAD "abc\n", 1, "encoding at line 2");
	want("got shorter", HEAD "> x\n", HEAD "> x\n[1] 1\n", 1, "length: past line 2 the .Rout.save goes on: [1] 1");
	want("got longer", HEAD "> x\n[1] 1\nmore\n", HEAD "> x\n[1] 1\n", 1, "length: past line 3 the .Rout goes on: more");
	want("text", HEAD "> x\n[1] 2\n", HEAD "> x\n[1] 1\n", 1, "text at line 3: saved '[1] 1', got '[1] 2'");
	want("no echo", "nothing\n", "else\n", 0, "no difference");
	want("control shown", HEAD "a\x01" "b\n", HEAD "ab\n", 1, "got 'a\\x01b'");
	char first[160], longer[400];
	memset(longer, 'y', sizeof longer - 1);
	longer[sizeof longer - 1] = 0;
	char big[600];
	snprintf(big, sizeof big, HEAD "%s\n", longer);
	if (r_test_first_diff_of(big, strlen(big), HEAD "z\n", strlen(HEAD "z\n"), first, sizeof first) != 1
	    || strlen(first) >= sizeof first) {
		printf("FAIL long line: '%s'\n", first);
		fails++;
	}
	if (r_test_first_diff("/nonexistent/a.Rout", "/nonexistent/a.Rout.save", first, sizeof first) != -1
	    || !strstr(first, "not read")) {
		printf("FAIL unread: '%s'\n", first);
		fails++;
	}
	error_is("error in", HEAD "> f()\nError in f() : boom\nExecution halted\n", 1, "Error in f() : boom");
	error_is("error split", HEAD "> stopifnot(x)\nError in g(1) :\n  x is not TRUE\nExecution halted\n", 1,
	         "Error in g(1) : x is not TRUE");
	error_is("error bare", HEAD "Error: object 'y' not found\n", 1, "Error: object 'y' not found");
	error_is("first error", HEAD "Error: one\nError: other\n", 1, "Error: one");
	error_is("errors word", HEAD "> Errors <- 1\nErrorless\n", 1, "Errorless");
	error_is("none", HEAD "> q(status = 2)\n", 0, "no line of its .Rout starts with Error");
	error_is("split at the end", HEAD "Error in h() :", 1, "Error in h() :");
	char why[240];
	r_test_error("/nonexistent/a.Rout", why, sizeof why);
	if (strcmp(why, ".Rout not read")) {
		printf("FAIL unread error: '%s'\n", why);
		fails++;
	}
	printf("first_diff: %s\n", fails ? "failed" : "every kind named");
	return fails != 0;
}
