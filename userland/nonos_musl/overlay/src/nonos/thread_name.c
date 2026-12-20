/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The name of a thread, as PR_SET_NAME and PR_GET_NAME of prctl set and read
 * it: at most 15 bytes and a NUL. The kernel keeps no thread name, so each
 * thread holds its own. Until it names itself a thread has the name of the
 * program, where Linux gives a new thread the name of the thread that made
 * it. musl names a thread other than the caller through /proc/self/task,
 * which NONOS does not have, so that stays a refusal. Every other option is
 * EINVAL, as one Linux does not know.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include <sys/prctl.h>
#include "nonos.h"

#define NAME_LEN 16

static __thread char name[NAME_LEN];
static __thread int named;

hidden long __nonos_prctl(int option, unsigned long arg)
{
	char *to = (char *)arg;
	const char *own = named ? name : program_invocation_short_name;
	switch (option) {
	case PR_SET_NAME:
		strncpy(name, (const char *)arg, NAME_LEN - 1);
		named = 1;
		return 0;
	case PR_GET_NAME:
		strncpy(to, own ? own : "", NAME_LEN - 1);
		to[NAME_LEN - 1] = 0;
		return 0;
	default:
		return -EINVAL;
	}
}
