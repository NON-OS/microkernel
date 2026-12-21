/* The struct sysinfo of musl, as the NONOS C library has it, in place of the
 * one of the host: 256 bytes longer than the layout of the Linux kernel, so
 * a write of the whole of it shows past the layout Zig passes
 * (sysinfo_abi_tests.c). */
#ifndef FAKE_SYS_SYSINFO_H
#define FAKE_SYS_SYSINFO_H

struct sysinfo {
	unsigned long uptime;
	unsigned long loads[3];
	unsigned long totalram;
	unsigned long freeram;
	unsigned long sharedram;
	unsigned long bufferram;
	unsigned long totalswap;
	unsigned long freeswap;
	unsigned short procs, pad;
	unsigned long totalhigh;
	unsigned long freehigh;
	unsigned mem_unit;
	char __reserved[256];
};

#endif
