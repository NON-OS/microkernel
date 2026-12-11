/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * __nonos_syscall for the probe C library (probe-libc.sh): musl with the
 * NONOS call seam, run on a Linux host. Every call the library makes comes
 * here, as it comes to src/nonos/sys.c on NONOS, and is answered the way
 * the NONOS C library answers that number (probe_cases.h, written from its
 * sources by probe-cases.awk): a call it does work for goes to the host, a
 * fixed refusal or fixed answer is given as it gives it, and a call it has
 * no case for is ENOSYS. Each refusal and each call with no case is named
 * on stderr: "refused NUMBER" or "unanswered NUMBER". What the host then
 * does with a forwarded call is the answer of Linux, not of NONOS, so a run is a
 * prediction; probe_rules.h refuses the forms of forwarded calls the NONOS
 * library is known to refuse.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <netinet/in.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <sys/syscall.h>

static long host(long n, long a, long b, long c, long d, long e, long f)
{
	unsigned long ret;
	register long r10 __asm__("r10") = d;
	register long r8 __asm__("r8") = e;
	register long r9 __asm__("r9") = f;
	__asm__ __volatile__ ("syscall" : "=a"(ret) : "a"(n), "D"(a), "S"(b),
	                      "d"(c), "r"(r10), "r"(r8), "r"(r9)
	                      : "rcx", "r11", "memory");
	return ret;
}

/* One line, one write, so lines of several threads never mix. */
static void note(const char *what, long n)
{
	char line[48], digits[24];
	int len = 0, d = 0;
	while (*what) line[len++] = *what++;
	line[len++] = ' ';
	do digits[d++] = '0' + n % 10; while (n /= 10);
	while (d) line[len++] = digits[--d];
	line[len++] = '\n';
	host(SYS_write, 2, (long)line, len, 0, 0, 0);
}

#include "probe_cases.h"
#include "probe_rules.h"

long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f)
{
	unsigned i;
	for (i = 0; i < sizeof fixed / sizeof *fixed; i++)
		if (fixed[i].nr == n) {
			if (fixed[i].answer < 0) note("refused", n);
			return fixed[i].answer;
		}
	long r = ruled(n, a, b, c, d);
	if (r) {
		note("refused", n);
		return r;
	}
	for (i = 0; i < sizeof forwarded / sizeof *forwarded; i++)
		if (forwarded[i] == n) return host(n, a, b, c, d, e, f);
	note("unanswered", n);
	return -ENOSYS;
}
