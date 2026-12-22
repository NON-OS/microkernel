/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The NONOS side of the C library: the trap into the kernel, the four-byte
 * call tags of abi/syscalls.toml, and what the files under src/nonos share.
 * Nothing here is visible to programs; every symbol is hidden.
 */
#ifndef NONOS_INTERNAL_H
#define NONOS_INTERNAL_H

#include <stddef.h>
#include <stdint.h>

#define NONOS_TAG(a, b, c, d) \
	((long)(a) | ((long)(b) << 8) | ((long)(c) << 16) | ((long)(d) << 24))

#define MK_EXIT          NONOS_TAG('M','E','X','T')
#define MK_YIELD         NONOS_TAG('M','Y','L','D')
#define MK_GETPID        NONOS_TAG('M','G','P','D')
#define MK_PID_ALIVE     NONOS_TAG('M','P','A','L')
#define MK_ARGS          NONOS_TAG('M','K','A','R')
#define MK_MMAP          NONOS_TAG('M','M','A','P')
#define MK_MUNMAP        NONOS_TAG('M','U','M','P')
#define MK_MPROTECT      NONOS_TAG('M','P','R','T')
#define MK_THREAD_SPAWN  NONOS_TAG('M','T','S','P')
#define MK_THREAD_REDIRECT NONOS_TAG('M','T','R','D')
#define MK_SET_TLS       NONOS_TAG('M','S','T','B')
#define MK_FUTEX_WAIT    NONOS_TAG('M','F','T','W')
#define MK_FUTEX_WAKE    NONOS_TAG('M','F','T','K')
#define MK_TIME_MILLIS   NONOS_TAG('M','T','M','S')
#define MK_TIME_MONO     NONOS_TAG('M','M','O','N')
#define MK_CPU_TIME      NONOS_TAG('M','C','P','U')
#define MK_STDOUT_WRITE  NONOS_TAG('M','S','O','W')
#define MK_STDIN_READ    NONOS_TAG('M','S','R','D')
#define MK_TTY_QUERY     NONOS_TAG('M','T','T','Q')
#define MK_SERVICE_LOOKUP NONOS_TAG('M','S','V','L')
#define MK_IPC_CALL      NONOS_TAG('M','I','C','L')
#define MK_IPC_RECV_FROM NONOS_TAG('M','I','R','F')
#define MK_IPC_SEND_PID  NONOS_TAG('M','I','S','P')
#define MK_WAIT          NONOS_TAG('M','W','A','T')
#define MK_KILL          NONOS_TAG('M','K','I','L')
#define MK_CAP_CHECK     NONOS_TAG('M','C','C','K')
#define MK_PROC_STAT     NONOS_TAG('M','P','S','T')
#define MK_PROC_SPAWN    NONOS_TAG('M','S','P','N')
#define MK_PROC_INPUT    NONOS_TAG('M','P','I','N')
#define MK_PROC_OUTPUT   NONOS_TAG('M','O','U','T')
#define MK_FILE_ROOT     NONOS_TAG('M','F','R','T')
#define CRYPTO_RANDOM    NONOS_TAG('C','R','N','D')

/* The one way into the kernel, as the trap of the std layer makes it
 * (toolchain/nonos-std/sys/pal/nonos/trap.rs). x86_64: number in rax,
 * arguments in rdi, rsi, rdx, r10, r8, r9, the answer in rax; the
 * instruction burns rcx and r11. aarch64: number in x8, arguments in
 * x0..x5, the answer in x0. */
#if defined(__x86_64__)
static inline long __nonos_trap(long n, long a1, long a2, long a3,
                                long a4, long a5, long a6)
{
	unsigned long ret;
	register long r10 __asm__("r10") = a4;
	register long r8 __asm__("r8") = a5;
	register long r9 __asm__("r9") = a6;
	__asm__ __volatile__ ("syscall" : "=a"(ret) : "a"(n), "D"(a1), "S"(a2),
	                      "d"(a3), "r"(r10), "r"(r8), "r"(r9)
	                      : "rcx", "r11", "memory");
	return ret;
}
#elif defined(__aarch64__)
static inline long __nonos_trap(long n, long a1, long a2, long a3,
                                long a4, long a5, long a6)
{
	register long x8 __asm__("x8") = n;
	register long x0 __asm__("x0") = a1;
	register long x1 __asm__("x1") = a2;
	register long x2 __asm__("x2") = a3;
	register long x3 __asm__("x3") = a4;
	register long x4 __asm__("x4") = a5;
	register long x5 __asm__("x5") = a6;
	__asm__ __volatile__ ("svc #0" : "+r"(x0) : "r"(x8), "r"(x1), "r"(x2),
	                      "r"(x3), "r"(x4), "r"(x5) : "memory");
	return x0;
}
#else
#error "the NONOS C library has no system call for this architecture"
#endif

/* The Linux-numbered request the code of musl makes, answered in NONOS
 * terms: a negative errno or a result, exactly as the Linux kernel would
 * return it. Numbers nothing answers return -ENOSYS (see sys.c). */
long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f);

/* The pid of the process, read once at start: the MGPD of a thread is its own. */
extern uint32_t __nonos_pid;
/* The address musl asked the kernel to clear and wake at thread exit. */
extern volatile int *__nonos_clear_tid;

long __nonos_now_mono_ms(void);
long __nonos_now_wall_ms(void);
void __nonos_sleep_ms(unsigned long ms);

/* The CPU clocks, getrusage and times (cputime.c). */
struct timespec; struct rusage; struct tms;
long __nonos_cpu_clock(int clk, struct timespec *ts);
long __nonos_clock_res(int clk);
long __nonos_getrusage(int who, struct rusage *ru);
long __nonos_times(struct tms *t);
/* getpriority and setpriority (prio.c). */
long __nonos_prio_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

/* chown and its forms (chown.c), and the thread name of prctl (thread_name.c). */
long __nonos_chown(long n, long a, long b, long c, long d, long e);
long __nonos_prctl(int option, unsigned long arg);
/* Service calls (svc.c): look a service up once, then call it. */
int __nonos_service_port(const char *name, uint32_t *port);
/* The addresses this process gives names off Direct (names.c). */
int __nonos_stand_in(const char *name, size_t l, unsigned char ip[4]);
size_t __nonos_name_of(const unsigned char ip[4], char out[254]);
long __nonos_ipc_call(uint32_t port, const void *tx, size_t tx_len,
                      void *rx, size_t rx_len, unsigned long timeout_ms);
long __nonos_getppid(void); /* the parent MkProcStat names (ppid.c) */
int __nonos_dotdot_dir(const char *prefix); /* the lookup a ".." leaves (dotdot.c) */

#endif
