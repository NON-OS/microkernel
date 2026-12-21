/*
 * NONOS: named semaphores, within the process that makes one. NONOS shares
 * no memory between processes, so a named semaphore lives in this process.
 * Its name is a file of shm_open (overlay/src/mman/shm_open.c), made with
 * O_EXCL, so a maker in another process meets EEXIST, and an open of a name
 * this process did not make is EACCES, never a second semaphore under the
 * same name. A name keeps its value until sem_unlink, as on Linux, and its
 * memory until the last sem_close after that.
 */
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include "lock.h"
#include "sem_named.h"

hidden struct sem_named *__sem_named[SEM_NSEMS_MAX];
hidden volatile int __sem_named_lock[1];

hidden int __sem_named_find(const char *name)
{
	for (int i = 0; i < SEM_NSEMS_MAX; i++)
		if (__sem_named[i] && !strcmp(__sem_named[i]->name, name)) return i;
	return -1;
}

hidden void __sem_named_drop(int slot)
{
	struct sem_named *s = __sem_named[slot];
	if (s->opens || s->name[0]) return;
	__sem_named[slot] = 0;
	free(s);
}

/* A name not open here: its slot, or a negative errno. */
static int make(const char *name, const char *key, int flags, mode_t mode, unsigned value)
{
	int slot = 0, fd;
	if (!(flags & O_CREAT)) {
		if ((fd = shm_open(name, O_RDONLY, 0)) < 0) return -errno;
		close(fd);
		return -EACCES;
	}
	while (slot < SEM_NSEMS_MAX && __sem_named[slot]) slot++;
	if (slot == SEM_NSEMS_MAX) return -EMFILE;
	struct sem_named *s = calloc(1, sizeof *s);
	if (!s) return -ENOMEM;
	if ((fd = shm_open(name, O_RDWR | O_CREAT | O_EXCL, mode)) < 0) {
		int err = errno == EEXIST && !(flags & O_EXCL) ? EACCES : errno;
		free(s);
		return -err;
	}
	close(fd);
	sem_init(&s->sem, 0, value);
	s->opens = 1;
	strcpy(s->name, key);
	__sem_named[slot] = s;
	return slot;
}

sem_t *sem_open(const char *name, int flags, ...)
{
	char path[NAME_MAX + 10];
	mode_t mode = 0;
	unsigned value = 0;
	int cs, slot;
	if (flags & O_CREAT) {
		va_list ap;
		va_start(ap, flags);
		mode = va_arg(ap, mode_t) & 0666;
		value = va_arg(ap, unsigned);
		va_end(ap);
		if (value > SEM_VALUE_MAX) {
			errno = EINVAL;
			return SEM_FAILED;
		}
	}
	if (!__shm_mapname(name, path)) return SEM_FAILED;
	const char *key = strrchr(path, '/') + 1;
	pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &cs);
	LOCK(__sem_named_lock);
	slot = __sem_named_find(key);
	if (slot < 0) slot = make(name, key, flags, mode, value);
	else if ((flags & (O_CREAT | O_EXCL)) == (O_CREAT | O_EXCL)) slot = -EEXIST;
	else if (__sem_named[slot]->opens == INT_MAX) slot = -EMFILE;
	else __sem_named[slot]->opens++;
	sem_t *sem = slot < 0 ? SEM_FAILED : &__sem_named[slot]->sem;
	UNLOCK(__sem_named_lock);
	pthread_setcancelstate(cs, 0);
	if (slot < 0) errno = -slot;
	return sem;
}

int sem_close(sem_t *sem)
{
	int slot = 0;
	LOCK(__sem_named_lock);
	while (slot < SEM_NSEMS_MAX && !(__sem_named[slot] && &__sem_named[slot]->sem == sem))
		slot++;
	if (slot < SEM_NSEMS_MAX && __sem_named[slot]->opens) {
		__sem_named[slot]->opens--;
		__sem_named_drop(slot);
	} else {
		slot = SEM_NSEMS_MAX;
	}
	UNLOCK(__sem_named_lock);
	if (slot == SEM_NSEMS_MAX) {
		errno = EINVAL;
		return -1;
	}
	return 0;
}
