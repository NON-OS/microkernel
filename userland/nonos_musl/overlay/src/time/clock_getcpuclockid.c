/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The CPU clock of a process. NONOS reads the CPU time of the caller alone
 * (nonos/cputime.c), so any pid but its own, or 0, is ESRCH, what Linux
 * answers for a pid that does not exist. The refusal comes before the id is
 * made: the id keeps 29 bits of a pid, and a pid that differs from the
 * caller only above them would name the caller.
 */
#include <errno.h>
#include <time.h>
#include "../nonos/nonos.h"

int clock_getcpuclockid(pid_t pid, clockid_t *clk)
{
	if (pid && (unsigned long)pid != __nonos_pid) return ESRCH;
	*clk = (-pid - 1) * 8U + 2;
	return 0;
}
