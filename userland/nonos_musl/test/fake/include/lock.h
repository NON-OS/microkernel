/* Host stand-in for musl's internal lock.h: a yielding spin lock. */
#ifndef FAKE_LOCK_H
#define FAKE_LOCK_H
#include <sched.h>
#define LOCK(l) do { while (__atomic_exchange_n((l), 1, __ATOMIC_ACQUIRE)) sched_yield(); } while (0)
#define UNLOCK(l) __atomic_store_n((l), 0, __ATOMIC_RELEASE)
#endif
