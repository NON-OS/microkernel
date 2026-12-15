/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The shapes of a development probe object that `refuses` holds the --dev
 * check to (refuses_dev.sh), one per CASE, each compiled as build.sh of the
 * C library compiles the probe: -O2 -fno-stack-protector -ffunction-sections
 * -ffreestanding.
 *   PROBE   the two functions, each argument built on the stack from an
 *           immediate; ARG is the one of the tool form.
 *   RODATA  the tool form reads its argument from data the program defines:
 *           a relocated instruction, which traps.awk reads as anything.
 *   HELPER  both trap through a static helper, a local `t` of its own.
 *   LOCAL   the two functions of PROBE and a local symbol beside them.
 *   NOTRAP  the local sign returns without a trap: the trap scan names one.
 *   CTOR    the local sign a constructor: no relocation in either function,
 *           one in .rela.init_array, that runs it at every start.
 *   EXTRA   a section of its own beside the two, with no symbol in it.
 *   WX      a second .text.nonos_dev_probe_tool_form and .comment, names
 *           of the list, each made written and run.
 *   SPACED  sections written and run under a name with a space, its first
 *           word one of the list, as data and as space alone.
 *   TRIMMED a section ".comment " of data: the list holds .comment.
 *   JOINED  a section ".comment .note.GNU-stack" of data: two words of the
 *           list, each a whole word, side by side.
 *   MAIN    a program that calls both.
 */
#define PROBE 1
#define RODATA 2
#define HELPER 3
#define LOCAL 4
#define MAIN 5
#define NOTRAP 6
#define CTOR 7
#define EXTRA 8
#define WX 9
#define SPACED 10
#define TRIMMED 11
#define JOINED 12
#ifndef ARG
#define ARG 0x45504f4eL
#endif

long nonos_dev_probe_tool_form(void);
long nonos_dev_probe_local_sign(void);
extern const long probe_word;

#if CASE == MAIN
const long probe_word = 1;
int main(void) { return (int)(nonos_dev_probe_tool_form() + nonos_dev_probe_local_sign()); }
#else
static inline __attribute__((always_inline)) long trap(long number, long arg)
{
#if defined(__x86_64__)
	long answer;
	__asm__ volatile("syscall" : "=a"(answer) : "a"(number), "D"(arg) : "rcx", "r11", "memory");
	return answer;
#elif defined(__aarch64__)
	register long x8 __asm__("x8") = number;
	register long x0 __asm__("x0") = arg;
	__asm__ volatile("svc #0" : "+r"(x0) : "r"(x8) : "memory");
	return x0;
#else
#error "no port for this machine"
#endif
}

#if CASE == HELPER
static __attribute__((noinline)) long helper(long number)
{
	volatile long word = number;
	return trap(number, (long)&word);
}
long nonos_dev_probe_tool_form(void) { return helper(1); }
long nonos_dev_probe_local_sign(void) { return helper(2); }
#else
#if CASE == RODATA
long nonos_dev_probe_tool_form(void) { return trap(1, (long)&probe_word); }
#else
long nonos_dev_probe_tool_form(void)
{
	volatile long word = ARG;
	return trap(1, (long)&word);
}
#endif
#if CASE == CTOR
__attribute__((constructor))
#endif
long nonos_dev_probe_local_sign(void)
{
	volatile long word = 0;
#if CASE == NOTRAP
	return word;
#else
	return trap(2, (long)&word);
#endif
}
#endif
#if CASE == LOCAL
__attribute__((used)) static const char probe_mark[] = "dev";
#endif
#if CASE == EXTRA
__asm__(".section .probe_extra,\"a\"\n.byte 1\n.previous");
#endif
#if CASE == WX
__asm__(".section .text.nonos_dev_probe_tool_form,\"awx\",@progbits,unique,9\n.previous");
__asm__(".section .comment,\"awx\",@progbits\n.byte 1\n.previous");
#endif
#if CASE == SPACED
__asm__(".section \".comment x\",\"awx\",@progbits\n.byte 1\n.previous");
__asm__(".section \".note.GNU-stack y\",\"awx\",@nobits\n.zero 8\n.previous");
#endif
#if CASE == TRIMMED
__asm__(".section \".comment \",\"a\",@progbits\n.byte 1\n.previous");
#endif
#if CASE == JOINED
__asm__(".section \".comment .note.GNU-stack\",\"a\",@progbits\n.byte 1\n.previous");
#endif
#endif
