/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A program that asks one Linux call the NONOS C library has no case for,
 * personality with the argument that only reads it. test/host.sh runs it
 * under the call probe, which must name the call and answer ENOSYS: the
 * proof that the probe looks at every call.
 */
#include <errno.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <unistd.h>

int main(void)
{
	long r = syscall(SYS_personality, 0xffffffffUL);
	printf("personality %s\n", r < 0 && errno == ENOSYS ? "ENOSYS" : "answered");
	return 0;
}
