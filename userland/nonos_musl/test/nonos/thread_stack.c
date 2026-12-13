/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * pthread_getattr_np on a created thread. A thread made with a stack of
 * THREAD_STACK bytes reads its own bounds and writes frames down to within a
 * few pages of the low end (stack_reach.h); the thread that made it reads
 * the same bounds through its handle. The reported size is at least the
 * asked size, on NONOS and on Linux alike.
 */
#include "stack_reach.h"

#define THREAD_STACK (256 << 10)

static struct reached inside;

static void *walk(void *p)
{
	(void)p;
	return (void *)(uintptr_t)reach_stack("nonos/thread_stack", pthread_self(), &inside);
}

int main(void)
{
	pthread_attr_t a;
	pthread_t t;
	struct reached outside = { 0 };
	void *failed;
	pthread_attr_init(&a);
	pthread_attr_setstacksize(&a, THREAD_STACK);
	int e = pthread_create(&t, &a, walk, 0);
	pthread_attr_destroy(&a);
	if (e) {
		t_error("pthread_create failed with %d\n", e);
		return t_status;
	}
	reach_stack("nonos/thread_stack from its maker", t, &outside);
	pthread_join(t, &failed);
	if (failed) return t_status;
	if (inside.size < THREAD_STACK)
		t_error("the size is %zu, %d was asked\n", inside.size, THREAD_STACK);
	if (outside.low != inside.low || outside.size != inside.size)
		t_error("its maker reads %#lx size %zu, the thread %#lx size %zu\n",
			(unsigned long)outside.low, outside.size, (unsigned long)inside.low, inside.size);
	return t_status;
}
