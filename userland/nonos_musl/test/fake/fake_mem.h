/* The memory calls of the fake kernel (fake_mem.c). */
#ifndef FAKE_MEM_H
#define FAKE_MEM_H

#define FAKE_PAGES 64

/* MK_MMAP, MK_MUNMAP and MK_MPROTECT, as fake.c hands them over. */
long fake_mem(long n, long a, long b, long c);

/* fake_arena_start: from here on both calls act on the arena, as the kernel
 * does on an address space. Each page keeps whether it is mapped, its
 * protection and how many fresh maps it took. */
struct fake_page { int mapped, prot, fresh; };
void fake_arena_start(void);
extern unsigned char *fake_arena;
/* A copy of page i, read under the lock of the fake. */
struct fake_page fake_page_at(long i);
/* MK_MUNMAP calls on the arena. */
long fake_unmaps(void);
/* The next fixed MK_MMAP answers ENOMEM, as with no frames left. */
void fake_map_fail_next(void);
/* Each MK_MUNMAP sleeps this long once it unmapped: the hole stays open. */
void fake_unmap_sleep_us(int usec);

/* MK_MPROTECT (fake_protect.c), on the pages of the arena under their lock. */
#include <pthread.h>
extern struct fake_page fake_pages[FAKE_PAGES];
extern pthread_mutex_t fake_mem_m;
long fake_protect(long a, long b, long c);
/* The MK_MPROTECT calls made, the last one asked, and the errno the next
 * one answers instead of acting. */
struct fake_protect_call { long addr, len, prot; };
long fake_protects(void);
struct fake_protect_call fake_protect_last(void);
void fake_protect_fail_next(int err);
/* The next one changes its first `pages` pages, then answers ENOMEM. */
void fake_protect_part_next(int pages);

#endif
