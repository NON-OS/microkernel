/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One perl a case, made and freed as perlmain.c of Perl makes and frees
 * the one of `perl`: END blocks at the destruction, the signal handlers of
 * Perl taken back before it. The destruction level is 1, so each
 * interpreter frees all it made and the next one starts from the state
 * perl_construct gives (perlembed, "Maintaining multiple interpreter
 * instances"). xs_init, which boots the static extensions, is the one
 * ExtUtils::Embed writes for the build (perl-test.mk). Built as perlmain.c
 * is, with the flags of the core.
 */
#include "EXTERN.h"
#include "perl.h"

#include "interp.h"

EXTERN_C void xs_init(pTHX);

static PerlInterpreter *my_perl;

void perl_test_init(int *argc, char ***argv, char ***env)
{
	PERL_SYS_INIT3(argc, argv, env);
	PERL_SYS_FPU_INIT;
}

int perl_test_file(const char *file)
{
	char perl[] = "perl", inc[] = "-I../lib";
	char *args[] = { perl, inc, (char *)file, NULL };
	int status, i;
	PL_perl_destruct_level = 1;
	my_perl = perl_alloc();
	if (!my_perl) return -1;
	perl_construct(my_perl);
	PL_perl_destruct_level = 1;
	PL_exit_flags |= PERL_EXIT_DESTRUCT_END;
	if (!perl_parse(my_perl, xs_init, 3, args, NULL)) perl_run(my_perl);
	for (i = 1; PL_sig_name[i]; i++)
		if (rsignal_state(PL_sig_num[i]) == (Sighandler_t)PL_csighandlerp)
			rsignal(PL_sig_num[i], (Sighandler_t)SIG_DFL);
	status = perl_destruct(my_perl);
	perl_free(my_perl);
	my_perl = NULL;
	return status;
}
