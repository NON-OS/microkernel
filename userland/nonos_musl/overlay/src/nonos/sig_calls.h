/*
 * the calls of sig.c, included at its end for its state: sigaction, sigaltstack,
 * a signal raised at this thread, the mask and what is pending. A call that
 * moves the mask or raises a signal delivers what its change lets through
 * before it returns, as Linux does on the way back from the system call.
 */

hidden long __nonos_sigaction(int sig, const struct k_sigaction *act, struct k_sigaction *old, size_t sz)
{
	if (sig < 1 || sig >= _NSIG || sz != 8) return -EINVAL;
	if (act && (sig == SIGKILL || sig == SIGSTOP)) return -EINVAL;
	LOCK(sig_lock);
	if (old) *old = actions[sig];
	if (act) actions[sig] = *act;
	UNLOCK(sig_lock);
	return 0;
}

/* Checked as Linux checks it, kept per thread; SS_ONSTACK while a handler
 * runs on it, which may not change it then (EPERM). */
hidden long __nonos_sigaltstack(const stack_t *ss, stack_t *old)
{
	if (old) { *old = alt; if (on_alt()) old->ss_flags = SS_ONSTACK; }
	if (!ss) return 0;
	if (ss->ss_flags & ~SS_DISABLE) return -EINVAL;
	if (on_alt()) return -EPERM;
	if (ss->ss_flags & SS_DISABLE) { alt = (stack_t){ .ss_flags = SS_DISABLE }; return 0; }
	if (ss->ss_size < MINSIGSTKSZ) return -ENOMEM;
	alt = *ss;
	alt.ss_flags = 0;
	return 0;
}

hidden long __nonos_raise_self(int sig)
{
	if (sig < 1 || sig >= _NSIG) return -EINVAL;
	if (sig == SIGKILL) __nonos_exit_group(128 + SIGKILL);
	if (sig >= RT_FIRST && rt_raise(sig)) return -EAGAIN;
	pending |= BIT(sig);
	deliver_pending();
	return 0;
}

hidden long __nonos_sigprocmask(int how, const uint64_t *set, uint64_t *old, size_t sz)
{
	if (sz != 8) return -EINVAL;
	if (old) *old = mask;
	if (set) {
		switch (how) {
		case SIG_BLOCK: mask |= *set; break;
		case SIG_UNBLOCK: mask &= ~*set; break;
		case SIG_SETMASK: mask = *set; break;
		default: return -EINVAL;
		}
		mask &= ~UNBLOCKABLE;
		masked = 1;
		deliver_pending();
	}
	return 0;
}

hidden long __nonos_sigpending(uint64_t *set, size_t sz)
{
	if (sz != 8) return -EINVAL;
	*set = pending | sent_here();
	return 0;
}
