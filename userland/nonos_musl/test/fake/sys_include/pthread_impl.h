/* The part of the musl struct pthread sys.c, cancel_async.c and
 * thread_name.c read, for the host harness: the cancel flag, state and type
 * and the thread id (sys_tests.c sets them), and the name of the thread with
 * its lock (thread-name.patch). */
#ifndef _PTHREAD_IMPL_H
#define _PTHREAD_IMPL_H
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include "atomic.h"
#define SIGCANCEL 33
struct pthread {
	int tid;
	volatile int cancel;
	volatile unsigned char canceldisable, cancelasync;
	volatile int namelock[1];
	char name[16];
	unsigned char named;
};
struct pthread *fake_self(void);
#define __pthread_self() fake_self()
/* The cancellation point futex_waitv.c makes once its call is over, counted
 * by the test (futex_waitv_stay_tests.c). */
void fake_testcancel(void);
#define pthread_testcancel() fake_testcancel()
#endif
