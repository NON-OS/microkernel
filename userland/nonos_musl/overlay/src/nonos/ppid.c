/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * getppid from the row MkProcStat gives the caller of itself, which keeps
 * its parent whatever else the caller may not see
 * (src/syscall/microkernel/procstat_redact.rs). The kernel lists the pids
 * from the first and writes no more rows than asked
 * (src/syscall/microkernel/procstat.rs), so the rows are counted first and
 * asked for with room to spare; a full list may have left the caller out
 * for a process that started in between, so it is asked again. A parent
 * the kernel does not name is 0, as Linux answers a process whose parent
 * is outside its namespace. The buffer is mapped with MkMmap alone, not
 * through mmap and its lock, as getppid is safe in a signal handler.
 */
#include <stdint.h>
#include <string.h>
#include <sys/mman.h>
#include "nonos.h"

/* procstat_header.rs and procstat_entry.rs: fields are appended, never
 * inserted, so these offsets hold for any later version. */
enum { HEADER_LEN = 184, ROW_LEN = 136, ROW_PPID = 64, SPARE_ROWS = 8, TRIES = 4 };
/* Far past any count of processes, and low enough that the length of the
 * buffer cannot wrap. */
#define MAX_ROWS 65536L

static uint32_t word(const unsigned char *p)
{
	uint32_t v;
	memcpy(&v, p, sizeof v);
	return v;
}

/* The row of the caller among the first `got`, or 0; none if `got` is an
 * error. */
static const unsigned char *own_row(const unsigned char *buf, long got)
{
	for (long i = 0; i < got; i++) {
		const unsigned char *row = buf + HEADER_LEN + (size_t)i * ROW_LEN;
		if (word(row) == __nonos_pid) return row;
	}
	return 0;
}

hidden long __nonos_getppid(void)
{
	for (int t = 0; t < TRIES; t++) {
		long shown = __nonos_trap(MK_PROC_STAT, 0, 0, 0, 0, 0, 0);
		if (shown <= 0 || shown > MAX_ROWS) return 0;
		long rows = shown + SPARE_ROWS;
		size_t len = (HEADER_LEN + (size_t)rows * ROW_LEN + 4095) & ~(size_t)4095;
		long buf = __nonos_trap(MK_MMAP, 0, (long)len, PROT_READ | PROT_WRITE,
		                        MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
		if (buf < 0 && buf > -4096) return 0;
		long got = __nonos_trap(MK_PROC_STAT, buf, rows, 0, 0, 0, 0);
		const unsigned char *row = own_row((const unsigned char *)buf, got);
		uint32_t ppid = row ? word(row + ROW_PPID) : 0;
		__nonos_trap(MK_MUNMAP, buf, (long)len, 0, 0, 0, 0);
		if (row || got < rows) return ppid;
	}
	return 0;
}
