/*
 * mprotect over MkMprotect (src/syscall/microkernel/memory/mprotect.rs),
 * which changes the protection of pages of the caller in place, their
 * contents kept, or refuses the whole range before any page changes. The
 * checks Linux makes before the kernel are made here in its order: an
 * unaligned address EINVAL, a length of 0 answers 0, a length that wraps
 * ENOMEM, a bit past read, write, execute and PROT_SEM EINVAL. PROT_SEM,
 * which Linux takes and ignores on x86_64 and arm64, is dropped before the
 * kernel sees the call. The kernel answers the rest: write with execute
 * EINVAL, a page outside user space or unmapped ENOMEM, execute gained,
 * write on a page that runs, the RELRO span, the clock page, a device
 * window or a surface EACCES.
 *
 * Under the map lock, so the table of ranges (map_table.c) changes with
 * the pages: a range the library mapped takes the new protection, marked
 * MAP_KEPT, since it holds what it held. ENOMEM may come after the kernel
 * changed the pages before one whose frame it found changed, so the range
 * is then marked MAP_KEPT as it stands. One exception keeps what NONOS did
 * before: execute on a range the library mapped PROT_NONE and no mprotect
 * changed is mapped afresh, zeroed, as MkMmap gives a new range execute,
 * where the kernel refuses execute gained. A range the library did not
 * map, the program image or a stack, goes to the kernel all the same.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <sys/mman.h>
#include "nonos.h"
#include "map_table.h"

#define RWX (PROT_READ | PROT_WRITE | PROT_EXEC)
#define PROT_SEM 0x8

hidden long __nonos_mprotect(uintptr_t addr, size_t len, int prot)
{
	if (addr & 4095) return -EINVAL;
	if (!len) return 0;
	size_t pages = (len + 4095) & ~(size_t)4095;
	if (!pages || addr + pages < addr) return -ENOMEM;
	if (prot & ~(RWX | PROT_SEM)) return -EINVAL;
	prot &= RWX;
	int old;
	uint64_t origin;
	long r;
	__nonos_map_take();
	if ((prot & PROT_EXEC) && __nonos_map_find(addr, pages, &old, &origin) && old == PROT_NONE)
		r = __nonos_map_remap(addr, pages, prot, origin);
	else if (!(r = __nonos_trap(MK_MPROTECT, addr, pages, prot, 0, 0, 0)))
		__nonos_map_reprot(addr, pages, prot);
	else if (r == -ENOMEM)
		__nonos_map_keep(addr, pages);
	__nonos_map_give();
	return r < 0 ? r : 0;
}
