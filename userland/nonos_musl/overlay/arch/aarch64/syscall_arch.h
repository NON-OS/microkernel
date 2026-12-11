/*
 * NONOS: the code of musl asks for Linux-numbered system calls through these
 * inlines. On NONOS they are not traps: each goes to __nonos_syscall, which
 * answers it from NONOS calls and services, or with -ENOSYS where the call
 * has no NONOS meaning (src/nonos/sys.c lists which).
 */
#define __SYSCALL_LL_E(x) (x)
#define __SYSCALL_LL_O(x) (x)

hidden long __nonos_syscall(long, long, long, long, long, long, long);

static __inline long __syscall0(long n)
{
	return __nonos_syscall(n, 0, 0, 0, 0, 0, 0);
}

static __inline long __syscall1(long n, long a1)
{
	return __nonos_syscall(n, a1, 0, 0, 0, 0, 0);
}

static __inline long __syscall2(long n, long a1, long a2)
{
	return __nonos_syscall(n, a1, a2, 0, 0, 0, 0);
}

static __inline long __syscall3(long n, long a1, long a2, long a3)
{
	return __nonos_syscall(n, a1, a2, a3, 0, 0, 0);
}

static __inline long __syscall4(long n, long a1, long a2, long a3, long a4)
{
	return __nonos_syscall(n, a1, a2, a3, a4, 0, 0);
}

static __inline long __syscall5(long n, long a1, long a2, long a3, long a4, long a5)
{
	return __nonos_syscall(n, a1, a2, a3, a4, a5, 0);
}

static __inline long __syscall6(long n, long a1, long a2, long a3, long a4, long a5, long a6)
{
	return __nonos_syscall(n, a1, a2, a3, a4, a5, a6);
}

/* No VDSO_USEFUL: NONOS maps no vDSO, so clock_gettime goes through
 * __nonos_syscall like everything else. */

#define IPC_64 0
