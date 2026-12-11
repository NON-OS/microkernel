/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A program that traps into the kernel by itself, with the Linux number of
 * getpid. On NONOS that trap reaches nothing that understands it. run.sh
 * checks that check-traps.sh refuses the object and check-elf.sh the
 * program linked from it.
 */
int main(void)
{
#if defined(__x86_64__)
	long r;
	__asm__ __volatile__ ("syscall" : "=a"(r) : "a"(39L) : "rcx", "r11", "memory");
#else
	register long x8 __asm__("x8") = 172;
	register long r __asm__("x0");
	__asm__ __volatile__ ("svc #0" : "=r"(r) : "r"(x8) : "memory");
#endif
	return (int)r;
}
