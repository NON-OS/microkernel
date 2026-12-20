/*
 * The thread name of prctl (overlay/src/nonos/thread_name.c), through
 * __nonos_syscall as pthread_setname_np and pthread_getname_np reach it for
 * the calling thread: a name read back as set, cut at 15 bytes, an empty
 * one, the name of the program before any, one name a thread, and an
 * unknown option refused. Then the name of another thread, set and read
 * through its struct pthread as the overlay pthread_setname_np and
 * pthread_getname_np do: the Zig std test of the thread name renames the
 * thread it made, and waited forever on a thread whose rename failed.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include "pthread_impl.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);
void __nonos_name_set(struct pthread *, const char *);
void __nonos_name_get(struct pthread *, char *);

static long name_call(int option, const char *buf)
{
	return __nonos_syscall(SYS_prctl, option, (long)buf, 0, 0, 0, 0);
}

static char first[16], later[16];

/* The name of the program, as a name of 15 bytes holds it. */
static int is_program(const char *got)
{
	char cut[16] = { 0 };
	strncpy(cut, program_invocation_short_name, sizeof cut - 1);
	return !strcmp(got, cut);
}

static void *rename_self(void *unused)
{
	(void)unused;
	if (name_call(PR_GET_NAME, first) || name_call(PR_SET_NAME, "worker")) first[0] = '?';
	name_call(PR_GET_NAME, later);
	return 0;
}

/* A thread that names itself, lets its maker read and rename it through its
 * struct pthread, and reads the new name with prctl. */
static struct pthread *volatile other;
static volatile int step;
static char renamed[16];

static void *named_by_maker(void *unused)
{
	(void)unused;
	name_call(PR_SET_NAME, "by-itself");
	other = __pthread_self();
	while (__atomic_load_n(&step, __ATOMIC_ACQUIRE) != 1) sched_yield();
	name_call(PR_GET_NAME, renamed);
	return 0;
}

static int other_thread(void)
{
	char got[16];
	pthread_t t;
	CHECK(pthread_create(&t, 0, named_by_maker, 0) == 0, "no thread");
	while (!other) sched_yield();
	__nonos_name_get(other, got);
	int read_ok = !strcmp(got, "by-itself");
	__nonos_name_set(other, "by-its-maker");
	__atomic_store_n(&step, 1, __ATOMIC_RELEASE);
	pthread_join(t, 0);
	CHECK(read_ok, "its maker read the thread as %.16s", got);
	CHECK(!strcmp(renamed, "by-its-maker"), "the thread read its new name as %.16s", renamed);
	CHECK(name_call(PR_GET_NAME, got) == 0 && !got[0], "the rename took the maker as %.16s", got);
	return 0;
}

int thread_name_kept(void)
{
	char got[16];
	pthread_t t;
	memset(got, 'x', sizeof got);
	CHECK(name_call(PR_GET_NAME, got) == 0 && is_program(got),
	      "the name before any: %.16s", got);
	CHECK(name_call(PR_SET_NAME, "mythread") == 0, "PR_SET_NAME refused");
	CHECK(name_call(PR_GET_NAME, got) == 0 && !strcmp(got, "mythread"), "read back as %.16s", got);
	memset(got, 'x', sizeof got);
	CHECK(name_call(PR_SET_NAME, "bbbbbbbbbbbbbbbbbbbb") == 0 && name_call(PR_GET_NAME, got) == 0 &&
	      !strcmp(got, "bbbbbbbbbbbbbbb"), "a name of 20 bytes read back as %.16s", got);
	CHECK(name_call(PR_SET_NAME, "") == 0 && name_call(PR_GET_NAME, got) == 0 && !got[0],
	      "an empty name read back as %.16s", got);
	CHECK(pthread_create(&t, 0, rename_self, 0) == 0 && pthread_join(t, 0) == 0, "no thread");
	CHECK(is_program(first), "a new thread began as %.16s", first);
	CHECK(!strcmp(later, "worker"), "the thread read its own name as %.16s", later);
	CHECK(name_call(PR_GET_NAME, got) == 0 && !got[0], "the rename of another thread took %.16s", got);
	CHECK(name_call(PR_SET_NO_NEW_PRIVS, "") == -EINVAL, "an option Linux does not know here");
	return other_thread();
}
