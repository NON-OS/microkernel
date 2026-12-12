/* Host stand-in for the internal lock.h of musl: a yielding spin lock that
 * takes the need_locks of musl as __lock does (src/thread/__lock.c). While
 * fake_need_locks is 1 every LOCK takes the lock; set to -1, as
 * pthread_exit does when the thread leaving is the last but one, the next
 * LOCK sets it to 0 and every LOCK after that takes nothing. */
#ifndef FAKE_LOCK_H
#define FAKE_LOCK_H
#include <sched.h>
extern volatile int fake_need_locks;
static inline void fake_lock(volatile int *l)
{
	int need = __atomic_load_n(&fake_need_locks, __ATOMIC_SEQ_CST);
	if (!need) return;
	if (need < 0) __atomic_store_n(&fake_need_locks, 0, __ATOMIC_SEQ_CST);
	while (__atomic_exchange_n(l, 1, __ATOMIC_ACQUIRE)) sched_yield();
}
#define LOCK(l) fake_lock(l)
#define UNLOCK(l) __atomic_store_n((l), 0, __ATOMIC_RELEASE)
#endif
