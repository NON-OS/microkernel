/*
 * Signals a thread sends itself: raise, abort, kill of this process and
 * tkill of this thread. NONOS delivers no signal to a native process, so the
 * library delivers these, as Linux would: a blocked signal waits pending
 * until the mask of the thread lets it through, and is delivered before the call
 * that unblocked it returns. Delivery is what sigaction recorded: ignore;
 * the default, which ignores SIGCHLD, SIGCONT, SIGURG, SIGWINCH and the stop
 * signals (nothing stops a native process for job control) and ends the
 * program for any other, as killed by it (exit code 128 + the signal); or
 * the handler, with its mask, SA_NODEFER, SA_RESETHAND and SA_SIGINFO as
 * Linux reads them, on the alternate stack when SA_ONSTACK asks and one is
 * set. A handler returns to the library, which goes on; no signal frame is
 * built, so __restore_rt is never reached. A signal from another thread of
 * the process is taken as the outermost library entry returns (sig_taken.h).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdint.h>
#include <string.h>
#include <ucontext.h>
#include "lock.h"
#include "nonos.h"
#include "sig_sme.h"
#include "threads.h"

struct k_sigaction { void *handler; unsigned long flags; void *restorer; unsigned mask[2]; };
typedef void (*plain_fn)(int);
typedef void (*info_fn)(int, siginfo_t *, void *);

static struct k_sigaction actions[_NSIG];
static volatile int sig_lock[1];
static __thread uint64_t mask, pending;
static __thread int depth;    /* library entries this thread is inside */
static __thread stack_t alt = { .ss_flags = SS_DISABLE };

hidden _Noreturn void __nonos_exit_group(int code);
hidden void __nonos_call_on_stack(void *top, void (*fn)(void *), void *arg);

#define BIT(s) (1ULL << ((s) - 1))
#define UNBLOCKABLE (BIT(SIGKILL) | BIT(SIGSTOP))

/* On the alternate stack, judged by where the stack is, as Linux judges it:
 * a handler left by siglongjmp leaves it with no flag to clear. */
static int on_alt(void)
{
	char *sp = __builtin_frame_address(0);
	return !(alt.ss_flags & SS_DISABLE) && sp > (char *)alt.ss_sp && sp <= (char *)alt.ss_sp + alt.ss_size;
}

struct call { void *handler; int sig, info; siginfo_t *si; ucontext_t *uc; };

static void call(void *p)
{
	struct call *c = p;
	if (c->info) ((info_fn)c->handler)(c->sig, c->si, c->uc);
	else ((plain_fn)c->handler)(c->sig);
}

static int ignored_by_default(int sig)
{
	switch (sig) {
	case SIGCHLD: case SIGCONT: case SIGURG: case SIGWINCH:
	case SIGSTOP: case SIGTSTP: case SIGTTIN: case SIGTTOU: return 1;
	}
	return 0;
}

static void deliver(int sig)
{
	LOCK(sig_lock);
	struct k_sigaction a = actions[sig];
	plain_fn h = (plain_fn)a.handler;
	if (h != SIG_DFL && h != SIG_IGN && (a.flags & SA_RESETHAND)) actions[sig].handler = 0;
	UNLOCK(sig_lock);
	if (h == SIG_IGN) return;
	if (h == SIG_DFL) {
		if (!ignored_by_default(sig)) __nonos_exit_group(128 + sig);
		return;
	}
	uint64_t saved = mask;
	mask |= (uint64_t)a.mask[1] << 32 | a.mask[0];
	if (!(a.flags & SA_NODEFER)) mask |= BIT(sig);
	mask &= ~UNBLOCKABLE;
	siginfo_t si;
	ucontext_t uc;
	memset(&si, 0, sizeof si);
	memset(&uc, 0, sizeof uc);
	si.si_signo = sig;
	si.si_code = SI_TKILL;
	si.si_pid = __nonos_pid;
	si.si_uid = 1000;
	not_streaming();
	struct call c = { a.handler, sig, !!(a.flags & SA_SIGINFO), &si, &uc };
	/* The handler alone runs outside the library, so it may call it. */
	int outer = depth;
	depth = 0;
	if ((a.flags & SA_ONSTACK) && !(alt.ss_flags & SS_DISABLE) && !on_alt())
		__nonos_call_on_stack((char *)alt.ss_sp + alt.ss_size, call, &c);
	else
		call(&c);
	depth = outer;
	mask = saved;
}

#include "sig_queue.h"

/* Each pending signal the mask lets through, lowest first, as Linux does:
 * the standard ones, then the real-time ones by number. */
static void deliver_pending(void)
{
	uint64_t due;
	while ((due = pending & ~mask)) {
		int sig = __builtin_ctzll(due) + 1;
		pending &= ~BIT(sig);
		if (sig < RT_FIRST || rt_take(sig)) deliver(sig);
	}
}

#include "sig_taken.h"
#include "sig_calls.h"
