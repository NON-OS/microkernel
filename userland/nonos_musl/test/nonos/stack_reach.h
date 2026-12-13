/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The stack pthread_getattr_np reports for the calling thread, read, printed
 * and then written: a chain of frames, each written whole, down to within
 * REACH_MARGIN of its low end and never past it. A range that is not mapped
 * faults here, which the runner reports as a crash, so a PASS line says the
 * reported range, top to its lowest page, holds memory: a range reported one
 * page too low has the deepest frame in the unmapped guard page below.
 */
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include "test.h"

#define REACH_FRAME 1024
#define REACH_MARGIN 4096

struct reached {
	uintptr_t low;      /* the lowest byte of the reported stack */
	size_t size;        /* its size in bytes */
	size_t frames;      /* frames written on the way down */
	uintptr_t deepest;  /* the lowest frame written */
};

/* One frame, copied from the frame above so that frame stays live, then the
 * next one down until this one is within REACH_MARGIN of the low end. Each
 * frame is a little over REACH_FRAME bytes, so the last one written stays
 * above the low end. */
static __attribute__((noinline)) size_t reach(struct reached *r, volatile char *above)
{
	volatile char frame[REACH_FRAME];
	for (size_t i = 0; i < REACH_FRAME; i++) frame[i] = above[i] + 1;
	r->deepest = (uintptr_t)frame;
	if ((uintptr_t)frame - r->low < REACH_MARGIN) return 1;
	return 1 + reach(r, frame);
}

/* Read the stack of thread t as `who` and, when t is the calling thread,
 * write down it. 0 when the call succeeded and the range held. */
static int reach_stack(const char *who, pthread_t t, struct reached *r)
{
	pthread_attr_t a;
	void *low;
	int e = pthread_getattr_np(t, &a);
	if (e) {
		t_error("%s: pthread_getattr_np failed with %d\n", who, e);
		return 1;
	}
	e = pthread_attr_getstack(&a, &low, &r->size);
	pthread_attr_destroy(&a);
	if (e) {
		t_error("%s: pthread_attr_getstack failed with %d\n", who, e);
		return 1;
	}
	r->low = (uintptr_t)low;
	printf("%s: stack %p size %zu\n", who, low, r->size);
	if (!pthread_equal(t, pthread_self())) return 0;
	volatile char here[REACH_FRAME] = { 0 };
	uintptr_t at = (uintptr_t)here;
	if (at < r->low + REACH_MARGIN || at - r->low >= r->size) {
		t_error("%s: a local at %p is not inside the reported stack, %zu bytes above %p\n",
			who, (void *)at, r->size, low);
		return 1;
	}
	r->frames = reach(r, here);
	printf("%s: %zu frames written, the lowest %zu bytes above the low end\n",
		who, r->frames, (size_t)(r->deepest - r->low));
	return 0;
}
