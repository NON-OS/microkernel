/*
 * The calls of prio.c and sys.c a process makes about its own standing:
 * getpriority answers the nice value 0 for this process, its group and its
 * user and ESRCH for anyone else, setpriority keeps 0 and refuses a change
 * as Linux refuses it to a user, and chroot is EPERM.
 */
#include <errno.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_syscall(long, long, long, long, long, long, long);

static long sc(long n, long a, long b, long c) { return __nonos_syscall(n, a, b, c, 0, 0, 0); }

int priority_fixed(void)
{
	__nonos_pid = 100;
	long got[] = { sc(SYS_getpriority, PRIO_PROCESS, 0, 0), sc(SYS_getpriority, PRIO_PROCESS, 100, 0),
		sc(SYS_getpriority, PRIO_PGRP, 0, 0), sc(SYS_getpriority, PRIO_USER, 1000, 0) };
	for (int i = 0; i < 4; i++) CHECK(got[i] == 20, "getpriority %d gave %ld, not 20 (nice 0)", i, got[i]);
	CHECK(sc(SYS_getpriority, PRIO_PROCESS, 101, 0) == -ESRCH, "another process");
	CHECK(sc(SYS_getpriority, PRIO_USER, 0, 0) == 20, "the caller user");
	CHECK(sc(SYS_getpriority, 3, 0, 0) == -EINVAL, "an unknown which");
	CHECK(sc(SYS_setpriority, PRIO_PROCESS, 0, 0) == 0, "nice 0 kept");
	CHECK(sc(SYS_setpriority, PRIO_PROCESS, 0, -1) == -EACCES, "a raise of priority");
	CHECK(sc(SYS_setpriority, PRIO_USER, 1000, 5) == -EPERM, "a lower priority");
	CHECK(sc(SYS_setpriority, PRIO_PROCESS, 101, 0) == -ESRCH, "the priority of another process");
	CHECK(sc(SYS_setpriority, 3, 0, 0) == -EINVAL, "setpriority of an unknown which");
	return 0;
}

/* As Linux answers a process without CAP_SYS_CHROOT. */
int chroot_refused(void)
{
	long r = sc(SYS_chroot, (long)"/", 0, 0);
	CHECK(r == -EPERM, "chroot gave %ld", r);
	return 0;
}
