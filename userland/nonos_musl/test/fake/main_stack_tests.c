/*
 * pthread_getattr_np (overlay/src/thread/pthread_getattr_np.c): the main
 * thread gets the bounds the kernel maps its stack at, held to USER_STACK_BASE
 * and USER_STACK_SIZE of the kernel, which run.sh reads from
 * src/process/userspace/constants.rs. A thread musl made keeps the bounds,
 * guard and detach state musl gave it.
 */
#include <stdio.h>
#include "stack_include/pthread_impl.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* crt1.c builds the auxiliary vector in its own data, as this does. */
static size_t block[64];
struct fake_libc fake_libc = { block + 8 };
static int probes;

void *fake_mremap(void *old, size_t from, size_t to, int flags)
{
	(void)old, (void)from, (void)to, (void)flags;
	probes++;
	errno = ENOSYS; /* sys.c: case SYS_mremap */
	return MAP_FAILED;
}

int main_stack_bounds(void)
{
	struct pthread main_thread = { 0 };
	pthread_attr_t a;
	probes = 0;
	CHECK(pthread_getattr_np(&main_thread, &a) == 0, "refused");
	CHECK(a._a_stackaddr == KERNEL_STACK_TOP, "top %#lx, the kernel maps up to %#lx",
	      a._a_stackaddr, (unsigned long)KERNEL_STACK_TOP);
	CHECK(a._a_stacksize == KERNEL_STACK_SIZE, "size %lu, the kernel maps %lu",
	      a._a_stacksize, (unsigned long)KERNEL_STACK_SIZE);
	CHECK(a._a_stackaddr % PAGE_SIZE == 0 && a._a_stacksize % PAGE_SIZE == 0, "not whole pages");
	CHECK(probes == 0, "probed with mremap %d times", probes);
	return 0;
}

int thread_stack_kept(void)
{
	static char stack[2 * PAGE_SIZE];
	struct pthread t = { DT_DETACHED, PAGE_SIZE, stack + sizeof stack, sizeof stack };
	pthread_attr_t a;
	probes = 0;
	CHECK(pthread_getattr_np(&t, &a) == 0, "refused");
	CHECK(a._a_stackaddr == (uintptr_t)t.stack && a._a_stacksize == t.stack_size,
	      "bounds %#lx %lu, the thread has %p %zu", a._a_stackaddr, a._a_stacksize, t.stack, t.stack_size);
	CHECK(a._a_guardsize == PAGE_SIZE && a._a_detach == 1, "guard %lu detach %d", a._a_guardsize, a._a_detach);
	t.detach_state = DT_JOINABLE;
	CHECK(pthread_getattr_np(&t, &a) == 0 && a._a_detach == 0, "a joinable thread read as detached");
	CHECK(probes == 0, "probed with mremap %d times", probes);
	return 0;
}
