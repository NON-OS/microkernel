/*
 * NONOS: pthread_setname_np for any thread of the process. musl names a
 * thread other than the caller by writing /proc/self/task/TID/comm, which
 * NONOS does not have; the name lives in struct pthread instead
 * (src/nonos/thread_name.c), so the caller and every other thread take the
 * one path. ERANGE past 15 bytes, as musl and Linux.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include "pthread_impl.h"

hidden void __nonos_name_set(struct pthread *, const char *);

int pthread_setname_np(pthread_t thread, const char *name)
{
	if (strnlen(name, 16) > 15) return ERANGE;
	__nonos_name_set(thread, name);
	return 0;
}
