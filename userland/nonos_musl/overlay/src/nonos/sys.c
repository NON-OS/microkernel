/*
 * __nonos_syscall: every Linux-numbered request the code of musl makes, answered
 * from NONOS calls and services. Files, directories and the console are in
 * fd.c, sockets in sock.c. Every number not answered there or here returns
 * -ENOSYS, and the numbers that answer with a fixed refusal say why below.
 *
 * No NONOS meaning, refused:
 *   fork, vfork, clone without CLONE_VM, execve/execveat   ENOSYS (no fork, no exec in place)
 *   setuid/setgid and kin                                  EPERM  (no users to become)
 *   signal delivery to another thread or process,         ENOSYS (no signals reach a native process;
 *     sigsuspend, signalfd, timer_create                          a cancel to a thread, do_tkill below)
 *   ptrace, mount, chroot, pivot_root, reboot, init_module ENOSYS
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

/* Resource limits: see do_prlimit. */
static volatile int limits_lock[1];
static size_t mapped_bytes;
hidden unsigned long __nonos_limit(int);

#define ARCH_SET_FS 0x1002
#define ARCH_GET_FS 0x1003

hidden uint32_t __nonos_pid;
hidden volatile int *__nonos_clear_tid;
hidden _Noreturn void __nonos_exit_thread(int);

/* ------------------------------------------------------------ memory */

/* Ranges this library mapped PROT_NONE. The kernel maps those read-only and
 * nothing can have written them, so making one writable is exactly an unmap
 * and a fresh zeroed map at the same address. Nothing else can change its
 * protection: NONOS has no mprotect. */
#define NONE_MAX 256
static struct { uintptr_t base; size_t len; } none_ranges[NONE_MAX];
static volatile int none_lock[1];

static void none_add(uintptr_t b, size_t l)
{
	LOCK(none_lock);
	for (int i = 0; i < NONE_MAX; i++)
		if (!none_ranges[i].len) { none_ranges[i].base = b; none_ranges[i].len = l; break; }
	UNLOCK(none_lock);
}

/* Take [b, b+l) out of the recorded ranges; 1 if it was wholly inside one. */
static int none_take(uintptr_t b, size_t l)
{
	int found = 0;
	LOCK(none_lock);
	for (int i = 0; i < NONE_MAX; i++) {
		uintptr_t rb = none_ranges[i].base, re = rb + none_ranges[i].len;
		if (!none_ranges[i].len || b < rb || b + l > re) continue;
		none_ranges[i].len = b - rb;            /* the part below stays */
		if (!none_ranges[i].len) none_ranges[i].base = 0;
		if (b + l < re) {
			UNLOCK(none_lock);
			none_add(b + l, re - (b + l));      /* the part above stays */
			LOCK(none_lock);
		}
		found = 1;
		break;
	}
	UNLOCK(none_lock);
	return found;
}

static void none_forget(uintptr_t b, size_t l)
{
	LOCK(none_lock);
	for (int i = 0; i < NONE_MAX; i++) {
		uintptr_t rb = none_ranges[i].base;
		if (none_ranges[i].len && rb >= b && rb + none_ranges[i].len <= b + l)
			none_ranges[i].len = none_ranges[i].base = 0;
	}
	UNLOCK(none_lock);
}

static long do_mmap(uintptr_t addr, size_t len, int prot, int flags, int fd, long off)
{
	if (!len) return -EINVAL;
	/* MkMmap takes read, write and exec, and refuses any other bit in that
	 * argument (one it gives its own meaning, the guarded mapping, among
	 * them): the library refuses the rest itself, the same with or without
	 * that kernel. */
	if (prot & ~(PROT_READ | PROT_WRITE | PROT_EXEC)) return -EINVAL;
	if (!(flags & MAP_ANONYMOUS)) return -ENODEV;   /* nothing maps a file */
	if (off) return -EINVAL;
	(void)fd;
	if (!(flags & MAP_FIXED) && !(flags & MAP_FIXED_NOREPLACE)) addr = 0;
	len = (len + 4095) & ~(size_t)4095;
	unsigned long as = __nonos_limit(RLIMIT_AS), data = __nonos_limit(RLIMIT_DATA);
	unsigned long cap = as < data ? as : data;
	if (cap != RLIM_INFINITY && mapped_bytes + len > cap) return -ENOMEM;
	long r = __nonos_trap(MK_MMAP, addr, len, prot, flags, -1, 0);
	if (r < 0 && r > -4096) return r == -EINVAL && addr ? -EEXIST : r;
	LOCK(limits_lock);
	mapped_bytes += len;
	UNLOCK(limits_lock);
	if (prot == PROT_NONE) none_add(r, len);
	return r;
}

static long do_mprotect(uintptr_t addr, size_t len, int prot)
{
	if (addr & 4095) return -EINVAL;
	if (prot & ~(PROT_READ | PROT_WRITE | PROT_EXEC)) return -EINVAL;
	len = (len + 4095) & ~(size_t)4095;
	if (!len) return 0;
	if (prot == PROT_NONE) return none_take(addr, len) ? (none_add(addr, len), 0) : -ENOSYS;
	if (!none_take(addr, len)) return -ENOSYS;
	long r = __nonos_trap(MK_MUNMAP, addr, len, 0, 0, 0, 0);
	if (r < 0) { none_add(addr, len); return r; }
	r = __nonos_trap(MK_MMAP, addr, len, prot, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
	return r < 0 && r > -4096 ? r : 0;
}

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
		/* No per-process or per-thread CPU time is kept. */
		return -EINVAL;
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
	if (ts) { ts->tv_sec = 0; ts->tv_nsec = 1000000; }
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

/* A sleep is a cancellation point: it is taken in slices of at most this,
 * so a cancelled thread wakes within one. The host tests make it longer,
 * to tell a wait the cancel woke from one its slice ended. */
#ifndef CANCEL_SLICE_MS
#define CANCEL_SLICE_MS 20
#endif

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
		if (cancel_pending()) {
			/* What was left, as an interrupted nanosleep reports it. */
			if (rem && !(flags & TIMER_ABSTIME)) { rem->tv_sec = left / 1000; rem->tv_nsec = left % 1000 * 1000000; }
			return -EINTR;
		}
		__nonos_sleep_ms(left < CANCEL_SLICE_MS ? left : CANCEL_SLICE_MS);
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
static long futex_wake(volatile int *uaddr, int n)
{
	unsigned *slot = wake_slot(uaddr);
	__atomic_fetch_add(slot, 1, __ATOMIC_ACQ_REL);
	long r = __nonos_trap(MK_FUTEX_WAKE, (long)slot, 0, 0, 0, 0, 0);
	return r < 0 ? 0 : r < n ? r : n;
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

/* Sleep until a wake is counted in slot since seen was read from it: 0,
 * -ETIMEDOUT at deadline (a monotonic ms time; -1 for none), or -EINTR when
 * the thread is cancelled meanwhile and cancellable. */
static long futex_wait_until(unsigned *slot, unsigned seen, long deadline, int cancellable)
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
		/* Cancelled while waiting: end the wait, as Linux cancel signal
		 * does, so the cancellation point it is in acts on it. A wake
		 * counted meanwhile is not lost: every waiter on the slot saw it. */
		if (cancellable && cancel_pending()) { r = -EINTR; break; }
		if (__atomic_load_n(slot, __ATOMIC_ACQUIRE) != seen) { r = 0; break; }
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
		long r = futex_wait_until(slot, seen, deadline, 0);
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
	if (v & PI_WAITERS) futex_wake(uaddr, INT_MAX);
	return 0;
}

/* futex_wake (futex2): only 32-bit words, a mask that fits the word and is
 * not empty, an aligned word, as Linux checks them. Every waiter here waits
 * with all mask bits set (do_futex refuses another WAIT_BITSET mask), so a
 * non-empty mask wakes any of them. FUTEX2_NUMA is refused, as on a kernel
 * before NUMA futexes. */
#ifndef FUTEX2_SIZE_MASK
#define FUTEX2_SIZE_MASK 3
#define FUTEX2_SIZE_U32 2
#define FUTEX2_NUMA 4
#define FUTEX2_PRIVATE 128
#endif
static long futex2_wake(volatile int *uaddr, unsigned long mask, int nr, unsigned flags)
{
	if (flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) return -EINVAL;
	if ((flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (flags & FUTEX2_NUMA)) return -EINVAL;
	if (mask >> 32 || !mask || ((uintptr_t)uaddr & 3)) return -EINVAL;
	return nr <= 0 ? 0 : futex_wake(uaddr, nr);
}

static long do_futex(volatile int *uaddr, int op, int val, const struct timespec *to,
                     int *uaddr2, int val3)
{
	(void)uaddr2;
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
		return futex_wait_until(slot, seen, deadline, 1);
	}
	case FUTEX_WAKE:
	case FUTEX_WAKE_BITSET:
		if (val <= 0) return 0;
		return futex_wake(uaddr, val);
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
		return futex_wake(uaddr, INT_MAX);
	case FUTEX_LOCK_PI:
		return futex_lock_pi(uaddr, to);
	case FUTEX_UNLOCK_PI:
		return futex_unlock_pi(uaddr);
	default:
		/* FUTEX_WAKE_OP, FUTEX_WAIT_REQUEUE_PI and the like: unused by
		 * musl, and not made here. */
		return -ENOSYS;
	}
}

/* futex_wait (futex2): the futex2_wake checks, a value and mask that fit
 * the word, and an absolute time on CLOCK_MONOTONIC or CLOCK_REALTIME, in
 * Linux order; then the FUTEX_WAIT_BITSET wait above. A waiter here is woken
 * by any wake of its word, whatever its mask: a spurious return, which a
 * futex wait allows. */
static long futex2_wait(volatile int *uaddr, unsigned long val, unsigned long mask,
                        unsigned flags, const struct timespec *at, long clockid)
{
	if (flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) return -EINVAL;
	if ((flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (flags & FUTEX2_NUMA)) return -EINVAL;
	if (val >> 32 || mask >> 32) return -EINVAL;
	if (at && clockid != CLOCK_REALTIME && clockid != CLOCK_MONOTONIC) return -EINVAL;
	if (at && (at->tv_sec < 0 || at->tv_nsec < 0 || at->tv_nsec >= 1000000000)) return -EINVAL;
	if (!mask || ((uintptr_t)uaddr & 3)) return -EINVAL;
	int op = FUTEX_WAIT_BITSET | (at && clockid == CLOCK_REALTIME ? FUTEX_CLOCK_REALTIME : 0);
	return do_futex(uaddr, op, (int)val, at, 0, -1);
}

/* futex_requeue (futex2): two futex_waitv entries, the word and the one to
 * move waiters onto, each a 32-bit word with no reserved bits, and flags 0.
 * The value is compared as FUTEX_CMP_REQUEUE does, then every waiter on the
 * word is woken, as that op is made above; the count answered is at most
 * nr_wake + nr_requeue. */
struct nonos_waitv { uint64_t val, uaddr; uint32_t flags, reserved; };

static long futex2_requeue(const struct nonos_waitv *v, unsigned flags, int nr_wake, int nr_requeue)
{
	if (flags || !v) return -EINVAL;
	for (int i = 0; i < 2; i++) {
		if ((v[i].flags & ~(FUTEX2_SIZE_MASK | FUTEX2_NUMA | FUTEX2_PRIVATE)) || v[i].reserved) return -EINVAL;
		if ((v[i].flags & FUTEX2_SIZE_MASK) != FUTEX2_SIZE_U32 || (v[i].flags & FUTEX2_NUMA)) return -EINVAL;
		if (v[i].val >> 32 || (v[i].uaddr & 3)) return -EINVAL;
	}
	if (nr_wake < 0 || nr_requeue < 0) return -EINVAL;
	volatile int *word = (volatile int *)(uintptr_t)v[0].uaddr;
	if ((uint32_t)*word != (uint32_t)v[0].val) return -EAGAIN;
	long r = futex_wake(word, INT_MAX), most = (long)nr_wake + nr_requeue;
	return r < most ? r : most;
}

/* ------------------------------------------------------------ threads */

#define THREADS_MAX 1024
static struct { uint32_t tid, spawner; } threads[THREADS_MAX];
static volatile int threads_lock[1];

/* Called by __clone (clone.c) with every new thread and who started it. */
static int our_thread(uint32_t tid)
{
	int r = tid == __nonos_pid;
	LOCK(threads_lock);
	for (int i = 0; i < THREADS_MAX && !r; i++)
		if (threads[i].tid == tid) r = 1;
	UNLOCK(threads_lock);
	return r && __nonos_trap(MK_PID_ALIVE, tid, 0, 0, 0, 0, 0) == 1;
}

hidden void __nonos_thread_started(uint32_t tid, uint32_t spawner)
{
	LOCK(threads_lock);
	for (int i = 0; i < THREADS_MAX; i++)
		if (!threads[i].tid || __nonos_trap(MK_PID_ALIVE, threads[i].tid, 0, 0, 0, 0, 0) != 1) {
			threads[i].tid = tid;
			threads[i].spawner = spawner;
			break;
		}
	UNLOCK(threads_lock);
}

/* End the whole program. The kernel ends only the calling thread, and lets a
 * thread end only threads it started itself, so this ends every live thread
 * the calling thread started, then itself. A thread started by another
 * thread outlives exit() until the kernel can end a whole group. */
static _Noreturn void exit_group(int code)
{
	uint32_t self = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	LOCK(threads_lock);
	for (int i = 0; i < THREADS_MAX; i++)
		if (threads[i].tid && threads[i].spawner == self)
			__nonos_trap(MK_KILL, threads[i].tid, SIGKILL, 0, 0, 0, 0);
	UNLOCK(threads_lock);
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

/* tkill and tgkill. No signal reaches a thread on NONOS but one it raises
 * at itself, which sig.c delivers. Two that musl
 * threads send need none: 0, which asks whether the thread is there, and
 * SIGCANCEL, which pthread_cancel sends once it has set the thread cancel
 * flag. The flag is what cancels: the thread acts on it at its next
 * cancellation point. A futex wait it is blocked in is woken at once
 * (cancel_wake) and ends with EINTR, and a sleep ends within 20 ms
 * (do_futex, do_nanosleep). A wait inside the
 * library calls (a pipe read, poll) is not ended early: the thread
 * is cancelled at its next cancellation point after it. A thread that
 * never calls the library is also marked to be sent, at its next timer
 * tick, to cancel_async.c, which cancels it when its cancellation is
 * asynchronous. Any other signal is ENOSYS. A thread is the main thread of
 * this process or one started here. */
static int our_thread(uint32_t tid);
hidden long __nonos_cancel_async(uint32_t tid);

static long do_tkill(int tgid, int tid, int sig)
{
	if (tid <= 0 || sig < 0 || sig >= _NSIG) return -EINVAL;
	if (tgid != -1 && (uint32_t)tgid != __nonos_pid) return -ESRCH;
	if (!our_thread(tid)) return -ESRCH;
	if (sig == SIGCANCEL) cancel_wake((uint32_t)tid);
	/* A thread that never calls the library is reached at its next timer
	 * tick (cancel_async.c); a refusal leaves the cancel deferred. */
	if (sig == SIGCANCEL && (uint32_t)tid != (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0))
		(void)__nonos_cancel_async((uint32_t)tid);
	if (sig == 0 || sig == SIGCANCEL) return 0;
	if ((uint32_t)tid == (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0)) return __nonos_raise_self(sig);
	return -ENOSYS;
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

static long dispatch(long n, long a, long b, long c, long d, long e, long f)
{
	int handled;
	long r = __nonos_file_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;
	r = __nonos_sock_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;
	r = __nonos_poll_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;
	r = __nonos_timer_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;
	r = __nonos_epoll_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;
	r = __nonos_hint_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;
	r = __nonos_mem_syscall(n, a, b, c, d, e, f, &handled);
	if (handled) return r;

	switch (n) {
	case SYS_exit:        __nonos_exit_thread(a);
	case SYS_exit_group:  exit_group(a);
	case SYS_getpid:      return __nonos_pid;
	case SYS_gettid:      return __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	case SYS_getppid:     return 0;    /* no call names the parent */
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
	case SYS_mmap:        return do_mmap(a, b, c, d, e, f);
	case SYS_munmap:
		if (a & 4095) return -EINVAL;
		r = __nonos_trap(MK_MUNMAP, a, (b + 4095) & ~4095L, 0, 0, 0, 0);
		if (!r) {
			none_forget(a, b);
			LOCK(limits_lock);
			size_t l = (b + 4095) & ~4095L;
			mapped_bytes = mapped_bytes > l ? mapped_bytes - l : 0;
			UNLOCK(limits_lock);
		}
		return r;
	case SYS_mprotect:    return do_mprotect(a, b, c);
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
	case SYS_futex:       return do_futex((void *)a, b, c, (void *)d, (void *)e, f);
#ifdef SYS_futex_wake
	case SYS_futex_wake:  return futex2_wake((void *)a, b, c, d);
#endif
#ifdef SYS_futex_wait
	case SYS_futex_wait:  return futex2_wait((void *)a, b, c, d, (void *)e, f);
#endif
#ifdef SYS_futex_requeue
	case SYS_futex_requeue: return futex2_requeue((void *)a, b, c, d);
#endif
#ifdef SYS_futex_waitv
	/* Waiting on several words at once: a waiter here sleeps on one. */
	case SYS_futex_waitv: return -ENOSYS;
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
	case SYS_setfsuid: case SYS_setfsgid:
		return -EPERM;
	case SYS_getpgid: case SYS_getsid:
		return a == 0 || (uint32_t)a == __nonos_pid ? (long)__nonos_pid : -ESRCH;
	case SYS_setpgid: case SYS_setsid:
		return -EPERM;
	case SYS_prlimit64:   return do_prlimit(a, b, (void *)c, (void *)d);
	case SYS_getrlimit:   return do_prlimit(0, a, 0, (void *)b);
	case SYS_setrlimit:   return do_prlimit(0, a, (void *)b, 0);
	case SYS_getrusage:   memset((void *)b, 0, sizeof(struct rusage)); return 0;
	case SYS_sched_getaffinity: return do_sched_getaffinity(b, (void *)c);
	case SYS_getcpu:      if (a) *(unsigned *)a = 0; if (b) *(unsigned *)b = 0; return 0;
	case SYS_membarrier:  return -ENOSYS;
	case SYS_prctl:       return -EINVAL;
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
	return dispatch(n, a, b, c, d, e, f);
}
