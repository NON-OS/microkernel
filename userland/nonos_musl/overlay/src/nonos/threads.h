/* The thread table (threads.c) and the signals of a thread (sig_taken.h):
 * adr/0007-thread-signals.md. */
#ifndef NONOS_THREADS_H
#define NONOS_THREADS_H

#include <pthread.h>
#include <signal.h>
#include <stdint.h>

#define THREADS_MAX 4096
/* The real-time signals a program may send another thread: musl keeps 32
 * to 34 for itself, so SIGRTMIN is 35. Each send queues, up to RT_QUEUE_MAX
 * of one signal (adr/0007-thread-signals-realtime.md). */
#define RT_FIRST 35
#define RT_COUNT (_NSIG - RT_FIRST)
#define RT_QUEUE_MAX 32

int __nonos_thread_reserve(unsigned *gen);
void __nonos_thread_named(int i, unsigned gen, uint32_t tid, uint32_t spawner);
void __nonos_thread_ended(void);
int __nonos_thread_slot(uint32_t tid);
long __nonos_thread_send(uint32_t tid, int sig);
uint64_t __nonos_thread_take(int i);
uint64_t __nonos_thread_sent(int i);
void __nonos_thread_end_started(uint32_t spawner);
long __nonos_rt_queue(int i, int sig);
int __nonos_rt_dequeue(int i, int sig);
void __nonos_rt_clear(int i);

void __nonos_enter(void);
void __nonos_leave(void);
int __nonos_signal_ends_wait(void);
int __nonos_signal_ends_call(void);
int __nonos_cond_wait_ms(pthread_cond_t *c, pthread_mutex_t *m, long ms, int restarts);
void __nonos_cond_wake(pthread_cond_t *c);
int __nonos_signal_fatal(int sig);
void __nonos_end_if_exiting(void);

/* The real interval timer (itimer.c). */
int __nonos_alarm_expired(void);
int __nonos_alarm_take(void);
long __nonos_itimer_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

#endif
