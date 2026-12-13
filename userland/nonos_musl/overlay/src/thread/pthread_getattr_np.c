/*
 * NONOS: pthread_getattr_np of musl. A thread musl made carries the bounds of
 * its stack. For the main thread musl probed down from its auxiliary vector
 * with mremap, which NONOS refuses (ENOSYS, src/nonos/sys.c), and that vector
 * is in the data of crt1.c, not on the stack: the answer was one page at the
 * wrong place. The kernel maps the main stack whole at a fixed place
 * (src/nonos/main_stack.h), which is the answer here.
 */
#define _GNU_SOURCE
#include "pthread_impl.h"
#include "../nonos/main_stack.h"

int pthread_getattr_np(pthread_t t, pthread_attr_t *a)
{
	*a = (pthread_attr_t){0};
	a->_a_detach = t->detach_state>=DT_DETACHED;
	a->_a_guardsize = t->guard_size;
	if (t->stack) {
		a->_a_stackaddr = (uintptr_t)t->stack;
		a->_a_stacksize = t->stack_size;
	} else {
		a->_a_stackaddr = NONOS_MAIN_STACK_TOP;
		a->_a_stacksize = NONOS_MAIN_STACK_SIZE;
	}
	return 0;
}
