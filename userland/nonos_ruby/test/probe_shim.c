/*
 * The stand-in of the probe for src/nonos/sys.c (userland/nonos_musl), on a Linux
 * build machine: __nonos_syscall forwards to this host only the calls the
 * NONOS C library has a case for (answered.h, made by probe.sh from its
 * `case SYS_` lines) and names every other one as `unanswered N`, with
 * ENOSYS. Where the C library answers a call by itself, with no NONOS
 * service, the answer here is the same, and a refusal is named `refused N`:
 * no fork or exec, the memory calls (probe_memory.h), the signals
 * (signal_to), no clock but the wall, monotonic and CPU-time ones, and
 * the fixed answers of the files, sockets, users and processes
 * (probe_fixed.h). What the NONOS services
 * and descriptors answer (the store, the network, a pipe, fcntl, ioctl, a
 * socket option, a lock) is not modelled: those calls reach this host. The
 * names go to the file NONOS_PROBE_LOG names, when the environment has it,
 * else to stderr.
 */
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdint.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <time.h>
#include "answered.h"

static long raw(long n, long a, long b, long c, long d, long e, long f)
{
	register long r10 __asm__("r10") = d, r8 __asm__("r8") = e, r9 __asm__("r9") = f;
	long r;
	__asm__ volatile("syscall" : "=a"(r) : "a"(n), "D"(a), "S"(b), "d"(c), "r"(r10), "r"(r8), "r"(r9)
		: "rcx", "r11", "memory");
	return r;
}

extern char **__environ;

static long say(const char *what, long n, long err)
{
	char line[40], digits[20];
	int len = 0, d = 0;
	while (*what) line[len++] = *what++;
	do digits[d++] = '0' + n % 10; while (n /= 10);
	while (d) line[len++] = digits[--d];
	line[len++] = '\n';
	long fd = 2;
	for (char **e = __environ; e && *e; e++)
		if (!strncmp(*e, "NONOS_PROBE_LOG=", 16))
			fd = raw(SYS_open, (long)(*e + 16), O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644, 0, 0, 0);
	raw(SYS_write, fd, (long)line, len, 0, 0, 0);
	if (fd > 2) raw(SYS_close, fd, 0, 0, 0, 0, 0);
	return err;
}

#include "probe_memory.h"

#include "probe_fixed.h"

/* A signal (sys.c do_kill, do_tkill). kill: 0 asks whether a process is
 * there; there are no groups; any signal is raised at the process itself,
 * and only INT, TERM and KILL go to another one. tkill and tgkill: only a
 * signal a thread raises at itself is delivered; 0 asks whether the thread
 * is there, and 33 is the cancel signal of musl. */
static long signal_to(long n, long a, long b, long c, long d, long e, long f)
{
	int sig = n == SYS_tgkill ? c : b, to = n == SYS_tgkill ? b : a, ok;
	if (n == SYS_kill) {
		if (to <= 0) return sig ? say("refused ", n, -ENOSYS) : -EINVAL;
		ok = !sig || to == raw(SYS_getpid, 0, 0, 0, 0, 0, 0) || sig == SIGINT || sig == SIGTERM || sig == SIGKILL;
	} else {
		ok = !sig || sig == 33 || to == raw(SYS_gettid, 0, 0, 0, 0, 0, 0);
	}
	return ok ? raw(n, a, b, c, d, e, f) : say("refused ", n, -ENOSYS);
}

long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f)
{
	int fixed = 1;
	long r = fixed_answer(n, a, b, c, d, e, f, &fixed);
	if (fixed) return r;
	switch (n) {
	case SYS_mmap: case SYS_munmap: case SYS_mprotect: return memory(n, a, b, c, d, e, f);
	case SYS_kill: case SYS_tkill: case SYS_tgkill: return signal_to(n, a, b, c, d, e, f);
	case SYS_fork: case SYS_vfork: case SYS_clone: case SYS_clone3: case SYS_execve: case SYS_execveat:
	case SYS_mremap: case SYS_membarrier: case SYS_futex_waitv: case SYS_io_uring_setup:
		return say("refused ", n, -ENOSYS);
	case SYS_clock_gettime: case SYS_clock_getres:
		if (a != CLOCK_REALTIME && a != CLOCK_REALTIME_COARSE && a != CLOCK_MONOTONIC && a != CLOCK_BOOTTIME
		    && a != CLOCK_MONOTONIC_COARSE && a != CLOCK_MONOTONIC_RAW
		    && a != CLOCK_PROCESS_CPUTIME_ID && a != CLOCK_THREAD_CPUTIME_ID) return say("refused ", n, -EINVAL);
		break;
	case SYS_prctl: return -EINVAL;
	case SYS_brk: case SYS_madvise: return 0;
	}
	for (unsigned i = 0; i < sizeof answered / sizeof *answered; i++)
		if (answered[i] == n) return raw(n, a, b, c, d, e, f);
	return say("unanswered ", n, -ENOSYS);
}
