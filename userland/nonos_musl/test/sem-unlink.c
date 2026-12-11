/* Exercise named semaphore refusal without touching files on the host. */

#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#include <semaphore.h>
#include <sys/mman.h>
#include <unistd.h>

#define shm_open test_shm_open
#define shm_unlink test_shm_unlink
#define unlink test_unlink
#define sem_unlink native_sem_unlink
#define __strchrnul test_strchrnul

static unsigned file_unlinks;

int test_unlink(const char *path)
{
    (void)path;
    ++file_unlinks;
    return 0;
}

static char *test_strchrnul(const char *text, int character)
{
    char *match = strchr(text, character);
    return match ? match : (char *)text + strlen(text);
}

#include MUSL_SHM_SOURCE
#include SEM_UNLINK_SOURCE

static int check(const char *name, int expected)
{
    errno = 0;
    int result = native_sem_unlink(name);
    if (result != -1 || errno != expected || file_unlinks != 0) {
        fprintf(stderr, "sem_unlink returned %d with errno %d and %u file unlinks; wanted errno %d\n",
                result, errno, file_unlinks, expected);
        return 1;
    }
    return 0;
}

int main(void)
{
    char long_name[NAME_MAX + 2];
    memset(long_name, 'a', sizeof long_name - 1);
    long_name[sizeof long_name - 1] = '\0';
    return check("/native-sem-test", ENOENT) || check("native-sem-test", ENOENT) ||
           check("/", EINVAL) || check("/..", EINVAL) ||
           check("/nested/name", EINVAL) || check(long_name, ENAMETOOLONG);
}
