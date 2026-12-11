/*
 * NONOS: named semaphores. A named semaphore exists to be opened by name in
 * other processes through file mappings. Native file mappings are refused,
 * so sem_open returns ENOSYS. Unnamed semaphores work within a process.
 * No semaphore can come from sem_open, so sem_close has none to close.
 * sem_unlink validates the name and returns ENOENT without a file operation.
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
