/*
 * The memory calls of the fake kernel. Until a test starts the arena,
 * MK_MMAP hands out a zeroed allocation of this host, as the fake always
 * did, and MK_MUNMAP is not answered. On the arena both act as
 * src/syscall/microkernel/memory/mmap.rs and munmap.rs do: write with
 * execute is EINVAL, a fixed range with any page mapped is EINVAL, one past
 * the arena EPERM, and a map gives zeroed pages. MK_MPROTECT is
 * fake_protect.c. An allocator-chosen map
 * takes the lowest free pages, so a hole another thread leaves open is the
 * first place it goes. An unmapped page is filled with 0xAA.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "fake.h"
#include "fake_mem.h"

#define PAGE 4096L

unsigned char *fake_arena;
static int on, fail_next, sleep_us;
static long unmaps;
struct fake_page fake_pages[FAKE_PAGES];
pthread_mutex_t fake_mem_m = PTHREAD_MUTEX_INITIALIZER;

void fake_arena_start(void)
{
	fake_arena = aligned_alloc(PAGE, FAKE_PAGES * PAGE);
	memset(fake_arena, 0xAA, FAKE_PAGES * PAGE);
	on = 1;
}

struct fake_page fake_page_at(long i)
{
	pthread_mutex_lock(&fake_mem_m);
	struct fake_page p = fake_pages[i];
	pthread_mutex_unlock(&fake_mem_m);
	return p;
}

long fake_unmaps(void) { return __atomic_load_n(&unmaps, __ATOMIC_SEQ_CST); }
void fake_map_fail_next(void) { __atomic_store_n(&fail_next, 1, __ATOMIC_SEQ_CST); }
void fake_unmap_sleep_us(int usec) { __atomic_store_n(&sleep_us, usec, __ATOMIC_SEQ_CST); }

static long first_free(long n)
{
	for (long i = 0; i + n <= FAKE_PAGES; i++) {
		long k = 0;
		while (k < n && !fake_pages[i + k].mapped) k++;
		if (k == n) return i;
	}
	return -1;
}

static long map(long a, long n, long prot)
{
	if ((prot & 2) && (prot & 4)) return -EINVAL;
	long at = a ? (a - (long)fake_arena) / PAGE : first_free(n);
	if (at < 0) return a ? -EPERM : -ENOMEM;
	if (at + n > FAKE_PAGES) return -EPERM;
	for (long i = at; i < at + n; i++)
		if (fake_pages[i].mapped) return -EINVAL;
	if (a && __atomic_exchange_n(&fail_next, 0, __ATOMIC_SEQ_CST)) return -ENOMEM;
	for (long i = at; i < at + n; i++) {
		fake_pages[i].mapped = 1;
		fake_pages[i].prot = (int)prot;
		fake_pages[i].fresh++;
	}
	memset(fake_arena + at * PAGE, 0, n * PAGE);
	return (long)fake_arena + at * PAGE;
}

static long unmap(long a, long n)
{
	long at = (a - (long)fake_arena) / PAGE;
	if (!a || a < (long)fake_arena || at + n > FAKE_PAGES) return -EINVAL;
	for (long i = at; i < at + n; i++) fake_pages[i].mapped = 0;
	memset(fake_arena + at * PAGE, 0xAA, n * PAGE);
	__atomic_fetch_add(&unmaps, 1, __ATOMIC_SEQ_CST);
	return 0;
}

long fake_mem(long n, long a, long b, long c)
{
	if (!on) {
		if (n != MK_MMAP) return -ENOSYS;
		void *p = aligned_alloc(PAGE, b);
		return p ? (long)memset(p, 0, b) : -ENOMEM;
	}
	if (n == MK_MPROTECT) return fake_protect(a, b, c);   /* fake_protect.c */
	if (!b || (a & (PAGE - 1))) return -EINVAL;
	pthread_mutex_lock(&fake_mem_m);
	long r = n == MK_MMAP ? map(a, (b + PAGE - 1) / PAGE, c) : unmap(a, (b + PAGE - 1) / PAGE);
	pthread_mutex_unlock(&fake_mem_m);
	int usec = __atomic_load_n(&sleep_us, __ATOMIC_SEQ_CST);
	if (n == MK_MUNMAP && usec) usleep(usec);
	return r;
}
