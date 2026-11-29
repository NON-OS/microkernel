/*
 * NONOS: musl's __clone. A thread is all MkThreadSpawn makes, so a request
 * for anything else (posix_spawn's CLONE_VFORK child, a fork-like clone)
 * is ENOSYS. Each new thread is recorded with the thread that started it,
 * which exit() needs (src/nonos/sys.c exit_group).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <stdarg.h>
#include "pthread_impl.h"
#include "../nonos/nonos.h"

hidden int __nonos_clone_raw(int (*)(void *), void *, int, void *, int *, void *, int *);
hidden void __nonos_thread_started(uint32_t tid, uint32_t spawner);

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
	int tid = __nonos_clone_raw(func, stack, flags, arg, ptid, tls, ctid);
	if (tid > 0) __nonos_thread_started(tid, __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0));
	return tid;
}
