/*
 * mlock, mlock2, munlock, mlockall and munlockall.
 *
 * NONOS never pages a process out: every page it maps stays in memory
 * until it is unmapped. A lock therefore changes nothing and is answered
 * once its arguments pass the checks Linux makes: a range that wraps past
 * the end of the address space, or flags Linux does not know, are refused
 * with EINVAL. The library keeps no map of what is mapped, so a range not
 * mapped is not refused with ENOMEM as Linux refuses it; locking it holds
 * nothing either way.
 *
 * The memory policy calls (get_mempolicy, set_mempolicy, mbind,
 * migrate_pages, move_pages) are ENOSYS, as on a Linux kernel built without
 * NUMA: NONOS knows no memory node. .NET reads any failure of get_mempolicy
 * as a machine without NUMA (src/coreclr/gc/unix/numasupport.cpp:60 of
 * .NET 10.0.16).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"

#ifndef MLOCK_ONFAULT
#define MLOCK_ONFAULT 1
#endif
#ifndef MCL_ONFAULT
#define MCL_ONFAULT 4
#endif

/* The range rounded out to whole pages, as Linux rounds it. */
static long range_ok(uintptr_t addr, size_t len)
{
	uintptr_t start = addr & ~(uintptr_t)4095;
	size_t span = len + (addr - start);
	if (span < len) return -EINVAL;
	size_t whole = (span + 4095) & ~(size_t)4095;
	if (whole < span || start + whole < start) return -EINVAL;
	return 0;
}

static long lockall(int flags)
{
	if (!flags || (flags & ~(MCL_CURRENT | MCL_FUTURE | MCL_ONFAULT)) || flags == MCL_ONFAULT)
		return -EINVAL;
	return 0;
}

/* memfd.c: memfd_create, a call on memory that the file store answers. */
hidden long __nonos_memfd_create(const char *name, unsigned flags);

hidden long __nonos_mem_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)d; (void)e; (void)f;
	*handled = 1;
	switch (n) {
	case SYS_mlock:
	case SYS_munlock:
		return range_ok(a, b);
#ifdef SYS_mlock2
	case SYS_mlock2:
		return c & ~MLOCK_ONFAULT ? -EINVAL : range_ok(a, b);
#endif
	case SYS_mlockall: return lockall(a);
	case SYS_munlockall: return 0;
	case SYS_memfd_create: return __nonos_memfd_create((const char *)a, (unsigned)b);
	case SYS_get_mempolicy:
	case SYS_set_mempolicy:
	case SYS_mbind:
	case SYS_migrate_pages:
	case SYS_move_pages:
		return -ENOSYS;
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
