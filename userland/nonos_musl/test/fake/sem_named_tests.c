/*
 * The named semaphores of the overlay (src/thread/sem_open.c and
 * sem_unlink.c) against the store of fake.c, with shm_open of
 * shm_tests.c: the upstream sem_open and sem_close-unmap cases, a value
 * kept from the last sem_close to the next open, a name another process
 * made refused rather than given a second semaphore, and the values and
 * names refused.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>
#include "lock.h"

long __nonos_syscall(long, long, long, long, long, long, long);
int t_shm_open(const char *, int, mode_t);
int t_shm_unlink(const char *);
char *t_shm_mapname(const char *, char *);

static int as_errno(long r) { if (r < 0) { errno = (int)-r; return -1; } return (int)r; }
static int t_close(int fd) { return as_errno(__nonos_syscall(SYS_close, fd, 0, 0, 0, 0, 0)); }
static int t_unlink(const char *p) { return as_errno(__nonos_syscall(SYS_unlinkat, AT_FDCWD, (long)p, 0, 0, 0, 0)); }

#ifndef SEM_NSEMS_MAX
#define SEM_NSEMS_MAX 256
#endif
#define shm_open t_shm_open
#define __shm_mapname t_shm_mapname
#define close t_close
#define unlink t_unlink
#define sem_open t_sem_open
#define sem_close t_sem_close
#define sem_unlink t_sem_unlink
#include SEM_OPEN_SOURCE
#include SEM_UNLINK_SOURCE
#undef close
#undef unlink

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static int value_of(sem_t *sem)
{
	int v = -1;
	sem_getvalue(sem, &v);
	return v;
}

static int is_file(const char *path)
{
	struct stat st;
	return !__nonos_syscall(SYS_newfstatat, AT_FDCWD, (long)path, (long)&st, 0, 0, 0);
}

int sem_named_open(void)
{
	sem_t *sem = t_sem_open("/named", O_CREAT | O_EXCL, 0700, 1), *again;
	CHECK(sem != SEM_FAILED, "a create: errno %d", errno);
	CHECK(is_file("/tmp/shm/named"), "the name is no file of shm_open");
	CHECK(t_sem_open("/named", O_CREAT | O_EXCL, 0700, 1) == SEM_FAILED && errno == EEXIST, "O_EXCL over a name made");
	CHECK((again = t_sem_open("named", 0)) == sem, "the name opened again gave %p, not %p", (void *)again, (void *)sem);
	CHECK(sem_wait(sem) == 0 && value_of(again) == 0, "a wait is not seen through the second open");
	CHECK(sem_trywait(sem) == -1 && errno == EAGAIN, "trywait on a taken semaphore");
	CHECK(sem_post(sem) == 0 && value_of(again) == 1, "a post is not seen through the second open");
	CHECK(t_sem_close(sem) == 0 && t_sem_close(sem) == 0, "closing both opens");
	CHECK(t_sem_close(sem) == -1 && errno == EINVAL, "a third close of two opens");
	CHECK(t_sem_unlink("/named") == 0 && !is_file("/tmp/shm/named"), "sem_unlink left the file");
	CHECK(t_sem_unlink("/named") == -1 && errno == ENOENT, "a second sem_unlink");
	return 0;
}

int sem_named_kept(void)
{
	sem_t *sem = t_sem_open("/kept", O_CREAT | O_EXCL, 0600, 3);
	CHECK(sem != SEM_FAILED && t_sem_close(sem) == 0, "a create and its close: errno %d", errno);
	sem = t_sem_open("/kept", 0);
	CHECK(sem != SEM_FAILED && value_of(sem) == 3, "the value was not kept past the last close: errno %d", errno);
	CHECK(t_sem_open("/kept", 0) == sem && t_sem_unlink("/kept") == 0, "a second open and the unlink");
	CHECK(t_sem_close(sem) == 0 && sem_post(sem) == 0 && value_of(sem) == 4, "one close of two opens let the semaphore go");
	sem_t *fresh = t_sem_open("/kept", O_CREAT | O_EXCL, 0600, 0);
	CHECK(fresh != SEM_FAILED && fresh != sem && value_of(fresh) == 0, "the name was not free after sem_unlink: errno %d", errno);
	CHECK(t_sem_close(sem) == 0 && t_sem_close(fresh) == 0 && t_sem_unlink("/kept") == 0, "the last closes");
	return 0;
}

int sem_named_other(void)
{
	int fd = t_shm_open("/other", O_RDWR | O_CREAT | O_EXCL, 0600);
	CHECK(fd >= 0 && t_close(fd) == 0, "the name of another process: errno %d", errno);
	CHECK(t_sem_open("/other", 0) == SEM_FAILED && errno == EACCES, "an open of a name made elsewhere");
	CHECK(t_sem_open("/other", O_CREAT, 0600, 0) == SEM_FAILED && errno == EACCES, "O_CREAT over a name made elsewhere");
	CHECK(t_sem_open("/other", O_CREAT | O_EXCL, 0600, 0) == SEM_FAILED && errno == EEXIST, "O_EXCL over a name made elsewhere");
	CHECK(t_sem_unlink("/other") == 0 && !is_file("/tmp/shm/other"), "sem_unlink of a name made elsewhere");
	CHECK(t_sem_open("/other", 0) == SEM_FAILED && errno == ENOENT, "an open of no name");
	return 0;
}

int sem_named_refused(void)
{
	CHECK(t_sem_open("/big", O_CREAT, 0600, (unsigned)SEM_VALUE_MAX + 1) == SEM_FAILED && errno == EINVAL,
	      "a value past SEM_VALUE_MAX");
	CHECK(!is_file("/tmp/shm/big"), "a refused create made its file");
	CHECK(t_sem_open("/a/b", O_CREAT, 0600, 0) == SEM_FAILED && errno == EINVAL, "a name with a slash");
	CHECK(t_sem_unlink("/") == -1 && errno == EINVAL, "sem_unlink of no name");
	sem_t unnamed;
	CHECK(t_sem_close(&unnamed) == -1 && errno == EINVAL, "sem_close of a semaphore sem_open never gave");
	return 0;
}
