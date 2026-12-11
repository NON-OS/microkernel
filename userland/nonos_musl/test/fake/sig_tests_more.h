/* the other cases of the sig_tests.c, included at its end for its helpers. */
#include <setjmp.h>

static jmp_buf out;
static void jump_out(int sig) { (void)sig; longjmp(out, 1); }

int sig_handler_mask(void)
{
	runs = 0;
	set(SIGUSR2, count, SA_RESETHAND, 1u << (SIGHUP - 1));
	CHECK(__nonos_raise_self(SIGUSR2) == 0 && runs == 1, "the handler did not run");
	CHECK((mask_inside & BIT(SIGUSR2)) && (mask_inside & BIT(SIGHUP)), "inside, the mask was %llx", (unsigned long long)mask_inside);
	struct k_sigaction now;
	__nonos_sigaction(SIGUSR2, 0, &now, 8);
	CHECK(now.handler == SIG_DFL, "SA_RESETHAND left the handler");
	uint64_t after;
	__nonos_sigprocmask(SIG_BLOCK, 0, &after, 8);
	CHECK(!(after & (BIT(SIGUSR2) | BIT(SIGHUP))), "the handler's mask stayed: %llx", (unsigned long long)after);
	runs = 0;
	set(SIGUSR2, with_info, SA_SIGINFO, 0);
	CHECK(__nonos_raise_self(SIGUSR2) == 0 && runs == 1 && last_sig == SIGUSR2 && last_code == SI_TKILL,
	      "SA_SIGINFO: %d runs, signal %d, code %d", runs, last_sig, last_code);
	return 0;
}

int sig_alt_stack(void)
{
	stack_t ss = { .ss_sp = alt_stack, .ss_size = sizeof alt_stack }, small = ss, now;
	small.ss_size = 512;
	CHECK(__nonos_sigaltstack(&small, 0) == -ENOMEM, "a small stack was taken");
	CHECK(__nonos_sigaltstack(&ss, 0) == 0, "the stack was refused");
	on_alt_stack = alt_reported = alt_change = 0;
	set(SIGUSR1, on_alt, SA_ONSTACK, 0);
	CHECK(__nonos_raise_self(SIGUSR1) == 0, "raise failed");
	CHECK(on_alt_stack, "the handler did not run on the alternate stack");
	CHECK(alt_reported == SS_ONSTACK && alt_change == -EPERM, "on it: flags %d, change %d", alt_reported, alt_change);
	__nonos_sigaltstack(0, &now);
	CHECK(now.ss_flags == 0 && now.ss_sp == alt_stack, "after: flags %d", now.ss_flags);
	set(SIGUSR1, jump_out, SA_ONSTACK | SA_NODEFER, 0);
	if (!setjmp(out)) __nonos_raise_self(SIGUSR1);
	__nonos_sigaltstack(0, &now);
	CHECK(now.ss_flags == 0, "left by longjmp, it still read as on the stack: %d", now.ss_flags);
	stack_t off = { .ss_flags = SS_DISABLE };
	CHECK(__nonos_sigaltstack(&off, 0) == 0, "disabling failed");
	set(SIGUSR1, on_alt, SA_ONSTACK, 0);
	on_alt_stack = 1;
	CHECK(__nonos_raise_self(SIGUSR1) == 0 && !on_alt_stack, "with none set, it still ran there");
	return 0;
}

static int exits_with(int sig)
{
	pid_t p = fork();
	if (p == 0) { __nonos_raise_self(sig); _exit(0); }
	int st = 0;
	waitpid(p, &st, 0);
	return WIFEXITED(st) ? WEXITSTATUS(st) : -1;
}

int sig_defaults(void)
{
	set(SIGUSR1, SIG_IGN, 0, 0);
	CHECK(__nonos_raise_self(SIGUSR1) == 0, "an ignored signal failed");
	set(SIGUSR1, SIG_DFL, 0, 0);
	CHECK(exits_with(SIGCHLD) == 0 && exits_with(SIGWINCH) == 0, "SIGCHLD's default did something");
	CHECK(exits_with(SIGUSR1) == 128 + SIGUSR1 && exits_with(SIGABRT) == 128 + SIGABRT, "the default did not end it as killed");
	CHECK(exits_with(SIGKILL) == 128 + SIGKILL, "SIGKILL did not end it");
	CHECK(__nonos_raise_self(0) == -EINVAL && __nonos_raise_self(_NSIG) == -EINVAL, "a signal out of range was taken");
	return 0;
}
