/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What the NONOS C library answers a Linux call, as far as the call probe
 * (probe.c) holds a program to it. probe.sh writes answered.h from the
 * cases of userland/nonos_musl/overlay/src/nonos: `answered`, the calls
 * with a case that does some work, and `refused`, the calls whose whole
 * case is `return -ENOSYS`. Two refusals by argument are copied here from
 * sys.c and map.c, and probe.sh stops when the lines they copy are not there:
 *   do_clock_gettime: EINVAL for any clock but the wall and the monotonic
 *     ones (no processor time is kept);
 *   __nonos_mmap: ENODEV for a mapping that is not anonymous (no file maps).
 * Every other argument of a call with a case goes through to Linux.
 */
#include <sys/mman.h>
#include <time.h>

static int listed(const long *list, unsigned count, long n)
{
	for (unsigned i = 0; i < count; i++)
		if (list[i] == n) return 1;
	return 0;
}

/* 0 for a call that goes through. Otherwise the errno the program gets in
 * place of the call, with `name` the name of that errno for a refusal of
 * the C library and 0 for a call it has no case for. */
static int verdict(long n, const __u64 *args, const char **name)
{
	if (listed(refused, sizeof refused / sizeof *refused, n)) {
		*name = "ENOSYS";
		return ENOSYS;
	}
	if (!listed(answered, sizeof answered / sizeof *answered, n)) {
		*name = 0;
		return ENOSYS;
	}
	if (n == SYS_clock_gettime) {
		switch ((long)args[0]) {
		case CLOCK_REALTIME:
		case CLOCK_REALTIME_COARSE:
		case CLOCK_MONOTONIC:
		case CLOCK_MONOTONIC_COARSE:
		case CLOCK_MONOTONIC_RAW:
		case CLOCK_BOOTTIME:
			return 0;
		default:
			*name = "EINVAL";
			return EINVAL;
		}
	}
	if (n == SYS_mmap && !(args[3] & MAP_ANONYMOUS)) {
		*name = "ENODEV";
		return ENODEV;
	}
	return 0;
}
