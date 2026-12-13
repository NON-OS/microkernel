/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Two rules of the call probe that follow the C library past its case
 * table, built only with PROBE_LIBRARY (probe.sh does that when
 * NONOS_PROBE_LIBRARY=1), so the predictions recorded without them keep
 * their meaning until each is run again. probe.sh stops when a line they
 * copy is gone.
 *   clone: the stock musl of the probed program starts a thread with the
 *     call; the C library starts it in __clone over MkThreadSpawn and never
 *     makes it (overlay/src/thread/clone.c). A clone with CLONE_VM and
 *     without CLONE_VFORK goes through; any other is ENOSYS, as there.
 *   mprotect: __nonos_mprotect (overlay/src/nonos/map.c) changes only a
 *     range it mapped itself, of one protection, which is PROT_NONE or the
 *     one asked; any other range, the program image among them, is ENOSYS.
 *     A range it mapped is read here as anonymous private memory with no
 *     name in /proc/PID/maps; that the range came from one MkMmap is not
 *     seen.
 */
#include <sched.h>
#include <stdio.h>
#include <sys/types.h>

/* Whether [lo, hi) is anonymous private memory of pid end to end, with
 * the one protection it has in *prot. */
static int kept_as(pid_t pid, unsigned long lo, unsigned long hi, int *prot)
{
	char path[64], line[512];
	snprintf(path, sizeof path, "/proc/%d/maps", (int)pid);
	FILE *f = fopen(path, "r");
	if (!f) return 0;
	unsigned long at = lo;
	*prot = -1;
	while (at < hi && fgets(line, sizeof line, f)) {
		unsigned long s, e, off, inode;
		char perms[5];
		int end = 0;
		if (sscanf(line, "%lx-%lx %4s %lx %*s %lu %n", &s, &e, perms, &off, &inode, &end) < 5 || !end) break;
		if (e <= at) continue;
		if (s > at || inode || line[end] || perms[3] != 'p') break;
		int p = (perms[0] == 'r' ? PROT_READ : 0) | (perms[1] == 'w' ? PROT_WRITE : 0)
			| (perms[2] == 'x' ? PROT_EXEC : 0);
		if (*prot >= 0 && p != *prot) break;
		*prot = p;
		at = e;
	}
	fclose(f);
	return at >= hi;
}

/* -1 when these rules say nothing of the call, else what verdict answers. */
static int library_verdict(pid_t pid, long n, const __u64 *args, const char **name)
{
	if (n == SYS_clone) {
		if ((args[0] & CLONE_VM) && !(args[0] & CLONE_VFORK)) return 0;
		*name = "ENOSYS";
		return ENOSYS;
	}
	if (n != SYS_mprotect) return -1;
	unsigned long lo = args[0], hi = lo + ((args[1] + 4095) & ~4095UL);
	int prot = (int)args[2], kept;
	/* A start off a page is EINVAL on both, so it goes through. */
	if (lo & 4095) return 0;
	/* map.c refuses any bit past read, write and execute with EINVAL, where
	 * Linux takes PROT_SEM, and PROT_GROWSDOWN or PROT_GROWSUP on a mapping
	 * that grows that way: such a call is counted refused, also where Linux
	 * refuses it as well. */
	if (args[2] & ~7UL) {
		*name = "EINVAL";
		return EINVAL;
	}
	if (hi <= lo) return 0;   /* a length of 0 is 0 on both */
	if (kept_as(pid, lo, hi, &kept) && (kept == prot || kept == PROT_NONE)) return 0;
	*name = "ENOSYS";
	return ENOSYS;
}
