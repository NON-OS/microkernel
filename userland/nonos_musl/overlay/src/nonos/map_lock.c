/*
 * The lock every mmap, munmap and mprotect of map.c holds, and the forget of
 * a detached thread before it unmaps its own stack (__unmapself.s). It is
 * not the LOCK of musl: pthread_exit sets need_locks to -1 when the thread
 * leaving is the last but one, before __unmapself, and the first LOCK after
 * that turns locking off for good (src/thread/__lock.c of musl). Taken with
 * LOCK there, the forget would run while the other thread maps with no lock
 * held. This lock is always taken: 0 free, 1 held, 2 held with a waiter,
 * which sleeps in MkFutexWait until the holder lets go.
 */
#include "atomic.h"
#include "nonos.h"
#include "map_table.h"

static volatile int word;

hidden void __nonos_map_take(void)
{
	if (!a_cas(&word, 0, 1)) return;
	while (a_swap(&word, 2)) __nonos_trap(MK_FUTEX_WAIT, (long)&word, 2, 0, 0, 0, 0);
}

hidden void __nonos_map_give(void)
{
	if (a_swap(&word, 0) == 2) __nonos_trap(MK_FUTEX_WAKE, (long)&word, 0, 0, 0, 0, 0);
}
