/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The name of a thread, set and read by the thread itself and by the
 * thread that made it, as the setName and getName test of the Zig standard
 * library does. A thread names itself with prctl; its maker reads that name
 * through the handle, renames it, and the thread reads the new one with
 * prctl. Named thread_title so it sorts after the tests a boot starts at
 * by index (main-stack.steps).
 */
#include <errno.h>
#include <pthread.h>
#include <semaphore.h>
#include <string.h>
#include <sys/prctl.h>
#include "test.h"

static sem_t named, renamed;
static char seen[16];

static void *child(void *p)
{
	(void)p;
	if (prctl(PR_SET_NAME, (unsigned long)"by-itself", 0UL, 0UL, 0UL))
		t_error("prctl PR_SET_NAME failed: %s\n", strerror(errno));
	sem_post(&named);
	sem_wait(&renamed);
	if (prctl(PR_GET_NAME, (unsigned long)seen, 0UL, 0UL, 0UL))
		t_error("prctl PR_GET_NAME failed: %s\n", strerror(errno));
	return 0;
}

int main(void)
{
	pthread_t t;
	char got[16];
	int e;
	sem_init(&named, 0, 0);
	sem_init(&renamed, 0, 0);
	if ((e = pthread_create(&t, 0, child, 0))) {
		t_error("pthread_create failed with %d\n", e);
		return t_status;
	}
	sem_wait(&named);
	if ((e = pthread_getname_np(t, got, sizeof got)))
		t_error("pthread_getname_np of the thread failed with %d\n", e);
	else if (strcmp(got, "by-itself"))
		t_error("its maker reads \"%s\", the thread set \"by-itself\"\n", got);
	if ((e = pthread_setname_np(t, "by-its-maker")))
		t_error("pthread_setname_np of the thread failed with %d\n", e);
	if (pthread_setname_np(t, "sixteen-letters!") != ERANGE)
		t_error("a name of 16 bytes was not refused with ERANGE\n");
	sem_post(&renamed);
	pthread_join(t, 0);
	if (strcmp(seen, "by-its-maker"))
		t_error("the thread reads \"%s\", its maker set \"by-its-maker\"\n", seen);
	return t_status;
}
