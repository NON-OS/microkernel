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
 *   mprotect: __nonos_mprotect (overlay/src/nonos/protect.c) asks
 *     MkMprotect, which refuses write with execute EINVAL, and execute
 *     gained by a page that is not executable, or write asked of one that
 *     is, EACCES, before any page changes; execute asked of a range the
 *     library mapped PROT_NONE is served by a fresh mapping. A page is read
 *     here from /proc/PID/maps, a range the library mapped as anonymous
 *     private memory with no name; the RELRO span, the clock page, device
 *     windows and surfaces, refused EACCES as well, are not seen.
 */
#include <sched.h>
#include <stdio.h>
#include <sys/types.h>

/* What MkMprotect answers for prot over [lo, hi) of pid, from the
 * mappings in /proc/PID/maps: 0, or EACCES at the first page it refuses.
 * A range all anonymous, private and PROT_NONE takes execute, as the
 * library maps it afresh. */
static int protect_answer(pid_t pid, unsigned long lo, unsigned long hi, int prot)
{
	char path[64], line[512];
	snprintf(path, sizeof path, "/proc/%d/maps", (int)pid);
	FILE *f = fopen(path, "r");
	if (!f) return 0;
	unsigned long at = lo;
	int refused = 0, all_none = 1;
	while (at < hi && fgets(line, sizeof line, f)) {
		unsigned long s, e, off, inode;
		char perms[5];
		int end = 0;
		if (sscanf(line, "%lx-%lx %4s %lx %*s %lu %n", &s, &e, perms, &off, &inode, &end) < 5 || !end) break;
		if (e <= at) continue;
		if (s > at) break;   /* a hole: ENOMEM on both */
		int x = perms[2] == 'x';
		if (inode || line[end] || perms[3] != 'p' || perms[0] != '-' || perms[1] != '-' || x) all_none = 0;
		if (((prot & PROT_EXEC) && !x) || ((prot & PROT_WRITE) && x)) refused = 1;
		at = e;
	}
	fclose(f);
	return refused && !((prot & PROT_EXEC) && all_none && at >= hi) ? EACCES : 0;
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
	int prot = (int)args[2];
	/* A start off a page is EINVAL on both, so it goes through. */
	if (lo & 4095) return 0;
	/* protect.c refuses any bit past read, write, execute and PROT_SEM with
	 * EINVAL, where Linux takes PROT_GROWSDOWN or PROT_GROWSUP on a mapping
	 * that grows that way: such a call is counted refused, also where Linux
	 * refuses it as well. PROT_SEM is taken and dropped, as Linux ignores it. */
	if (args[2] & ~0xFUL) {
		*name = "EINVAL";
		return EINVAL;
	}
	if (hi <= lo) return 0;   /* a length of 0 is 0 on both */
	if ((prot & PROT_WRITE) && (prot & PROT_EXEC)) {
		*name = "EINVAL";
		return EINVAL;
	}
	if (!protect_answer(pid, lo, hi, prot)) return 0;
	*name = "EACCES";
	return EACCES;
}
