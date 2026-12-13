/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * pthread_getattr_np on the main thread. The runner calls a test that starts
 * no thread on the main thread of the process (runner_worker.h), so this
 * reads the bounds of the main stack, prints them and writes frames down to
 * within one page of the low end (stack_reach.h). On NONOS the bounds are
 * also those the kernel maps (overlay/src/nonos/main_stack.h); elsewhere, as
 * in the Linux baseline, only the call and the written range count.
 */
#include <string.h>
#include <sys/utsname.h>
#include "stack_reach.h"
#include "../../overlay/src/nonos/main_stack.h"

int main(void)
{
	struct reached r = { 0 };
	struct utsname u;
	if (reach_stack("nonos/main_stack", pthread_self(), &r)) return t_status;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) return t_status;
	if (r.low + r.size != NONOS_MAIN_STACK_TOP)
		t_error("the top is %#lx, the kernel maps it to %#lx\n",
			(unsigned long)(r.low + r.size), (unsigned long)NONOS_MAIN_STACK_TOP);
	if (r.size != NONOS_MAIN_STACK_SIZE)
		t_error("the size is %zu, the kernel maps %lu\n", r.size, (unsigned long)NONOS_MAIN_STACK_SIZE);
	return t_status;
}
