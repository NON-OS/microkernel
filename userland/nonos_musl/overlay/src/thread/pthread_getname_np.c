/*
 * NONOS: pthread_getname_np for any thread of the process, from the name
 * struct pthread holds (src/nonos/thread_name.c) where musl reads
 * /proc/self/task/TID/comm, which NONOS does not have. ERANGE for a buffer
 * under 16 bytes, as musl and Linux.
 */
#define _GNU_SOURCE
#include <errno.h>
#include "pthread_impl.h"

hidden void __nonos_name_get(struct pthread *, char *);

int pthread_getname_np(pthread_t thread, char *name, size_t len)
{
	if (len < 16) return ERANGE;
	__nonos_name_get(thread, name);
	return 0;
}
