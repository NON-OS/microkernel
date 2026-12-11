/*
 * Signals a thread raises at itself (overlay/src/nonos/sig.c): pending while
 * blocked and delivered once unblocked; the mask of a handler, SA_RESETHAND and
 * SA_SIGINFO; SA_ONSTACK on the alternate stack, reported as SS_ONSTACK and
 * not changeable there; ignore, a default that ignores, and a default that
 * ends the program as killed by the signal (128 + it).
 */
#include <errno.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <sys/wait.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define BIT(s) (1ULL << ((s) - 1))

struct k_sigaction { void *handler; unsigned long flags; void *restorer; unsigned mask[2]; };
long __nonos_sigaction(int, const struct k_sigaction *, struct k_sigaction *, size_t);
long __nonos_sigaltstack(const stack_t *, stack_t *);
long __nonos_sigprocmask(int, const uint64_t *, uint64_t *, size_t);
long __nonos_sigpending(uint64_t *, size_t);
long __nonos_raise_self(int);

/* sys.c end of the program, which this harness does not build. */
_Noreturn void __nonos_exit_group(int code)
{
	fflush(stdout);
	_exit(code);
}

static int runs, last_sig, last_code;
static uint64_t mask_inside;
static char alt_stack[1 << 17]; /* above the MINSIGSTKSZ of this host, which glibc reads at run time */
static int on_alt_stack, alt_reported, alt_change;

static void count(int sig)
{
	runs++;
	last_sig = sig;
	__nonos_sigprocmask(SIG_BLOCK, 0, &mask_inside, 8);
}

static void on_alt(int sig)
{
	/* The frame, not a local: ASan may keep locals on a stack of its own. */
	char *here = __builtin_frame_address(0);
	stack_t ss = { .ss_sp = alt_stack, .ss_size = sizeof alt_stack };
	(void)sig;
	on_alt_stack = here > alt_stack && here <= alt_stack + sizeof alt_stack;
	stack_t now;
	__nonos_sigaltstack(0, &now);
	alt_reported = now.ss_flags;
	alt_change = (int)__nonos_sigaltstack(&ss, 0);
}

static void with_info(int sig, siginfo_t *si, void *uc)
{
	(void)uc;
	runs++;
	last_sig = si->si_signo == sig ? sig : -1;
	last_code = si->si_code;
}

static void set(int sig, void *h, unsigned long flags, unsigned mask0)
{
	struct k_sigaction a = { h, flags, 0, { mask0, 0 } };
	__nonos_sigaction(sig, &a, 0, 8);
}

int sig_pending(void)
{
	uint64_t usr1 = BIT(SIGUSR1), p = 0;
	runs = 0;
	set(SIGUSR1, count, 0, 0);
	__nonos_sigprocmask(SIG_BLOCK, &usr1, 0, 8);
	CHECK(__nonos_raise_self(SIGUSR1) == 0, "raise failed");
	__nonos_sigpending(&p, 8);
	CHECK(runs == 0 && (p & usr1), "a blocked signal ran (%d) or was not pending (%llx)", runs, (unsigned long long)p);
	__nonos_sigprocmask(SIG_UNBLOCK, &usr1, 0, 8);
	__nonos_sigpending(&p, 8);
	CHECK(runs == 1 && last_sig == SIGUSR1 && !(p & usr1), "unblocking did not deliver it once: %d", runs);
	return 0;
}

#include "sig_tests_more.h"
