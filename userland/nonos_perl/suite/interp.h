/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The perl of perl-test (interp.c), kept apart from the runner so the
 * runner sees none of the headers of Perl.
 */
#ifndef NONOS_PERL_TEST_INTERP_H
#define NONOS_PERL_TEST_INTERP_H

/* Once, first thing in main, as perlmain.c of Perl does. */
void perl_test_init(int *argc, char ***argv, char ***env);

/* One file of t/, run from the current directory as `perl -I../lib FILE`
 * runs it, in an interpreter of its own made and freed here. The exit
 * status of that perl, or -1 where no interpreter could be made. */
int perl_test_file(const char *file);

#endif
