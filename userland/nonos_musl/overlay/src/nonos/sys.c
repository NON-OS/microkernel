/*
 * __nonos_syscall: every Linux-numbered request the code of musl makes, answered
 * from NONOS calls and services. Files, directories and the console are in
 * fd.c, sockets in sock.c. Every number not answered there or here returns
 * -ENOSYS, and the numbers that answer with a fixed refusal say why below.
 *
 * No NONOS meaning, refused:
 *   fork, vfork, clone without CLONE_VM, execve/execveat   ENOSYS (no fork, no exec in place)
 *   setuid/setgid and kin, chroot                          EPERM  (no users to become, no root)
 *   signal delivery to another process, sigsuspend,        ENOSYS (no signals reach a native process;
 *     signalfd, timer_create                                      another thread, do_tkill below)
 *   ptrace, mount, pivot_root, reboot, init_module         ENOSYS
 *   SysV IPC, POSIX message queues                         ENOSYS
 * A signal a thread raises at itself (raise, abort, kill of this process,
 * tkill of this thread) the library delivers, as Linux would, with the
 * sigaction, mask and alternate stack it keeps (sig.c).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <signal.h>
#include <string.h>
#include <time.h>
#include <sched.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#include <sys/sysinfo.h>
#include "futex.h"
#ifndef FUTEX_WAKE_BITSET
#define FUTEX_WAKE_BITSET 10
#endif
#ifndef FUTEX_CMD_MASK
#define FUTEX_CMD_MASK (~(FUTEX_PRIVATE | FUTEX_CLOCK_REALTIME))
#endif
#include "lock.h"
#include "pthread_impl.h"
#include "nonos.h"
#include "spawn_nonos.h"
#include "fd.h"
#include "futex2.h"
#include "threads.h"

/* Resource limits: see do_prlimit. */
static volatile int limits_lock[1];
hidden unsigned long __nonos_limit(int);

#define ARCH_SET_FS 0x1002
#define ARCH_GET_FS 0x1003

hidden uint32_t __nonos_pid;
hidden volatile int *__nonos_clear_tid;
hidden _Noreturn void __nonos_exit_thread(int);
hidden void __nonos_end_if_exiting(void);

/* ------------------------------------------------------------ memory */

/* mmap, munmap and mprotect (map.c). */
hidden long __nonos_mmap(uintptr_t, size_t, int, int, int, long);
hidden long __nonos_munmap(uintptr_t, size_t);
hidden long __nonos_mprotect(uintptr_t, size_t, int);

/* ------------------------------------------------------------ time */

static long do_clock_gettime(clockid_t clk, struct timespec *ts)
{
	long ms;
	switch (clk) {
	case CLOCK_REALTIME:
	case CLOCK_REALTIME_COARSE:
		ms = __nonos_now_wall_ms();
		break;
	case CLOCK_MONOTONIC:
	case CLOCK_MONOTONIC_COARSE:
	case CLOCK_MONOTONIC_RAW:
	case CLOCK_BOOTTIME:
		ms = __nonos_now_mono_ms();
		break;
	default:
		return __nonos_cpu_clock(clk, ts);
	}
	ts->tv_sec = ms / 1000;
	ts->tv_nsec = (ms % 1000) * 1000000;
	return 0;
}

static long do_clock_getres(clockid_t clk, struct timespec *ts)
{
	struct timespec dummy;
	long r = do_clock_gettime(clk, &dummy);
	if (r) return r;
	if (ts) { ts->tv_sec = 0; ts->tv_nsec = __nonos_clock_res(clk); }
	return 0;
}

/* Whole milliseconds: anything shorter than one is one. */
static unsigned long ts_ms(const struct timespec *ts)
{
	unsigned long ms = ts->tv_sec * 1000UL + ts->tv_nsec / 1000000;
	if (ts->tv_nsec % 1000000) ms++;
	return ms;
}

/* Whether the calling thread has been cancelled (pthread_cancel set its
 * flag) and cancellation is not disabled: a wait it is in then ends with
 * EINTR, and the cancellation point of musl acts on the flag. Masked counts as
 * not disabled, as the cancel signal of Linux reads it: pthread_cond_wait masks
 * cancellation around its wait and acts on the ECANCELED that brings. */
static int cancel_pending(void)
{
	return __pthread_self()->cancel && __pthread_self()->canceldisable != PTHREAD_CANCEL_DISABLE;
}

static long do_nanosleep(clockid_t clk, int flags, const struct timespec *req, struct timespec *rem)
{
	if (!req || req->tv_nsec < 0 || req->tv_nsec >= 1000000000 || req->tv_sec < 0) return -EINVAL;
	if (clk != CLOCK_REALTIME && clk != CLOCK_MONOTONIC) return -ENOTSUP;
	unsigned long ms = ts_ms(req);
	if (flags & TIMER_ABSTIME) {
		long now = clk == CLOCK_MONOTONIC ? __nonos_now_mono_ms() : __nonos_now_wall_ms();
		ms = (long)ms > now ? ms - now : 0;
	}
	long end = __nonos_now_mono_ms() + ms;
	for (;;) {
		long left = end - __nonos_now_mono_ms();
		if (left <= 0) break;
		if (cancel_pending() || __nonos_signal_ends_wait()) {
			/* What was left, as an interrupted nanosleep reports it. */
			if (rem && !(flags & TIMER_ABSTIME)) { rem->tv_sec = left / 1000; rem->tv_nsec = left % 1000 * 1000000; }
			return -EINTR;
		}
		__nonos_sleep_ms(left < CANCEL_SLICE_MS ? left : CANCEL_SLICE_MS);
		__nonos_end_if_exiting();
	}
	if (rem) rem->tv_sec = rem->tv_nsec = 0;
	return 0;
}

/* ------------------------------------------------------------ futex */

/* set_robust_list and get_robust_list. The robust list of a thread names the
 * robust mutexes it holds, for whoever must mark them when it dies. musl
 * walks its own list as a thread exits (pthread_exit), and a NONOS thread
 * ends no other way short of the whole process: so no kernel walk is
 * needed, and the list is kept here only to be given back, as robust
 * mutexes need (musl asks get_robust_list before it allows one). */
#define ROBUST_SLOTS 256
struct robust_slot { uint32_t tid; void *head; };
static struct robust_slot robust[ROBUST_SLOTS];
static volatile int robust_lock[1];
#define ROBUST_HEAD_LEN (3 * sizeof(long))    /* struct robust_list_head */

static long robust_set(void *head, size_t len)
{
	if (len != ROBUST_HEAD_LEN) return -EINVAL;
	uint32_t me = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	int free_at = -1;
	LOCK(robust_lock);
	for (int i = 0; i < ROBUST_SLOTS; i++) {
		if (robust[i].tid == me) { robust[i].head = head; UNLOCK(robust_lock); return 0; }
		/* A slot of a thread that has ended can be taken again. */
		if (free_at < 0 && (!robust[i].tid || __nonos_trap(MK_PID_ALIVE, robust[i].tid, 0, 0, 0, 0, 0) != 1))
			free_at = i;
	}
	if (free_at < 0) { UNLOCK(robust_lock); return -ENOMEM; }
	robust[free_at].tid = me;
	robust[free_at].head = head;
	UNLOCK(robust_lock);
	return 0;
}

/* pid 0, or the id of the caller, is the calling thread, which may have
 * registered nothing yet (an empty head, as on Linux). Another thread is
 * known by what it registered here: one that registered nothing, or a
 * thread of another process, is ESRCH. */
static long robust_get(long pid, void **head, size_t *len)
{
	uint32_t me = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	uint32_t who = pid ? (uint32_t)pid : me;
	if (pid < 0) return -ESRCH;
	if (!head || !len) return -EFAULT;
	int found = 0;
	void *h = 0;
	LOCK(robust_lock);
	for (int i = 0; i < ROBUST_SLOTS; i++)
		if (robust[i].tid == who) { h = robust[i].head; found = 1; break; }
	UNLOCK(robust_lock);
	if (!found && who != me) return -ESRCH;
	*head = h;
	*len = ROBUST_HEAD_LEN;
	return 0;
}

/* The code of the exit() under way, -1 until one starts. The kernel lets a
 * thread end only the threads it started (exit_group), so an exit from a
 * thread that did not start the others, as the Erlang emulator makes from a
 * scheduler while its main thread sleeps in select, left them running.
 * Every wait here comes back at least once a slice and looks at this: a
 * thread that finds an exit under way ends the threads it started and
 * itself, with the same code. */
static long long exit_with = -1;
static _Noreturn void exit_group(int code);

hidden void __nonos_end_if_exiting(void)
{
	long long code = __atomic_load_n(&exit_with, __ATOMIC_ACQUIRE);
	if (code >= 0) exit_group((int)code);
}

/* Wakes per futex word, counted here. As on Linux, a FUTEX_WAIT that has
 * gone to sleep ends only when a FUTEX_WAKE names its word (or its time is
 * up): not because the word changed, and not because time passed. The
 * kernel wait returns every 20 ms and when its word changes, and cannot
 * say which, and a program may rely on a thread nobody wakes staying
 * asleep (a deadlocked thread left behind does, in libc-test, while its
 * mutex is made again at the same address). NONOS has no memory shared
 * between processes, so every wake of a word comes from this process,
 * through here or the exit of a thread (__nonos_exit_thread): each counts it in
 * the word slot and wakes the slot, and a waiter sleeps on the slot
 * count. Words that share a slot share a count, so a wake for one may end
 * a wait on another: a spurious return, which FUTEX_WAIT allows. */
#define WAKE_SLOTS 256
static unsigned wake_count[WAKE_SLOTS];

static unsigned *wake_slot(volatile int *uaddr)
{
	uintptr_t a = (uintptr_t)uaddr >> 2;
	return &wake_count[(a ^ (a >> 8) ^ (a >> 16)) % WAKE_SLOTS];
}

/* For __nonos_exit_thread: the slot it counts its clear-tid wake in, found
 * while its stack is still its own. */
hidden unsigned *__nonos_wake_slot(volatile int *uaddr)
{
	return wake_slot(uaddr);
}

/* Count a wake of the word of uaddr and wake whoever sleeps on its slot. */
hidden long __nonos_futex_wake(volatile int *uaddr, int n)
{
	unsigned *slot = wake_slot(uaddr);
	__atomic_fetch_add(slot, 1, __ATOMIC_SEQ_CST);
	long r = __nonos_trap(MK_FUTEX_WAKE, (long)slot, 0, 0, 0, 0, 0);
	r = (r < 0 ? 0 : r) + __nonos_waitv_woken(slot);
	return r < n ? r : n;
}

/* The slot each thread sleeps on in a cancellable wait, by thread id, so
 * the SIGCANCEL of pthread_cancel (do_tkill) wakes that wait at once rather
 * than at its next slice. Two threads whose ids share a key overwrite each
 * other, and a wake of the wrong slot is a spurious return, which a futex
 * wait allows: either way the slice still ends the wait. */
#define WAITING_KEYS 256
static struct { uint32_t tid; unsigned *slot; } waiting[WAITING_KEYS];

static void waiting_on(uint32_t tid, unsigned *slot)
{
	__atomic_store_n(&waiting[tid % WAITING_KEYS].tid, tid, __ATOMIC_RELEASE);
	__atomic_store_n(&waiting[tid % WAITING_KEYS].slot, slot, __ATOMIC_RELEASE);
}

/* Wake the wait thread tid is in, if it is in one. */
static void cancel_wake(uint32_t tid)
{
	unsigned *slot = __atomic_load_n(&waiting[tid % WAITING_KEYS].slot, __ATOMIC_ACQUIRE);
	if (!slot || __atomic_load_n(&waiting[tid % WAITING_KEYS].tid, __ATOMIC_ACQUIRE) != tid) return;
	__atomic_fetch_add(slot, 1, __ATOMIC_ACQ_REL);
	__nonos_trap(MK_FUTEX_WAKE, (long)slot, 0, 0, 0, 0, 0);
}

/* Wake the wait thread tid is in without counting a wake, so a wait the
 * signal should not end, and the others on the slot, sleep on (sig_taken.h). */
static void signal_wake(uint32_t tid)
{
	unsigned *slot = __atomic_load_n(&waiting[tid % WAITING_KEYS].slot, __ATOMIC_ACQUIRE);
	if (slot && __atomic_load_n(&waiting[tid % WAITING_KEYS].tid, __ATOMIC_ACQUIRE) == tid)
		__nonos_trap(MK_FUTEX_WAKE, (long)slot, 0, 0, 0, 0, 0);
}

/* Sleep until a wake is counted in slot since seen was read from it: 0,
 * -ETIMEDOUT at deadline (a monotonic ms time; -1 for none), or -EINTR when
 * the thread is cancelled meanwhile and cancellable, or, when cancellable is
 * 2, sent a signal that should end its wait (sig_taken.h). */
hidden long __nonos_futex_wait_until(unsigned *slot, unsigned seen, long deadline, int cancellable)
{
	uint32_t me = cancellable ? (uint32_t)__pthread_self()->tid : 0;
	if (me) waiting_on(me, slot);
	long r;
	for (;;) {
		long left = 0;
		if (deadline >= 0) {
			left = deadline - __nonos_now_mono_ms();
			if (left <= 0) { r = -ETIMEDOUT; break; }
			if (left > 60000) left = 60000;
		}
		/* A cancellable wait looks at the flag at least every slice. */
		if (cancellable && (!left || left > CANCEL_SLICE_MS)) left = CANCEL_SLICE_MS;
		__nonos_trap(MK_FUTEX_WAIT, (long)slot, seen, left, 0, 0, 0);
		__nonos_end_if_exiting();
		/* Cancelled while waiting: end the wait, as Linux cancel signal
		 * does, so the cancellation point it is in acts on it. A wake
		 * counted meanwhile is not lost: every waiter on the slot saw it.
		 * A signal ends it only when no wake was counted, as on Linux. */
		if (cancellable && cancel_pending()) { r = -EINTR; break; }
		if (__atomic_load_n(slot, __ATOMIC_ACQUIRE) != seen) { r = 0; break; }
		if (cancellable == 2 && __nonos_signal_ends_wait()) { r = -EINTR; break; }
	}
	if (me) waiting_on(me, 0);
	return r;
}


/* FUTEX_LOCK_PI and FUTEX_UNLOCK_PI on the word of Linux: the thread of the owner id
 * in the low 30 bits, FUTEX_WAITERS when someone waits, FUTEX_OWNER_DIED
 * once an owner ended holding it. The futex of the kernel has no PI operations,
 * so they are made here on the word, with what they promise of ownership:
 * a free word is taken, a held one waited on, one whose owner has ended is
 * taken with OWNER_DIED, a relock by the owner is EDEADLK, an unlock by
 * anyone else EPERM. NONOS has no thread priorities a process sees, so
 * there is no priority to lend the owner: the inheritance itself is the
 * part that is not there. The time of a lock is absolute, on CLOCK_REALTIME. */
#define PI_TID 0x3fffffff
#define PI_WAITERS 0x80000000u
#define PI_OWNER_DIED 0x40000000

static long futex_lock_pi(volatile int *uaddr, const struct timespec *at)
{
	uint32_t me = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	long deadline = -1;
	if (at) {
		if (at->tv_nsec < 0 || at->tv_nsec >= 1000000000) return -EINVAL;
		long ms = at->tv_sec * 1000 + at->tv_nsec / 1000000 - __nonos_now_wall_ms();
		deadline = __nonos_now_mono_ms() + (ms > 0 ? ms : 0);
	}
	unsigned *slot = wake_slot(uaddr);
	for (;;) {
		unsigned seen = __atomic_load_n(slot, __ATOMIC_ACQUIRE);
		int v = *uaddr;
		uint32_t own = v & PI_TID;
		if (!own) {
			if (a_cas(uaddr, v, (int)(me | (v & PI_OWNER_DIED) | (v & PI_WAITERS))) == v) return 0;
			continue;
		}
		if (own == me) return -EDEADLK;
		if (__nonos_trap(MK_PID_ALIVE, own, 0, 0, 0, 0, 0) != 1) {
			/* The owner ended holding it. */
			if (a_cas(uaddr, v, (int)(me | PI_OWNER_DIED | (v & PI_WAITERS))) == v) return 0;
			continue;
		}
		int want = (int)(v | PI_WAITERS);
		if (v != want && a_cas(uaddr, v, want) != v) continue;
		long r = __nonos_futex_wait_until(slot, seen, deadline, 0);
		if (r == -ETIMEDOUT) return r;
	}
}

static long futex_unlock_pi(volatile int *uaddr)
{
	uint32_t me = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	int v = *uaddr;
	if ((uint32_t)(v & PI_TID) != me) return -EPERM;
	/* Free, and every waiter tries for it again. */
	a_store(uaddr, 0);
	if (v & PI_WAITERS) __nonos_futex_wake(uaddr, INT_MAX);
	return 0;
}

hidden long __nonos_do_futex(volatile int *uaddr, int op, int val, const struct timespec *to,
                     int *uaddr2, int val3)
{
	switch (op & FUTEX_CMD_MASK) {
	case FUTEX_WAIT:
	case FUTEX_WAIT_BITSET: {
		if ((op & FUTEX_CMD_MASK) == FUTEX_WAIT_BITSET && val3 != -1) return -ENOSYS;
		unsigned *slot = wake_slot(uaddr);
		unsigned seen = __atomic_load_n(slot, __ATOMIC_ACQUIRE);
		if (*uaddr != val) return -EAGAIN;
		long deadline = -1;
		if (to) {
			long ms;
			if ((op & FUTEX_CMD_MASK) == FUTEX_WAIT_BITSET) {
				/* An absolute time on the clock the op names. */
				long now = (op & FUTEX_CLOCK_REALTIME) ? __nonos_now_wall_ms() : __nonos_now_mono_ms();
				long at = to->tv_sec * 1000 + to->tv_nsec / 1000000;
				if (at <= now) return -ETIMEDOUT;
				ms = at - now;
			} else {
				ms = ts_ms(to);
				if (!ms) return -ETIMEDOUT;
			}
			deadline = __nonos_now_mono_ms() + ms;
		}
		return __nonos_futex_wait_until(slot, seen, deadline, 2);
	}
	case FUTEX_WAKE:
	case FUTEX_WAKE_BITSET:
		if (val <= 0) return 0;
		return __nonos_futex_wake(uaddr, val);
	case FUTEX_REQUEUE:
	case FUTEX_CMP_REQUEUE:
		/* Wake val waiters and move up to val2 (passed where the time is)
		 * onto uaddr2. Waiters sleep on the wake count of their word here, which
		 * cannot be moved, so every waiter on the word is woken instead: a
		 * requeued waiter would be woken from uaddr2 later, and one woken
		 * now finds the word changed and waits again, as a spurious wake
		 * lets it. the condition variables of musl wake their waiters this way
		 * (unlock_requeue). */
		if ((op & FUTEX_CMD_MASK) == FUTEX_CMP_REQUEUE && *uaddr != val3) return -EAGAIN;
		if (val < 0 || (long)to < 0) return -EINVAL;
		return __nonos_futex_wake(uaddr, INT_MAX);
	case FUTEX_LOCK_PI:
		return futex_lock_pi(uaddr, to);
	case FUTEX_UNLOCK_PI:
		return futex_unlock_pi(uaddr);
	case FUTEX_WAKE_OP:
		return __nonos_futex_wake_op(uaddr, val, (int)(long)to, uaddr2, val3);
	default:   /* FUTEX_WAIT_REQUEUE_PI and the like: unused by musl */
		return -ENOSYS;
	}
}

/* ------------------------------------------------------------ threads */

/* End the whole program. The kernel ends only the calling thread, and lets a
 * thread end only threads it started itself, so this ends every live thread
 * the calling thread started, then itself, and leaves the code in exit_with
 * for each other thread to end itself and its own at its next slice. The
 * first exit names the code, as the first exit_group does on Linux. */
static _Noreturn void exit_group(int code)
{
	long long none = -1;
	__atomic_compare_exchange_n(&exit_with, &none, (long long)(unsigned)code, 0,
	                            __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
	code = (int)__atomic_load_n(&exit_with, __ATOMIC_ACQUIRE);
	__nonos_thread_end_started(__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0));
	__nonos_thread_ended();
	for (;;) __nonos_trap(MK_EXIT, code, 0, 0, 0, 0, 0);
}

/* The end of a program a signal default action ends (sig.c). */
hidden _Noreturn void __nonos_exit_group(int code)
{
	exit_group(code);
}

/* ------------------------------------------------------------ signals */

struct k_sigaction;
hidden long __nonos_sigaction(int, const struct k_sigaction *, struct k_sigaction *, size_t);
hidden long __nonos_sigaltstack(const stack_t *, stack_t *);
hidden long __nonos_sigprocmask(int, const uint64_t *, uint64_t *, size_t);
hidden long __nonos_sigpending(uint64_t *, size_t);
hidden long __nonos_raise_self(int);

/* ------------------------------------------------------------ processes */

static long do_wait4(int pid, int *status, int options, void *ru)
{
	if (pid <= 0) return -ECHILD;   /* waiting is by pid; there are no groups */
	for (;;) {
		/* A child whose output is copied or dropped here (spawn.c) is
		 * waited for in slices, its output moved between them, so it never
		 * stalls on a full queue while its parent waits. */
		int pumped = __nonos_spawn_pump(pid);
		/* MkWait answers the exit code of the child, ETIMEDOUT when the time is
		 * up, ECHILD for a pid that is not the child of this thread. A death by
		 * signal is reported as 128 + the signal (MkKill teardown). */
		long r = __nonos_trap(MK_WAIT, pid, (options & WNOHANG) ? 0 : pumped ? 20 : 60000, 0, 0, 0, 0);
		__nonos_end_if_exiting();
		if (r == -ETIMEDOUT) {
			if (options & WNOHANG) return 0;
			continue;
		}
		if (r == -ECHILD || r == -EINVAL) return -ECHILD;
		__nonos_spawn_reaped(pid);
		int code = (int)r;
		if (status) {
			if (code > 128 && code < 128 + _NSIG) *status = code - 128;
			else *status = (code & 0xff) << 8;
		}
		if (ru) memset(ru, 0, sizeof(struct rusage));
		return pid;
	}
}

static long do_kill(int pid, int sig)
{
	if (sig == 0) {
		if (pid <= 0) return -EINVAL;
		return __nonos_trap(MK_PID_ALIVE, pid, 0, 0, 0, 0, 0) == 1 ? 0 : -ESRCH;
	}
	if (pid <= 0) return -ENOSYS;          /* no process groups */
	if ((uint32_t)pid == __nonos_pid) return __nonos_raise_self(sig);   /* sig.c */
	if (sig != SIGINT && sig != SIGTERM && sig != SIGKILL) return -ENOSYS;
	long r = __nonos_trap(MK_KILL, pid, sig, 0, 0, 0, 0);
	return r == -EINVAL ? -ESRCH : r;
}

/* tkill and tgkill, to the main thread of this process or one started here.
 * 0 asks whether the thread is there. SIGCANCEL needs no delivery: the flag
 * pthread_cancel set is what cancels, at the next cancellation point; a futex
 * wait or sleep the thread is in ends at once (cancel_wake) with EINTR, and a
 * thread that never calls the library is reached at its next timer tick
 * (cancel_async.c). A signal a thread raises at itself sig.c delivers. Any
 * other is left with the target, which takes it as its outermost library
 * entry returns, and a futex wait or sleep at that entry ends with EINTR
 * (adr/0007-thread-signals.md). One whose action ends the process goes to
 * the main thread, the one whose exit ends the threads it started. SIGKILL
 * of one thread and the signals musl keeps have no NONOS meaning; SIGSTOP
 * stops no thread. */
hidden long __nonos_cancel_async(uint32_t tid);

static long do_tkill(int tgid, int tid, int sig)
{
	if (tid <= 0 || sig < 0 || sig >= _NSIG) return -EINVAL;
	if (tgid != -1 && (uint32_t)tgid != __nonos_pid) return -ESRCH;
	uint32_t self = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	if ((uint32_t)tid != self && (sig == 0 || sig == SIGCANCEL) && __nonos_thread_slot(tid) < 0) return -ESRCH;
	if (sig == SIGCANCEL) cancel_wake((uint32_t)tid);
	/* A refusal leaves the cancel deferred to the next cancellation point. */
	if (sig == SIGCANCEL && (uint32_t)tid != self) (void)__nonos_cancel_async((uint32_t)tid);
	if (sig == 0 || sig == SIGCANCEL) return 0;
	if ((uint32_t)tid == self) return __nonos_raise_self(sig);
	if ((sig >= 32 && sig < RT_FIRST) || sig == SIGKILL) return -ENOSYS;
	if (sig == SIGSTOP) return -EPERM;
	if (__nonos_thread_slot(tid) < 0) return -ESRCH;
	if (__nonos_signal_fatal(sig)) tid = __nonos_pid;
	if ((uint32_t)tid == self) return __nonos_raise_self(sig);
	long r = __nonos_thread_send(tid, sig);
	if (!r) signal_wake((uint32_t)tid);
	return r;
}

static long do_uname(struct utsname *u)
{
	memset(u, 0, sizeof *u);
	strcpy(u->sysname, "NONOS");
	strcpy(u->nodename, "nonos");
	strcpy(u->release, "0.9");
	strcpy(u->version, "nonos-sys-v1");
#if defined(__aarch64__)
	strcpy(u->machine, "aarch64");
#else
	strcpy(u->machine, "x86_64");
#endif
	return 0;
}

/*
 * Resource limits. Enforced: RLIMIT_NOFILE (the descriptor table, fd.c),
 * RLIMIT_AS and RLIMIT_DATA (bytes this library has mapped), RLIMIT_FSIZE
 * (file writes, fd.c). Refused: RLIMIT_CPU, since no CPU time is kept to
 * hold a process to. The rest name resources a NONOS process cannot use
 * (core files, signals, fork, locks, message queues, priorities, locked
 * memory) or that Linux itself ignores (RSS), so any value is true of them
 * and is kept for getrlimit. Lowering a hard limit is final, as on Linux for
 * an unprivileged process: there is no privilege to raise it again.
 */
static struct rlimit limits[RLIM_NLIMITS];

static void limits_init(void)
{
	static int done;
	if (done) return;
	for (int i = 0; i < RLIM_NLIMITS; i++) limits[i].rlim_cur = limits[i].rlim_max = RLIM_INFINITY;
	limits[RLIMIT_NOFILE].rlim_cur = limits[RLIMIT_NOFILE].rlim_max = NONOS_FD_MAX;
	limits[RLIMIT_STACK].rlim_cur = limits[RLIMIT_STACK].rlim_max = 2 << 20;   /* the kernel user stack */
	limits[RLIMIT_CORE].rlim_cur = limits[RLIMIT_CORE].rlim_max = 0;
	done = 1;
}

hidden unsigned long __nonos_limit(int res)
{
	unsigned long v;
	LOCK(limits_lock);
	limits_init();
	v = limits[res].rlim_cur;
	UNLOCK(limits_lock);
	return v;
}

static long do_prlimit(int pid, int res, const struct rlimit *nw, struct rlimit *old)
{
	if (pid && (uint32_t)pid != __nonos_pid) return -EPERM;
	if (res < 0 || res >= RLIM_NLIMITS) return -EINVAL;
	LOCK(limits_lock);
	limits_init();
	if (old) *old = limits[res];
	if (nw) {
		long err = 0;
		if (nw->rlim_cur > nw->rlim_max) err = -EINVAL;
		else if (nw->rlim_max > limits[res].rlim_max) err = -EPERM;
		else if (res == RLIMIT_CPU && nw->rlim_cur != RLIM_INFINITY) err = -EINVAL;
		else if (res == RLIMIT_NOFILE && nw->rlim_max > NONOS_FD_MAX) err = -EPERM;
		if (!err) limits[res] = *nw;
		UNLOCK(limits_lock);
		return err;
	}
	UNLOCK(limits_lock);
	return 0;
}

static long do_sched_getaffinity(size_t size, unsigned char *set)
{
	uint64_t buf[128];
	long r = __nonos_trap(MK_PROC_STAT, (long)buf, 1, 0, 0, 0, 0);
	unsigned cpus = 1;
	if (r >= 0 && (buf[1] >> 32) >= 4 && buf[16] >= 1 && buf[16] <= 256) cpus = buf[16];
	if (size < (cpus + 7) / 8) return -EINVAL;
	memset(set, 0, size);
	for (unsigned i = 0; i < cpus; i++) set[i / 8] |= 1 << (i % 8);
	return size < 128 ? size : 128;
}

/* ------------------------------------------------------------ dispatch */

/* The files that answer calls of their own, asked in this order. */
static long (*const routes[])(long, long, long, long, long, long, long, int *) = {
	__nonos_file_syscall, __nonos_vec_syscall, __nonos_sock_syscall, __nonos_poll_syscall, __nonos_timer_syscall,
	__nonos_epoll_syscall, __nonos_event_syscall, __nonos_hint_syscall, __nonos_mem_syscall, __nonos_itimer_syscall,
	__nonos_prio_syscall,
};

static long dispatch(long n, long a, long b, long c, long d, long e, long f)
{
	long r;
	for (size_t i = 0; i < sizeof routes / sizeof *routes; i++) {
		int handled;
		r = routes[i](n, a, b, c, d, e, f, &handled);
		if (handled) return r;
	}
	switch (n) {
	case SYS_exit:        __nonos_exit_thread(a);
	case SYS_exit_group:  exit_group(a);
	case SYS_getpid:      return __nonos_pid;
	case SYS_gettid:      return __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	case SYS_getppid:     return __nonos_getppid();
	case SYS_set_tid_address:
		__nonos_clear_tid = (volatile int *)a;
		return __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	case SYS_set_robust_list: return robust_set((void *)a, b);
	case SYS_get_robust_list: return robust_get(a, (void **)b, (size_t *)c);
#ifdef SYS_arch_prctl
	case SYS_arch_prctl:
		if (a == ARCH_SET_FS) return __nonos_trap(MK_SET_TLS, b, 0, 0, 0, 0, 0);
		return -EINVAL;
#endif
	case SYS_mmap:        return __nonos_mmap(a, b, c, d, e, f);
	case SYS_munmap:      return __nonos_munmap(a, b);
	case SYS_mprotect:    return __nonos_mprotect(a, b, c);
	case SYS_madvise:     return 0;    /* advice; a kernel may ignore it */
	case SYS_mremap:      return -ENOSYS;   /* the realloc of musl falls back to copying */
	case SYS_brk:         return 0;    /* no break: malloc maps instead */
	case SYS_clock_gettime: return do_clock_gettime(a, (void *)b);
	case SYS_clock_getres:  return do_clock_getres(a, (void *)b);
	case SYS_gettimeofday: {
		struct timespec ts;
		struct { long s, us; } *tv = (void *)a;
		do_clock_gettime(CLOCK_REALTIME, &ts);
		if (tv) { tv->s = ts.tv_sec; tv->us = ts.tv_nsec / 1000; }
		return 0;
	}
#ifdef SYS_time
	case SYS_time: {
		long t = __nonos_now_wall_ms() / 1000;
		if (a) *(long *)a = t;
		return t;
	}
#endif
	case SYS_nanosleep:       return do_nanosleep(CLOCK_MONOTONIC, 0, (void *)a, (void *)b);
	case SYS_clock_nanosleep: return do_nanosleep(a, b, (void *)c, (void *)d);
	case SYS_sched_yield: __nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0); return 0;
	case SYS_getrandom: {
		size_t done = 0;
		while (done < (size_t)b) {
			size_t k = (size_t)b - done > 4096 ? 4096 : (size_t)b - done;
			long g = __nonos_trap(CRYPTO_RANDOM, a + done, k, 0, 0, 0, 0);
			if (g < 0) return done ? (long)done : g;
			done += k;
		}
		return done;
	}
	case SYS_futex:       return __nonos_do_futex((void *)a, b, c, (void *)d, (void *)e, f);
#ifdef SYS_futex_wake
	case SYS_futex_wake:  return __nonos_futex2_wake((void *)a, b, c, d);
#endif
#ifdef SYS_futex_wait
	case SYS_futex_wait:  return __nonos_futex2_wait((void *)a, b, c, d, (void *)e, f);
#endif
#ifdef SYS_futex_requeue
	case SYS_futex_requeue: return __nonos_futex2_requeue((void *)a, b, c, d);
#endif
#ifdef SYS_futex_waitv
	case SYS_futex_waitv: return __nonos_futex_waitv((void *)a, b, c, (void *)d, e);
#endif
#ifdef SYS_io_uring_setup
	/* As a kernel built without io_uring: callers fall back to plain calls. */
	case SYS_io_uring_setup: return -ENOSYS;
#endif
	case SYS_sysinfo:     return __nonos_sysinfo((void *)a);
	case SYS_rt_sigaction:   return __nonos_sigaction(a, (void *)b, (void *)c, d);
	case SYS_rt_sigprocmask: return __nonos_sigprocmask(a, (void *)b, (void *)c, d);
	case SYS_sigaltstack:    return __nonos_sigaltstack((const stack_t *)a, (stack_t *)b);
	case SYS_rt_sigpending:  return __nonos_sigpending((uint64_t *)a, b);
	case SYS_wait4:       return do_wait4(a, (void *)b, c, (void *)d);
	case SYS_kill:        return do_kill(a, b);
	case SYS_tkill:       return do_tkill(-1, a, b);
	case SYS_tgkill:      return do_tkill(a, b, c);
	case SYS_uname:       return do_uname((void *)a);
	case SYS_getuid: case SYS_geteuid: return 1000;
	case SYS_getgid: case SYS_getegid: return 1000;
	case SYS_getresuid: case SYS_getresgid:
		*(unsigned *)a = *(unsigned *)b = *(unsigned *)c = 1000;
		return 0;
	case SYS_getgroups:   return 0;
	case SYS_setuid: case SYS_setgid: case SYS_setreuid: case SYS_setregid:
	case SYS_setresuid: case SYS_setresgid: case SYS_setgroups:
	case SYS_setfsuid: case SYS_setfsgid: case SYS_chroot:
		return -EPERM;
	case SYS_getpgid: case SYS_getsid:
		return a == 0 || (uint32_t)a == __nonos_pid ? (long)__nonos_pid : -ESRCH;
	case SYS_setpgid: case SYS_setsid:
		return -EPERM;
	case SYS_prlimit64:   return do_prlimit(a, b, (void *)c, (void *)d);
	case SYS_getrlimit:   return do_prlimit(0, a, 0, (void *)b);
	case SYS_setrlimit:   return do_prlimit(0, a, (void *)b, 0);
	case SYS_getrusage:   return __nonos_getrusage(a, (void *)b);
	case SYS_times:       return __nonos_times((void *)a);
	case SYS_sched_getaffinity: return do_sched_getaffinity(b, (void *)c);
	case SYS_getcpu:      if (a) *(unsigned *)a = 0; if (b) *(unsigned *)b = 0; return 0;
	case SYS_membarrier:  return -ENOSYS;   /* QUERY too, as without CONFIG_MEMBARRIER (.NET: gcenv.unix.cpp:161) */
	case SYS_prctl:       return __nonos_prctl(a, b);
#ifdef SYS_fork
	case SYS_fork: case SYS_vfork:
#endif
	case SYS_clone: case SYS_clone3:
	case SYS_execve: case SYS_execveat:
		return -ENOSYS;
	default:
		return -ENOSYS;
	}
}

/*
 * The entry point. The library is built with the stack protector, whose
 * canary is read through the thread pointer, and musl makes its first calls
 * (set_tid_address, arch_prctl) before the thread pointer exists. Those are
 * answered here, in a function that carries no canary and touches no array;
 * everything else goes through dispatch, which does.
 */
__attribute__((no_stack_protector))
hidden long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f)
{
	if (n == SYS_set_tid_address) {
		__nonos_clear_tid = (volatile int *)a;
		return __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	}
#ifdef SYS_arch_prctl
	if (n == SYS_arch_prctl) {
		if (a == ARCH_SET_FS) return __nonos_trap(MK_SET_TLS, b, 0, 0, 0, 0, 0);
		return -EINVAL;
	}
#endif
	__nonos_enter();
	long r = dispatch(n, a, b, c, d, e, f);
	__nonos_leave();
	return r;
}
