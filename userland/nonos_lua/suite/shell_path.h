/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The PATH a shell hands the programs it starts. The Terminal of NONOS
 * starts a tool with its arguments alone and no start header
 * (userland/capsule_terminal/src/command/builtin/tool_argv.rs), so the C
 * library builds an empty environment (userland/nonos_musl/overlay/crt/crt1.c,
 * env= words only) and getenv("PATH") is null, as it is on Linux for a
 * program started with env -i. files.lua of the suite asserts at its line
 * 10 that PATH is a string, which holds for a program a shell starts. With
 * no PATH set, the runner sets /capsules, the one directory the C library
 * searches for a program named without a slash
 * (userland/nonos_musl/overlay/src/nonos/spawn.c, program_base); a PATH that
 * is set is kept. Included by runner.c.
 */
#define SHELL_PATH "/capsules"

/* 0, or -1 with errno set when the environment cannot take PATH. */
static int shell_path(void)
{
	return setenv("PATH", SHELL_PATH, 0);
}
