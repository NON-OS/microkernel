/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A program that traps into the kernel by itself, past the C library:
 * tools/nonos-native-check refuses its object and a program linked from
 * it, as build.sh would refuse such a part of perl (test/run.sh holds
 * both).
 */
int main(void)
{
#if defined(__x86_64__)
	long r;
	__asm__ volatile("syscall" : "=a"(r) : "a"(39L) : "rcx", "r11", "memory");
#elif defined(__aarch64__)
	register long x8 __asm__("x8") = 172;
	register long x0 __asm__("x0");
	__asm__ volatile("svc 0" : "=r"(x0) : "r"(x8) : "memory");
	long r = x0;
#else
#error "no trap known for this machine"
#endif
	return (int)r;
}
