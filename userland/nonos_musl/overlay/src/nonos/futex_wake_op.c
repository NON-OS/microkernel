/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * FUTEX_WAKE_OP of Linux: one atomic operation on a second word, a wake of
 * the first word, and a wake of the second when the value it held before
 * passes a comparison. musl makes no such call; programs that make their
 * own futex calls do, Zig std among them. NONOS has no memory shared between
 * processes, so an atomic operation of this process is the whole of the
 * atomicity Linux gives, and the wakes are those of sys.c.
 */
#include <errno.h>
#include <stdint.h>
#include "nonos.h"
#include "futex2.h"

/* The fields of the encoded operation, as include/uapi/linux/futex.h of Linux
 * lays them out: the operation in bits 28 to 30, a shift flag in bit 31, the
 * comparison in bits 24 to 27, then two 12-bit signed arguments. */
enum { OP_SET, OP_ADD, OP_OR, OP_ANDN, OP_XOR };
enum { CMP_EQ, CMP_NE, CMP_LT, CMP_LE, CMP_GT, CMP_GE };
#define OPARG_SHIFT 8

static int twelve_bits(unsigned v)
{
	v &= 0xfff;
	return v & 0x800 ? (int)v - 0x1000 : (int)v;
}

/* The new value of the word for op, or 0 when op is none Linux has. */
static int apply(unsigned op, int old, int arg, int *now)
{
	switch (op) {
	case OP_SET: *now = arg; return 1;
	case OP_ADD: *now = (int)((unsigned)old + (unsigned)arg); return 1;
	case OP_OR: *now = old | arg; return 1;
	case OP_ANDN: *now = old & ~arg; return 1;
	case OP_XOR: *now = old ^ arg; return 1;
	default: return 0;
	}
}

static int passes(unsigned cmp, int old, int arg)
{
	switch (cmp) {
	case CMP_EQ: return old == arg;
	case CMP_NE: return old != arg;
	case CMP_LT: return old < arg;
	case CMP_LE: return old <= arg;
	case CMP_GT: return old > arg;
	default: return old >= arg;
	}
}

/* nr waiters of uaddr woken, and nr2 of uaddr2 when the old value of uaddr2
 * passes; the count woken. An operation or comparison Linux does not have is
 * refused before the word changes. */
hidden long __nonos_futex_wake_op(volatile int *uaddr, int nr, int nr2, volatile int *uaddr2, int encoded)
{
	unsigned op = ((unsigned)encoded >> 28) & 0xf, cmp = ((unsigned)encoded >> 24) & 0xf;
	int arg = twelve_bits((unsigned)encoded >> 12), cmparg = twelve_bits((unsigned)encoded);
	int scratch;
	if (cmp > CMP_GE || !apply(op & ~OPARG_SHIFT, 0, 0, &scratch)) return -ENOSYS;
	if (!uaddr2) return -EFAULT;
	if ((uintptr_t)uaddr2 % sizeof(int)) return -EINVAL;
	if (op & OPARG_SHIFT) arg = (int)(1u << (arg & 31));
	int old = __atomic_load_n(uaddr2, __ATOMIC_RELAXED), now;
	do {
		apply(op & ~OPARG_SHIFT, old, arg, &now);
	} while (!__atomic_compare_exchange_n(uaddr2, &old, now, 0, __ATOMIC_SEQ_CST, __ATOMIC_RELAXED));
	long woken = nr > 0 ? __nonos_futex_wake(uaddr, nr) : 0;
	if (passes(cmp, old, cmparg) && nr2 > 0) woken += __nonos_futex_wake(uaddr2, nr2);
	return woken;
}
