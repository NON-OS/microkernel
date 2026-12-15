/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What tools/nonos-native-check must refuse, every function by name: each
 * one traps into the kernel by itself. own_trap holds the machine trap.
 * getpid takes a public name of the NONOS C library and do_open the name of
 * a file-local function of it that traps, so a check that trusted names
 * would take both. On x86_64 own_gate reaches the kernel through the
 * user-callable trap gate at vector 0x80
 * (src/arch/x86_64/idt/ops/init_irqs.rs) and own_enter holds sysenter.
 * own_hidden traps under the symbol " own_hidden", a name that starts with
 * a space, which the check names ?own_hidden. Built with -DBROKEN,
 * own_broken traps under a name with new lines in it that, as
 * llvm-objdump prints it, makes a label getpid: the file is refused for
 * the name before it is read.
 */
#if defined(__x86_64__)
#define TRAP(with) \
	long answer; \
	__asm__ volatile(with : "=a"(answer) : "a"(number) : "rcx", "r11", "memory"); \
	return answer
__attribute__((noinline)) long own_gate(long number) { TRAP("int $0x80"); }
__attribute__((noinline)) long own_enter(long number) { TRAP("sysenter"); }
#define MACHINE_TRAP "syscall"
#elif defined(__aarch64__)
#define TRAP(with) \
	register long x8 __asm__("x8") = number; \
	register long x0 __asm__("x0") = 0; \
	__asm__ volatile(with : "+r"(x0) : "r"(x8) : "memory"); \
	return x0
#define MACHINE_TRAP "svc #0"
#else
#error "no port for this machine"
#endif
__attribute__((noinline)) long own_trap(long number) { TRAP(MACHINE_TRAP); }
__attribute__((noinline)) int getpid(void) { long number = 39; TRAP(MACHINE_TRAP); }
__attribute__((noinline)) static long do_open(long number) { TRAP(MACHINE_TRAP); }
__attribute__((noinline)) long own_hidden(long number) __asm__(" own_hidden");
__attribute__((noinline)) long own_hidden(long number) { TRAP(MACHINE_TRAP); }
#ifdef BROKEN
__attribute__((noinline)) long own_broken(long number) __asm__("own_broken\n\n0000000000001000 <getpid>:");
__attribute__((noinline)) long own_broken(long number) { TRAP(MACHINE_TRAP); }
#else
#define own_broken(number) 0
#endif

int main(int argc, char **argv) {
	(void)argv;
	long sum = own_trap(argc) + getpid() + do_open(argc) + own_hidden(argc) + own_broken(argc);
#if defined(__x86_64__)
	sum += own_gate(argc) + own_enter(argc);
#endif
	return (int)sum;
}
