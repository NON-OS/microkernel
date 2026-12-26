/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * How late past its deadline a timed wait of nonos/user_timeouts may end.
 * On hardware it is LATE_MS: the tick that wakes the waiter and the turn it
 * waits for on a busy machine. A machine whose timer an emulator serves
 * can wake later than that through no fault of the kernel, so a row on one
 * names the bound it measured in USER_TIMEOUTS_LATE_MS, with why in its
 * steps file; a value that is not a whole number of 1 to 1000 ms is not
 * taken, and the bound stays LATE_MS.
 */
#ifndef NONOS_LATE_BOUND_H
#define NONOS_LATE_BOUND_H

#include <stdlib.h>

#define LATE_MS 20
#define LATE_MS_MOST 1000
#define LATE_ENV "USER_TIMEOUTS_LATE_MS"

static long late_bound_ms(void)
{
	const char *s = getenv(LATE_ENV);
	char *end = 0;
	if (!s || !*s) return LATE_MS;
	long ms = strtol(s, &end, 10);
	if (*end || ms < 1 || ms > LATE_MS_MOST) return LATE_MS;
	return ms;
}

#endif
