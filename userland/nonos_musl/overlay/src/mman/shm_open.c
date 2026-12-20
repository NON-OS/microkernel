/*
 * shm_open and shm_unlink. A native path has no /dev/shm, so a name is a
 * file in /tmp/shm, which shm_open makes when it creates one. The prefix
 * keeps the length of "/dev/shm/", so a buffer sized for that one
 * (sem_unlink.c) still holds the path. A file there is a file of the
 * store: it is read and written, and mapped privately as a copy, but a
 * shared mapping of it is ENODEV (overlay/src/nonos/map_file.c).
 */
#include <sys/mman.h>
#include <sys/stat.h>
#include <errno.h>
#include <fcntl.h>
#include <unistd.h>
#include <string.h>
#include <limits.h>
#include <pthread.h>

#define SHM_DIR "/tmp/shm"

char *__shm_mapname(const char *name, char *buf)
{
	char *p;
	while (*name == '/') name++;
	if (*(p = __strchrnul(name, '/')) || p==name ||
	    (p-name <= 2 && name[0]=='.' && p[-1]=='.')) {
		errno = EINVAL;
		return 0;
	}
	if (p-name > NAME_MAX) {
		errno = ENAMETOOLONG;
		return 0;
	}
	memcpy(buf, SHM_DIR "/", 9);
	memcpy(buf+9, name, p-name+1);
	return buf;
}

int shm_open(const char *name, int flag, mode_t mode)
{
	int cs, fd = -1;
	char buf[NAME_MAX+10];
	if (!(name = __shm_mapname(name, buf))) return -1;
	pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &cs);
	if (!(flag & O_CREAT) || !mkdir(SHM_DIR, 0777) || errno == EEXIST)
		fd = open(name, flag|O_NOFOLLOW|O_CLOEXEC|O_NONBLOCK, mode);
	pthread_setcancelstate(cs, 0);
	return fd;
}

int shm_unlink(const char *name)
{
	char buf[NAME_MAX+10];
	if (!(name = __shm_mapname(name, buf))) return -1;
	return unlink(name);
}
