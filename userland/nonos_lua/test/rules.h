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
 *   do_clock_gettime: EINVAL for any clock but the wall, the monotonic
 *     and the two CPU-time ones (__nonos_cpu_clock in cputime.c); this
 *     probe also refuses the clock of the own pid or tid, which cputime.c
 *     answers;
 *   __nonos_mmap_file: ENODEV for a file mapping shared or executable.
 * Every other argument of a call with a case goes through to Linux, but
 * for the two rules of rules_library.h when the probe is built with them.
 */
#include <sys/mman.h>
#include <time.h>
#ifdef PROBE_LIBRARY
#include "rules_library.h"
#endif

static int listed(const long *list, unsigned count, long n)
{
	for (unsigned i = 0; i < count; i++)
		if (list[i] == n) return 1;
	return 0;
}

/* 0 for a call that goes through. Otherwise the errno the program gets in
 * place of the call, with `name` the name of that errno for a refusal of
 * the C library and 0 for a call it has no case for. */
static int verdict(pid_t pid, long n, const __u64 *args, const char **name)
{
#ifdef PROBE_LIBRARY
	int by_library = library_verdict(pid, n, args, name);
	if (by_library >= 0) return by_library;
#else
	(void)pid;
#endif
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
		case CLOCK_PROCESS_CPUTIME_ID:
		case CLOCK_THREAD_CPUTIME_ID:
			return 0;
		default:
			*name = "EINVAL";
			return EINVAL;
		}
	}
	if (n == SYS_mmap && !(args[3] & MAP_ANONYMOUS) &&
	    ((args[3] & MAP_TYPE) != MAP_PRIVATE || (args[2] & PROT_EXEC))) {
		*name = "ENODEV";
		return ENODEV;
	}
	return 0;
}
