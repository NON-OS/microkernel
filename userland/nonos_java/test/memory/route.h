/* Included first into nonosMemory_linux.cpp by memory.sh: its mprotect
 * goes to the call layer of the NONOS C library (__nonos_syscall of sys.c),
 * as musl sends it there on NONOS, and not to the C library of this host. */
#include <errno.h>
#include <stddef.h>
#include <sys/mman.h>
#include <sys/syscall.h>

extern "C" long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f);

static inline int nonos_mprotect(void *addr, size_t len, int prot)
{
	long r = __nonos_syscall(SYS_mprotect, (long)addr, (long)len, prot, 0, 0, 0);
	if (r < 0) {
		errno = (int)-r;
		return -1;
	}
	return 0;
}
#define mprotect nonos_mprotect
