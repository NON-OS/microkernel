/* The part of the struct of musl pthread sys.c reads, for the host harness:
 * the cancel flag and state and the thread id (sys_tests.c sets them). */
#ifndef _PTHREAD_IMPL_H
#define _PTHREAD_IMPL_H
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include "atomic.h"
#define SIGCANCEL 33
struct fake_pthread { int tid; volatile int cancel; volatile unsigned char canceldisable; };
struct fake_pthread *fake_self(void);
#define __pthread_self() fake_self()
#endif
