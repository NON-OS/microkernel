/*
 * FUTEX_WAKE_OP through __nonos_syscall (sys.c dispatch, futex_wake_op.c):
 * each operation on the second word, the shifted argument, the refusals
 * Linux gives an operation, a comparison or a word it does not take, and a
 * waiter on the second word woken only when the old value passes.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <linux/futex.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/syscall.h>
#include "fake.h"
#include "futex2_tests.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

/* FUTEX_OP of Linux in unsigned arithmetic: with the shift flag the operation
 * reaches bit 31, past what an int holds. */
#define ENC(op, arg, cmp, cmparg) ((int)(((unsigned)(op) << 28) | ((unsigned)(cmp) << 24) | \
	(((unsigned)(arg) & 0xfff) << 12) | ((unsigned)(cmparg) & 0xfff)))

static long wake_op(int *w1, int nr, int nr2, int *w2, int encoded)
{
	return __nonos_syscall(SYS_futex, (long)w1, FUTEX_WAKE_OP | FUTEX_PRIVATE_FLAG, nr, nr2, (long)w2, encoded);
}

int futex_wake_op_values(void)
{
	static int w1, w2;
	static const struct { int op, arg, before, after; } ops[] = {
		{ FUTEX_OP_SET, 5, 9, 5 }, { FUTEX_OP_ADD, 5, 9, 14 }, { FUTEX_OP_OR, 6, 9, 15 },
		{ FUTEX_OP_ANDN, 1, 9, 8 }, { FUTEX_OP_XOR, 3, 9, 10 },
	};
	for (unsigned i = 0; i < sizeof ops / sizeof *ops; i++) {
		w2 = ops[i].before;
		long r = wake_op(&w1, 1, 1, &w2, ENC(ops[i].op, ops[i].arg, FUTEX_OP_CMP_EQ, 0));
		CHECK(r == 0 && w2 == ops[i].after, "operation %d: %ld, the word %d", ops[i].op, r, w2);
	}
	w2 = 9;
	CHECK(wake_op(&w1, 1, 1, &w2, ENC(FUTEX_OP_OPARG_SHIFT | FUTEX_OP_ANDN, 3, FUTEX_OP_CMP_EQ, 0)) == 0 && w2 == 1,
	      "a shifted argument: the word %d", w2);
	w2 = 9;
	CHECK(wake_op(&w1, 1, 1, &w2, ENC(7, 1, FUTEX_OP_CMP_EQ, 0)) == -ENOSYS && w2 == 9, "an unknown operation");
	CHECK(wake_op(&w1, 1, 1, &w2, ENC(FUTEX_OP_SET, 1, 9, 0)) == -ENOSYS && w2 == 9, "an unknown comparison");
	CHECK(wake_op(&w1, 1, 1, (int *)((char *)&w2 + 1), ENC(FUTEX_OP_SET, 1, FUTEX_OP_CMP_EQ, 0)) == -EINVAL,
	      "an unaligned second word");
	CHECK(wake_op(&w1, 1, 1, 0, ENC(FUTEX_OP_SET, 1, FUTEX_OP_CMP_EQ, 0)) == -EFAULT, "no second word");
	return 0;
}

int futex_wake_op_wakes(void)
{
	static int w1;
	pthread_t t;
	futex2_start_waiter(&t);
	/* The word holds 0, which is not above 5: nobody on it is woken. */
	long r = wake_op(&w1, 1, 1, &futex2_word, ENC(FUTEX_OP_ADD, 0, FUTEX_OP_CMP_GT, 5));
	CHECK(r == 0 && futex2_woke == 1, "a comparison that fails woke %ld", r);
	r = wake_op(&w1, 1, 1, &futex2_word, ENC(FUTEX_OP_ADD, 0, FUTEX_OP_CMP_EQ, 0));
	pthread_join(t, 0);
	CHECK(r >= 1 && futex2_woke == 0, "a comparison that passes woke %ld, the wait ended with %ld", r, futex2_woke);
	return 0;
}
