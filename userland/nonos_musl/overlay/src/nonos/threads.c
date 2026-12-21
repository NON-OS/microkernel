/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The threads of this process by exact id, and the signals sent to each and not
 * yet taken (adr/0007-thread-signals.md). __clone reserves an entry before the
 * thread runs and names it with the id the kernel gives; the thread frees it as
 * it ends. Entry 0 is the main thread. The lock always locks (map_lock.c).
 */
#include <errno.h>
#include <stdint.h>
#include "atomic.h"
#include "nonos.h"
#include "threads.h"

enum { FREE, RESERVED, LIVE };

static struct {
	uint32_t tid, spawner;
	unsigned gen;          /* moved on at each reserve, so a late name misses */
	int state;
	uint64_t incoming;     /* bit sig - 1 of each signal sent and not taken */
} threads[THREADS_MAX];
static volatile int word;
static int main_entered;   /* entry 0 is made once, never again once freed */

static void take_lock(void)
{
	if (a_cas(&word, 0, 1)) while (a_swap(&word, 2)) __nonos_trap(MK_FUTEX_WAIT, (long)&word, 2, 0, 0, 0, 0);
	if (!main_entered && __nonos_pid) {
		threads[0].tid = threads[0].spawner = __nonos_pid;
		threads[0].state = LIVE;
		main_entered = 1;
	}
}

static void give_lock(void)
{
	if (a_swap(&word, 0) == 2) __nonos_trap(MK_FUTEX_WAKE, (long)&word, 0, 0, 0, 0, 0);
}

static int live(uint32_t tid)
{
	for (int i = 0; i < THREADS_MAX; i++)
		if (threads[i].state == LIVE && threads[i].tid == tid) return i;
	return -1;
}

hidden int __nonos_thread_reserve(unsigned *gen)
{
	int found = -EAGAIN;
	take_lock();
	for (int i = 1; i < THREADS_MAX && found < 0; i++)
		if (threads[i].state == FREE) {
			threads[i].state = RESERVED;
			*gen = ++threads[i].gen;
			__atomic_store_n(&threads[i].incoming, 0, __ATOMIC_RELAXED);
			__nonos_rt_clear(i);
			found = i;
		}
	give_lock();
	return found;
}

/* tid 0 gives the entry back, as the clone failed, as does a thread that ended
 * before it was named; one that ends later frees its own. */
hidden void __nonos_thread_named(int i, unsigned gen, uint32_t tid, uint32_t spawner)
{
	take_lock();
	if (threads[i].state == RESERVED && threads[i].gen == gen) {
		if (tid && __nonos_trap(MK_PID_ALIVE, tid, 0, 0, 0, 0, 0) == 1) {
			threads[i].tid = tid;
			threads[i].spawner = spawner;
			threads[i].state = LIVE;
		} else {
			threads[i].state = FREE;
		}
	}
	give_lock();
}

/* The calling thread, before its tid word is cleared or its stack unmapped,
 * the main one too, so a thread given its id later is not taken for it. */
hidden void __nonos_thread_ended(void)
{
	take_lock();
	int i = live(__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0));
	if (i >= 0) threads[i].state = FREE;
	give_lock();
}

hidden int __nonos_thread_slot(uint32_t tid)
{
	take_lock();
	int i = live(tid);
	give_lock();
	return i;
}

hidden long __nonos_thread_send(uint32_t tid, int sig)
{
	take_lock();
	int i = live(tid);
	long r = i < 0 ? -ESRCH : sig >= RT_FIRST ? __nonos_rt_queue(i, sig) : 0;
	if (!r) __atomic_fetch_or(&threads[i].incoming, 1ULL << (sig - 1), __ATOMIC_RELEASE);
	give_lock();
	return r;
}

/* Only the thread of entry i takes, while alive, so the entry stays its own. */
hidden uint64_t __nonos_thread_take(int i) { return __atomic_exchange_n(&threads[i].incoming, 0, __ATOMIC_ACQUIRE); }
hidden uint64_t __nonos_thread_sent(int i) { return __atomic_load_n(&threads[i].incoming, __ATOMIC_ACQUIRE); }

/* End and forget each thread spawner started, as much of an exit as it may. */
hidden void __nonos_thread_end_started(uint32_t spawner)
{
	take_lock();
	for (int i = 1; i < THREADS_MAX; i++)
		if (threads[i].state == LIVE && threads[i].spawner == spawner) {
			__nonos_trap(MK_KILL, threads[i].tid, SIGKILL, 0, 0, 0, 0);
			threads[i].state = FREE;
		}
	give_lock();
}
