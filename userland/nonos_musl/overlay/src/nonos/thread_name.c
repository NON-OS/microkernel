/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The name of a thread, as PR_SET_NAME and PR_GET_NAME of prctl set and read
 * it: at most 15 bytes and a NUL. The kernel keeps no thread name, so it
 * lives in the thread's own struct pthread (thread-name.patch), where
 * pthread_setname_np and pthread_getname_np reach it for any thread of the
 * process without the /proc/self/task file musl would open. Until it is
 * named, even with an empty name, a thread has the name of the program, where Linux gives a new
 * thread the name of the thread that made it. Every other option is EINVAL,
 * as one Linux does not know.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include <sys/prctl.h>
#include "pthread_impl.h"
#include "lock.h"
#include "nonos.h"

hidden void __nonos_name_set(struct pthread *t, const char *from)
{
	LOCK(t->namelock);
	strncpy(t->name, from, sizeof t->name - 1);
	t->name[sizeof t->name - 1] = 0;
	t->named = 1;
	UNLOCK(t->namelock);
}

hidden void __nonos_name_get(struct pthread *t, char *to)
{
	LOCK(t->namelock);
	const char *own = t->named ? t->name : program_invocation_short_name;
	strncpy(to, own ? own : "", sizeof t->name - 1);
	to[sizeof t->name - 1] = 0;
	UNLOCK(t->namelock);
}

hidden long __nonos_prctl(int option, unsigned long arg)
{
	switch (option) {
	case PR_SET_NAME:
		__nonos_name_set(__pthread_self(), (const char *)arg);
		return 0;
	case PR_GET_NAME:
		__nonos_name_get(__pthread_self(), (char *)arg);
		return 0;
	default:
		return -EINVAL;
	}
}
