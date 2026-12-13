/*
 * Where the stack of the main thread is. The kernel maps it whole, read and
 * write, before the process starts, at one place for every process and
 * architecture, with an unmapped guard page below it: USER_STACK_BASE and
 * USER_STACK_SIZE (src/process/userspace/constants.rs), mapped by
 * allocate_user_stack (src/kernel_core/process_spawn/user_stack.rs). It is
 * never moved, grown or randomized, and the kernel gives no auxiliary vector
 * (crt/crt1.c builds one in its own data), so these are the true bounds.
 * test/fake/run.sh reads both kernel constants and main_stack_tests.c fails
 * when these differ from them.
 */
#ifndef NONOS_MAIN_STACK_H
#define NONOS_MAIN_STACK_H

/* The first byte above the stack: 64 KiB below the end of the lower half. */
#define NONOS_MAIN_STACK_TOP ((1UL << 47) - (1UL << 16))
/* 2 MiB, every page mapped from the start. */
#define NONOS_MAIN_STACK_SIZE (2UL << 20)

#endif
