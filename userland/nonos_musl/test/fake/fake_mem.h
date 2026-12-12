/* The memory calls of the fake kernel (fake_mem.c). */
#ifndef FAKE_MEM_H
#define FAKE_MEM_H

#define FAKE_PAGES 64

/* MK_MMAP and MK_MUNMAP, as fake.c hands them over. */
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

#endif
