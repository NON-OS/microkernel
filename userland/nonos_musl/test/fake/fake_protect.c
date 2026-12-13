/*
 * MK_MPROTECT of the fake kernel, as src/syscall/microkernel/memory/
 * mprotect.rs answers it on the arena (fake_mem.c): a bit past read,
 * write and execute, or write with execute, EINVAL, then each page in
 * address order, unmapped ENOMEM, execute gained or write on a page that
 * runs EACCES; refused, no page changes; taken,
 * every page has the new protection and keeps its bytes. A call told to
 * stop part way changes its first pages and answers ENOMEM, as the kernel
 * does at a page whose frame changed after it was judged. An address
 * outside the arena stands for a page of the program image: the call is
 * recorded and answered 0, as the kernel answers for its own pages.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sys/mman.h>
#include "fake.h"
#include "fake_mem.h"

#define PAGE 4096L

static long calls;
static int fail_next, part_next;
static struct fake_protect_call last;

long fake_protects(void) { return __atomic_load_n(&calls, __ATOMIC_SEQ_CST); }
void fake_protect_fail_next(int err) { __atomic_store_n(&fail_next, err, __ATOMIC_SEQ_CST); }
void fake_protect_part_next(int pages) { __atomic_store_n(&part_next, pages, __ATOMIC_SEQ_CST); }

struct fake_protect_call fake_protect_last(void)
{
	pthread_mutex_lock(&fake_mem_m);
	struct fake_protect_call c = last;
	pthread_mutex_unlock(&fake_mem_m);
	return c;
}

/* The answer for pages [at, at + n) of the arena, the lock held. */
static long judge(long at, long n, long prot)
{
	if ((prot & ~7L) || ((prot & PROT_WRITE) && (prot & PROT_EXEC))) return -EINVAL;
	for (long i = at; i < at + n; i++) {
		if (i < 0 || i >= FAKE_PAGES || !fake_pages[i].mapped) return -ENOMEM;
		int now = fake_pages[i].prot;
		if ((prot & PROT_EXEC) && !(now & PROT_EXEC)) return -EACCES;
		if ((prot & PROT_WRITE) && (now & PROT_EXEC)) return -EACCES;
	}
	return 0;
}

long fake_protect(long a, long b, long c)
{
	pthread_mutex_lock(&fake_mem_m);
	__atomic_fetch_add(&calls, 1, __ATOMIC_SEQ_CST);
	last = (struct fake_protect_call){ a, b, c };
	long r = -__atomic_exchange_n(&fail_next, 0, __ATOMIC_SEQ_CST);
	long base = (long)fake_arena, n = (b + PAGE - 1) / PAGE;
	int inside = fake_arena && a + b > base && a < base + FAKE_PAGES * PAGE;
	if (!r && inside) {
		long at = (a - base) / PAGE;
		long part = __atomic_exchange_n(&part_next, 0, __ATOMIC_SEQ_CST);
		r = judge(at, n, c);
		if (!r && part && part < n) n = part;
		for (long i = at; !r && i < at + n; i++) fake_pages[i].prot = (int)c;
		if (!r && part) r = -ENOMEM;
	}
	pthread_mutex_unlock(&fake_mem_m);
	return r;
}
