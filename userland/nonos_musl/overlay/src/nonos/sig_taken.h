/*
 * Signals other threads of the process sent this one (threads.c), and the
 * SIGALRM of the real timer (itimer.c), taken where the library holds
 * nothing: as the outermost library entry begins and as it returns
 * (adr/0007-thread-signals.md). Included at the end of
 * sig.c for its state. That state is TLS, which is not there before
 * __init_tp sets the thread pointer and can_do_threads: __init_tls maps a
 * TLS block too big for builtin_tls first, so no call takes one before.
 */
#include "libc.h"
#include "threads.h"

/* The entry of this thread in the table, -1 until known. The main thread
 * has entry 0. Any other takes its own only after its first change of mask,
 * by which musl gives it the mask of its creator, so a new thread takes
 * nothing with the empty mask it starts with. */
static __thread int slot = -1;
static __thread int masked;
static __thread uint32_t self;

static uint32_t self_id(void)
{
	if (!self) self = (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	return self;
}

static int own_slot(void)
{
	if (slot < 0 && (masked || self_id() == __nonos_pid)) {
		int i = __nonos_thread_slot(self_id());
		if (i == 0 || (i > 0 && masked)) slot = i;
	}
	return slot;
}

/* Taken with depth raised; deliver drops it to 0 around the handler alone. */
static void take(void)
{
	if (own_slot() >= 0 && __nonos_thread_sent(slot)) {
		pending |= __nonos_thread_take(slot);
		deliver_pending();
	}
	if (own_slot() >= 0 && !(mask & BIT(SIGALRM)) && __nonos_alarm_take()) {
		pending |= BIT(SIGALRM);
		deliver_pending();
	}
}

hidden void __nonos_enter(void)
{
	if (libc.can_do_threads && ++depth == 1) take();
}

hidden void __nonos_leave(void)
{
	if (!libc.can_do_threads) return;
	if (depth == 1) take();
	depth--;
}

/* Whether sig, sent here and let through, ends a wait: it is not ignored
 * and, in a call SA_RESTART restarts, not caught with that flag, as Linux
 * then runs the handler and goes on with the call. */
static int ends(int sig, int restarts)
{
	LOCK(sig_lock);
	struct k_sigaction a = actions[sig];
	UNLOCK(sig_lock);
	if (a.handler == SIG_IGN || (a.handler == SIG_DFL && ignored_by_default(sig))) return 0;
	return !restarts || a.handler == SIG_DFL || !(a.flags & SA_RESTART);
}

/* Whether the action of sig ends the process: the default of one that the
 * default does not ignore. */
hidden int __nonos_signal_fatal(int sig)
{
	LOCK(sig_lock);
	int fatal = actions[sig].handler == SIG_DFL && !ignored_by_default(sig);
	UNLOCK(sig_lock);
	return fatal;
}

static int ends_wait(int restarts)
{
	if (depth != 1 || own_slot() < 0) return 0;
	if (!(mask & BIT(SIGALRM)) && __nonos_alarm_expired() && ends(SIGALRM, restarts)) return 1;
	uint64_t due = __nonos_thread_sent(slot) & ~mask;
	for (int sig = 1; due; sig++, due >>= 1)
		if ((due & 1) && ends(sig, restarts)) return 1;
	return 0;
}

/* Whether a wait at the outermost entry should end with EINTR: a signal was
 * sent here that the mask lets through and that is not ignored. */
hidden int __nonos_signal_ends_wait(void) { return ends_wait(0); }

/* The same for a call SA_RESTART restarts: a read or write of a pipe. */
hidden int __nonos_signal_ends_call(void) { return ends_wait(1); }

/* The signals sent here and not taken, for sigpending, before the first
 * mask too. */
static uint64_t sent_here(void)
{
	int i = own_slot() >= 0 ? slot : __nonos_thread_slot(self_id());
	return i >= 0 ? __nonos_thread_sent(i) : 0;
}
