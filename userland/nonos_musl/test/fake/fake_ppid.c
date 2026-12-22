/*
 * MkProcStat as ppid.c reads it, when fake_procstat_on is 2: fake_rows
 * rows of procstat_entry.rs, pids 1000 up but for the caller, whose row is
 * the last and names fake_parent. The count after the first one grows by
 * fake_grow, as when a process starts between the count and the list.
 * fake_lists counts the lists asked for; one whose buffer is not mapped,
 * or that would not fit any buffer, is EFAULT.
 */
#include <errno.h>
#include <stdint.h>
#include <string.h>
#include "fake.h"

enum { HEADER_LEN = 184, ROW_LEN = 136, ROW_PPID = 64 };

long fake_rows, fake_grow, fake_lists;
uint32_t fake_parent;

long fake_procstat_rows(uint64_t *h, long max)
{
	if (!h || !max) {
		long n = fake_rows;
		fake_rows += fake_grow;
		fake_grow = 0;
		return n;
	}
	fake_lists++;
	long n = max < fake_rows ? max : fake_rows;
	if ((intptr_t)h < 4096 || n > 4096) return -EFAULT;
	unsigned char *p = (unsigned char *)h;
	memset(p, 0, HEADER_LEN + (size_t)n * ROW_LEN);
	for (long i = 0; i < n; i++) {
		uint32_t pid = i == fake_rows - 1 ? __nonos_pid : (uint32_t)i + 1000;
		uint32_t ppid = pid == __nonos_pid ? fake_parent : 1;
		memcpy(p + HEADER_LEN + i * ROW_LEN, &pid, sizeof pid);
		memcpy(p + HEADER_LEN + i * ROW_LEN + ROW_PPID, &ppid, sizeof ppid);
	}
	return n;
}
