/*
 * NONOS: musl's __clone. A thread is all MkThreadSpawn makes, so a request
 * for anything else (posix_spawn's CLONE_VFORK child, a fork-like clone)
 * is ENOSYS. Each new thread has its entry in the thread table before it
 * runs, with the thread that started it, which exit() and a signal sent to
 * it need (src/nonos/threads.c).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <stdarg.h>
#include "pthread_impl.h"
#include "../nonos/nonos.h"
#include "../nonos/threads.h"

hidden int __nonos_clone_raw(int (*)(void *), void *, int, void *, int *, void *, int *);

int __clone(int (*func)(void *), void *stack, int flags, void *arg, ...)
{
	va_list ap;
	int *ptid, *ctid;
	void *tls;
	va_start(ap, arg);
	ptid = va_arg(ap, int *);
	tls = va_arg(ap, void *);
	ctid = va_arg(ap, int *);
	va_end(ap);
	if (!(flags & CLONE_VM) || (flags & CLONE_VFORK)) return -ENOSYS;
	if (ctid) __nonos_clear_tid = (volatile int *)ctid;
	/* With the table full the thread still runs, with no entry: no signal
	 * from another thread reaches it and exit() does not end it. */
	unsigned gen;
	int entry = __nonos_thread_reserve(&gen);
	int tid = __nonos_clone_raw(func, stack, flags, arg, ptid, tls, ctid);
	if (entry > 0) __nonos_thread_named(entry, gen, tid > 0 ? tid : 0, __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0));
	return tid;
}
