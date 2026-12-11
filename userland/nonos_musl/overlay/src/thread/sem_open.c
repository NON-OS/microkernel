/*
 * NONOS: named semaphores. A named semaphore exists to be opened by name in
 * other processes, which share it through memory mapped from a file
 * (musl maps /dev/shm/sem.<name>). NONOS shares no memory between
 * processes and maps no files, so there is nothing a name could share:
 * sem_open fails with ENOSYS rather than hand back a semaphore no other
 * process would see. Unnamed semaphores (sem_init) work within a process.
 * No semaphore can come from sem_open, so sem_close has none to close.
 * sem_unlink stays those of musl, and finds no such name (ENOENT).
 */
#include <semaphore.h>
#include <errno.h>

sem_t *sem_open(const char *name, int flags, ...)
{
	(void)name;
	(void)flags;
	errno = ENOSYS;
	return SEM_FAILED;
}

int sem_close(sem_t *sem)
{
	(void)sem;
	errno = EINVAL;
	return -1;
}
