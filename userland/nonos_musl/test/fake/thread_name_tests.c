/*
 * The thread name of prctl (overlay/src/nonos/thread_name.c), through
 * __nonos_syscall as pthread_setname_np and pthread_getname_np reach it for
 * the calling thread: a name read back as set, cut at 15 bytes, an empty
 * one, the name of the program before any, one name a thread, and an
 * unknown option refused. The Zig std test of the thread name waited
 * forever on a thread whose rename failed.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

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
	return 0;
}
