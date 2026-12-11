#include <errno.h>
#include <limits.h>
#include <semaphore.h>
#include <sys/mman.h>

/* Native named semaphores have no filesystem entries. Validate the name
 * without unlinking an ordinary file at the corresponding path. */
int sem_unlink(const char *name)
{
	char path[NAME_MAX + 10];
	if (!__shm_mapname(name, path))
		return -1;
	errno = ENOENT;
	return -1;
}
