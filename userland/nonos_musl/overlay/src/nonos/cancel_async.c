/*
 * Asynchronous cancellation of a thread that never calls the library, such
 * as one spinning in for (;;): the SIGCANCEL of pthread_cancel (sys.c do_tkill)
 * also marks the thread with MkThreadRedirect (adr/0002-thread-redirect.md),
 * and at its next timer return to user mode the kernel sends it to
 * redirected below, its whole context kept in the kernel. There it is
 * cancelled when its cancellation is enabled and asynchronous, as Linux
 * cancels it from the SIGCANCEL handler; any other thread is returned to
 * exactly where it was.
 *
 * The handler is set once, on the first cancel of another thread. The call
 * needs the ThreadRedirect capability, which a program holds only by its
 * manifest: without it the set is refused, nothing is marked, and every
 * cancellation stays deferred, acted on at the next cancellation point.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include "nonos.h"
#include "pthread_impl.h"

#define REDIRECT_SET 0
#define REDIRECT_MARK 1
#define REDIRECT_RESUME 2

hidden _Noreturn void __nonos_exit_group(int code);

/* 0: not asked yet; 1: the handler is set; -1: the kernel refused it. */
static int handler_state;

/* Where the kernel sends a marked thread, with its own id, as if called; it
 * never returns, since no return address was written for it. */
hidden _Noreturn void __nonos_cancel_redirected(uint32_t tid)
{
	(void)tid;
	if (__pthread_self()->cancel && !__pthread_self()->canceldisable
	    && __pthread_self()->cancelasync)
		pthread_exit(PTHREAD_CANCELED);
	__nonos_trap(MK_THREAD_REDIRECT, REDIRECT_RESUME, 0, 0, 0, 0, 0);
	/* Resume returns only to a thread the kernel did not redirect: that
	 * thread has no context to go back to, so the process cannot go on. */
	__nonos_exit_group(128 + SIGABRT);
}

static int handler_set(void)
{
	int state = __atomic_load_n(&handler_state, __ATOMIC_ACQUIRE);
	if (state) return state > 0;
	long r = __nonos_trap(MK_THREAD_REDIRECT, REDIRECT_SET, (long)__nonos_cancel_redirected, 0, 0, 0, 0);
	__atomic_store_n(&handler_state, r == 0 ? 1 : -1, __ATOMIC_RELEASE);
	return r == 0;
}

/* Mark thread tid, another thread of this process, for the handler. 0 when
 * it is marked or already was; the kernel answer otherwise. A refusal
 * leaves the cancel deferred, which the flag already carries. */
hidden long __nonos_cancel_async(uint32_t tid)
{
	if (!handler_set()) return -EPERM;
	long r = __nonos_trap(MK_THREAD_REDIRECT, REDIRECT_MARK, tid, 0, 0, 0, 0);
	return r == -EBUSY ? 0 : r;
}
