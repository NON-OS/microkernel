/* Host stand-ins for the internal atomic.h of musl: the few operations the files
 * under test use, on the builtins of the compiler. */
#ifndef FAKE_ATOMIC_H
#define FAKE_ATOMIC_H
static inline int a_fetch_add(volatile int *p, int v) { return __atomic_fetch_add(p, v, __ATOMIC_SEQ_CST); }
static inline int a_cas(volatile int *p, int t, int s) { __atomic_compare_exchange_n(p, &t, s, 0, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST); return t; }
static inline int a_swap(volatile int *p, int v) { return __atomic_exchange_n(p, v, __ATOMIC_SEQ_CST); }
static inline void a_store(volatile int *p, int v) { __atomic_store_n(p, v, __ATOMIC_SEQ_CST); }
static inline void a_inc(volatile int *p) { __atomic_fetch_add(p, 1, __ATOMIC_SEQ_CST); }
#if defined(__SANITIZE_THREAD__)
/* ThreadSanitizer does not model a fence (gcc refuses one under
 * -fsanitize=thread); a seq_cst read-modify-write is the same barrier and
 * one it follows. */
static inline void a_barrier(void) { static int b; __atomic_fetch_add(&b, 0, __ATOMIC_SEQ_CST); }
#else
static inline void a_barrier(void) { __atomic_thread_fence(__ATOMIC_SEQ_CST); }
#endif
#endif
