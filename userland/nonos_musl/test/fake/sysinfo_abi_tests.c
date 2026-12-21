/*
 * sysinfo writes the layout of the Linux kernel alone (sysinfo.c), not the
 * struct of musl, which is 256 bytes longer: Zig passes the kernel layout,
 * and a write of the whole struct of musl zeroed that much of its stack.
 */
#include <stdio.h>
#include <string.h>
#include <sys/sysinfo.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_sysinfo(struct sysinfo *si);

/* The struct sysinfo of the Linux kernel on a 64-bit machine. */
#define KERNEL_LAYOUT 112

int sysinfo_kernel_layout(void)
{
	union { struct sysinfo si; unsigned char b[sizeof(struct sysinfo)]; } buf;
	memset(&buf, 0xa5, sizeof buf);
	fake_procstat_on = 1;
	long r = __nonos_sysinfo(&buf.si);
	fake_procstat_on = 0;
	CHECK(r == 0 && buf.si.totalram == 1048576 && buf.si.mem_unit == 1, "sysinfo %ld", r);
	for (size_t i = KERNEL_LAYOUT; i < sizeof buf; i++)
		CHECK(buf.b[i] == 0xa5, "byte %zu, past the kernel layout, written", i);
	return 0;
}
