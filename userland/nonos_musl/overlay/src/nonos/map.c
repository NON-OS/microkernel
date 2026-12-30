/*
 * mmap and munmap of anonymous memory over MkMmap, which maps zeroed
 * frames only where nothing is mapped, and MkMunmap (src/syscall/
 * microkernel/memory/mmap.rs, munmap.rs). The library keeps the ranges it
 * mapped and their protection (map_table.c), and serves MAP_FIXED over a
 * range they cover, all from one MkMmap, with what Linux leaves: zeroed
 * pages of the new protection. The same protection, writable, is zeroed in
 * place; the same, not writable and never changed by mprotect, was mapped
 * zeroed and cannot have been written; another, or a range mprotect
 * changed (MAP_KEPT), is MkMunmap then MkMmap at that address. mprotect is
 * protect.c. mmap, munmap and mprotect hold the map lock (map_lock.c), so
 * no thread is handed a range between two calls through this library; one
 * touching it then faults, a MkMmap made straight is not held off. Another
 * live range is ENOMEM, NOREPLACE over one EEXIST, write with execute EINVAL
 * before anything is unmapped (userland/nonos_musl/README.md). A file is
 * map_file.c.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include "nonos.h"
#include "map_table.h"

#define RWX (PROT_READ | PROT_WRITE | PROT_EXEC)
#define WX(p) (((p) & PROT_WRITE) && ((p) & PROT_EXEC))
hidden unsigned long __nonos_limit(int);
hidden long __nonos_mmap_file(uintptr_t, size_t, int, int, int, long);

static size_t mapped_bytes;
static void uncount(size_t len) { mapped_bytes = mapped_bytes > len ? mapped_bytes - len : 0; }

/* map_table.h. The map lock is held. */
hidden long __nonos_map_remap(uintptr_t addr, size_t len, int prot, uint64_t origin)
{
	if (WX(prot)) return -EINVAL;
	long r = __nonos_trap(MK_MUNMAP, addr, len, 0, 0, 0, 0);
	if (r < 0) return r;
	__nonos_map_cut(addr, len);
	r = __nonos_trap(MK_MMAP, addr, len, prot, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
	if (r < 0 && r > -4096) return uncount(len), r;
	__nonos_map_add(addr, len, prot, origin);
	return addr;
}

static long replace(uintptr_t addr, size_t len, int prot)
{
	int old;
	uint64_t origin;   /* of the MkMmap range the kept ranges came from */
	if (!__nonos_map_find(addr, len, &old, &origin)) return -ENOMEM;
	if (prot != old) return __nonos_map_remap(addr, len, prot, origin);
	if (prot & PROT_WRITE) memset((void *)addr, 0, len);
	return addr;
}

static long fresh(uintptr_t addr, size_t len, int prot, int fixed)
{
	unsigned long as = __nonos_limit(RLIMIT_AS), data = __nonos_limit(RLIMIT_DATA);
	unsigned long cap = as < data ? as : data;
	if (cap != RLIM_INFINITY && mapped_bytes + len > cap) return -ENOMEM;
	long r = __nonos_trap(MK_MMAP, addr, len, prot, MAP_PRIVATE | MAP_ANONYMOUS | fixed, -1, 0);
	if (r < 0 && r > -4096) {
		if (r != -EINVAL || !addr || WX(prot)) return r;
		return fixed == MAP_FIXED ? -ENOMEM : -EEXIST;   /* a live range MkMmap left alone */
	}
	mapped_bytes += len;
	__nonos_map_cut(r, len);   /* MkMmap found it free: a range kept there is stale */
	__nonos_map_add(r, len, prot, 0);
	return r;
}

hidden long __nonos_mmap(uintptr_t addr, size_t len, int prot, int flags, int fd, long off)
{
	/* MkMmap gives its own meaning to bits past read, write and exec. */
	if (!len || (prot & ~RWX)) return -EINVAL;
	if (!(flags & MAP_ANONYMOUS)) return __nonos_mmap_file(addr, len, prot, flags, fd, off);
	if (off) return -EINVAL;
	int fixed = flags & MAP_FIXED_NOREPLACE ? MAP_FIXED_NOREPLACE : flags & MAP_FIXED;
	if (!fixed) addr = 0;
	if (addr & 4095) return -EINVAL;
	len = (len + 4095) & ~(size_t)4095;
	if (!len || addr + len < addr) return -ENOMEM;
	__nonos_map_take();
	long r = fixed == MAP_FIXED && __nonos_map_touches(addr, len) ? replace(addr, len, prot) : fresh(addr, len, prot, fixed);
	__nonos_map_give();
	return r;
}

hidden long __nonos_munmap(uintptr_t addr, size_t len)
{
	if (addr & 4095) return -EINVAL;
	len = (len + 4095) & ~(size_t)4095;
	__nonos_map_take();
	long r = __nonos_trap(MK_MUNMAP, addr, len, 0, 0, 0, 0);
	if (!r) __nonos_map_cut(addr, len), uncount(len);
	__nonos_map_give();
	return r;
}

/* map_table.h: room for the table of kept ranges, straight from MkMmap,
 * never itself kept. The map lock is held. */
hidden void *__nonos_map_room(size_t bytes)
{
	bytes = (bytes + 4095) & ~(size_t)4095;
	long r = __nonos_trap(MK_MMAP, 0, bytes, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
	return r < 0 && r > -4096 ? 0 : (void *)r;
}

hidden void __nonos_map_unroom(void *at, size_t bytes)
{
	__nonos_trap(MK_MUNMAP, (uintptr_t)at, (bytes + 4095) & ~(size_t)4095, 0, 0, 0, 0);
}

/* A detached thread about to unmap its own stack (__unmapself.s), which
 * bypasses munmap: its ranges are forgotten first, under the map lock,
 * which still locks once musl has stopped locking (map_lock.c). */
hidden void __nonos_map_forget(uintptr_t addr, size_t len)
{
	__nonos_map_take();
	__nonos_map_cut(addr, len);
	uncount(len);
	__nonos_map_give();
}
