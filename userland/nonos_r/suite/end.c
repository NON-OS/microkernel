/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The end of a case. R calls ptr_R_CleanUp of Rinterface.h at the end of
 * its input, at q() or quit() anywhere in the file and after an error at
 * top level (status 1). The hook set here hands the status to the runner,
 * once, which writes the end record and the place, then calls the cleanup
 * R set, which ends the process with that status, as R does.
 */
#define R_INTERFACE_PTRS 1
#include <Rinterface.h>

static void (*r_cleanup)(SA_TYPE, int, int);
static void (*on_end)(int status);

static void cleanup(SA_TYPE save, int status, int run_last)
{
	void (*fn)(int) = on_end;
	on_end = 0;
	if (fn) fn(status);
	r_cleanup(save, status, run_last);
}

void r_test_on_end(void (*fn)(int status))
{
	on_end = fn;
}

/* Called by embed.c after Rf_initialize_R set the cleanup of R. */
void r_test_hook_cleanup(void)
{
	r_cleanup = ptr_R_CleanUp;
	ptr_R_CleanUp = cleanup;
}
