/*
 * sysinfo from what the kernel reports to every process (MkProcStat,
 * src/syscall/microkernel/procstat_header.rs): the time since boot, the
 * three load averages, the memory the machine has and the part of it free,
 * and the number of processes. Load comes with 11 fractional bits and
 * sysinfo carries 16, so it is shifted up, never estimated. NONOS keeps no
 * swap, no shared or buffer memory count and no high memory, so those are
 * 0, which is what they are. Sizes are in bytes, mem_unit 1.
 */
#include <errno.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <sys/sysinfo.h>
#include "nonos.h"
#include "fd.h"

/* Words of the MkProcStat header (version 4 and later). */
enum { H_VERSION = 1, H_MEM_TOTAL_KB = 2, H_LOAD = 3, H_MEM_FREE_KB = 7, H_UPTIME_MS = 10 };
#define LOAD_TO_SI (16 - 11)
/* What the Linux kernel writes: its struct sysinfo, which ends at mem_unit
 * and the padding to a long. That of musl carries 256 bytes more for later
 * use, which a caller passing the kernel layout, as Zig does, has no room
 * for. */
#define KERNEL_SYSINFO_SIZE \
	((offsetof(struct sysinfo, mem_unit) + sizeof(unsigned) + sizeof(long) - 1) / sizeof(long) * sizeof(long))

hidden long __nonos_sysinfo(struct sysinfo *si)
{
	if (!si) return -EFAULT;
	uint64_t h[128];
	long got = __nonos_trap(MK_PROC_STAT, (long)h, 1, 0, 0, 0, 0);
	long procs = __nonos_trap(MK_PROC_STAT, 0, 0, 0, 0, 0, 0);
	memset(si, 0, KERNEL_SYSINFO_SIZE);
	si->mem_unit = 1;
	if (got >= 0 && (h[H_VERSION] >> 32) >= 4) {
		si->uptime = h[H_UPTIME_MS] / 1000;
		for (int i = 0; i < 3; i++) si->loads[i] = h[H_LOAD + i] << LOAD_TO_SI;
		si->totalram = h[H_MEM_TOTAL_KB] * 1024;
		si->freeram = h[H_MEM_FREE_KB] * 1024;
	} else {
		si->uptime = __nonos_now_mono_ms() / 1000;
	}
	if (procs > 0) si->procs = procs > 0xffff ? 0xffff : procs;
	return 0;
}
