/* The part of the musl struct pthread and pthread_attr_t that
 * src/thread/pthread_getattr_np.c reads and writes, for the host harness
 * (main_stack_tests.c), with the names renamed off those of the host. The
 * libc and mremap of the code before the fix (reverts.py) are here too: the
 * auxiliary vector crt1.c builds in its data, and mremap as sys.c answers it. */
#ifndef _PTHREAD_IMPL_H
#define _PTHREAD_IMPL_H
#include <errno.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/mman.h>
#define PAGE_SIZE 4096
/* musl 1.2.6 src/internal/pthread_impl.h */
enum { DT_EXITED = 0, DT_EXITING, DT_JOINABLE, DT_DETACHED };
struct pthread { int detach_state; size_t guard_size; void *stack; size_t stack_size; };
struct fake_attr { unsigned long _a_stacksize, _a_guardsize, _a_stackaddr; int _a_detach; };
#define pthread_t struct pthread *
#define pthread_attr_t struct fake_attr
#define pthread_getattr_np fake_getattr_np
int fake_getattr_np(pthread_t, pthread_attr_t *);
extern struct fake_libc { size_t *auxv; } fake_libc;
#define libc fake_libc
void *fake_mremap(void *, size_t, size_t, int);
#define mremap fake_mremap
#endif
