/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * the check of sig.c that no handler runs in SME streaming mode. A handler here
 * runs from inside a library call (raise, kill, sigprocmask), and AAPCS64
 * has its caller leave streaming mode before any such call, so SVCR.SM is
 * clear. Where the kernel offers SME (AT_HWCAP2 bit 23, HWCAP2_SME), a set
 * SM means a call was made against the ABI: the library stops rather than
 * run a handler in a mode it was not written for. SVCR is read only then,
 * since reading it traps on a CPU without SME. Other machines check nothing.
 */
#ifdef __aarch64__
#include "atomic.h"

unsigned long __getauxval(unsigned long);

static void not_streaming(void)
{
	unsigned long svcr;
	if (!(__getauxval(26 /* AT_HWCAP2 */) & (1UL << 23))) return;
	__asm__ volatile("mrs %0, S3_3_C4_C2_2" : "=r"(svcr));
	if (svcr & 1) a_crash();
}
#else
static void not_streaming(void) {}
#endif
