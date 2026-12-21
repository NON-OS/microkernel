/*
 * NONOS: sem_unlink takes the name out of this process (sem_open.c) and
 * removes its file; a semaphore still open stays usable until its last
 * sem_close. A name another process made is removed as a file alone.
 */
#include <errno.h>
#include <pthread.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include "lock.h"
#include "sem_named.h"

int sem_unlink(const char *name)
{
	char path[NAME_MAX + 10];
	int cs;
	if (!__shm_mapname(name, path)) return -1;
	pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &cs);
	LOCK(__sem_named_lock);
	int slot = __sem_named_find(strrchr(path, '/') + 1);
	int r = unlink(path);
	if (slot >= 0) {
		__sem_named[slot]->name[0] = 0;
		__sem_named_drop(slot);
		r = 0;
	}
	UNLOCK(__sem_named_lock);
	pthread_setcancelstate(cs, 0);
	return r;
}
