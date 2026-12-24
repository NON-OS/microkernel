/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The kernel side of the form tests (tool_form_tests.c,
 * spawn_form_tests.c), through the weak kernel hook of fake.c: while
 * tool_kernel.on is set it answers MkCapCheck past ProcessSpawn, MkFileRoot
 * and MkProcSpawn, and keeps what MkProcSpawn was asked.
 */
#ifndef TOOL_FORM_FAKE_H
#define TOOL_FORM_FAKE_H

#include <stdint.h>

#define SPAWN_BIT (1L << 44)
#define IPC_BIT (1L << 3)
#define CEILING 0x59u                /* CoreExec, IPC, Memory, FileSystem */
#define TOOL_FORM (1u << 9)
#define CC "/run/tool/cc"

struct tool_kernel {
	int on;
	unsigned long held;              /* the caps MkCapCheck answers held */
	long ipc;                        /* not 0: the answer to MkCapCheck of IPC */
	unsigned long odd;               /* caps whose MkCapCheck answers EPERM */
	long root, answer, again;        /* MkFileRoot, the first MkProcSpawn, any later one */
	long asks, spawns, checks;       /* MkFileRoot, MkProcSpawn, MkCapCheck past IPC asked */
	uint64_t caps;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, args_len, reserved, words[2];
	char manifest[300];
};

extern struct tool_kernel k;

/* The file at path written with the first len bytes, at most 16, of an
 * image; 0 or -1. */
int tool_put(const char *path, long len);

/* A tool under /run/tool started into child/0, relative to /run, with the
 * caps held (cc.elf is 12 bytes, the file cc beside it and bare 8), the MkFileRoot answer root and the MkProcSpawn answer answer;
 * the errno posix_spawn gives. A k.ipc or k.odd set before it holds for
 * this start alone. */
int tool_run(const char *path, unsigned long held, long root, long answer);

/* tool_run with the environment envp, or this process environment when it
 * is null. */
int tool_run_env(const char *path, unsigned long held, long root, long answer, char *const envp[]);

/* tool_run_env with the arguments argv. */
int tool_run_argv(const char *path, unsigned long held, long root, long answer, char *const envp[], char *const argv[]);

#endif
