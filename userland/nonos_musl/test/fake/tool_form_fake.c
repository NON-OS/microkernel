/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The kernel side of the form tests (tool_form_fake.h). Every call it does
 * not answer goes to fake.c.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "tool_form_fake.h"
#include "../../overlay/src/nonos/spawn_nonos.h"

struct tool_kernel k;

static long cap_check(long a, long b)
{
	if (b == IPC_BIT && k.ipc) return k.ipc;
	if (b != IPC_BIT) k.checks++;
	if (k.odd & b) return -EPERM;
	return a == (long)__nonos_pid && (k.held & b) == (unsigned long)b;
}

int fake_kernel_hook(long n, long a, long b, long c, long *r)
{
	if (!k.on || (n == MK_CAP_CHECK && b == SPAWN_BIT)) return 0;
	if (n == MK_CAP_CHECK) return *r = cap_check(a, b), 1;
	if (n == MK_FILE_ROOT) return k.asks++, *r = a == (long)__nonos_pid && !b && !c ? k.root : -EPERM, 1;
	if (n != MK_PROC_SPAWN) return 0;
	const uint64_t *w = (const uint64_t *)a;
	const uint32_t *l = (const uint32_t *)(w + 6);
	if (k.spawns < 2) k.words[k.spawns] = l[5];
	k.caps = w[4];
	k.elf_len = l[0], k.cert_len = l[1], k.manifest_len = l[2], k.trailer_len = l[3], k.args_len = l[4], k.reserved = l[5];
	if (l[2] < sizeof k.manifest) memcpy(k.manifest, (const void *)(uintptr_t)w[2], l[2]);
	return *r = k.spawns++ ? k.again : k.answer, 1;
}

int tool_put(const char *path, long len)
{
	long fd = fs(SYS_openat, AT_FDCWD, (long)path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0 || len < 0 || len > 16 || (len && fs(SYS_write, fd, (long)"\177ELF............", len, 0) != len))
		return -1;
	return (int)fs(SYS_close, fd, 0, 0, 0);
}

int tool_run(const char *path, unsigned long held, long root, long answer)
{
	char *envp[] = { 0 };
	return tool_run_env(path, held, root, answer, envp);
}

int tool_run_env(const char *path, unsigned long held, long root, long answer, char *const envp[])
{
	char *argv[] = { "cc", 0 };
	return tool_run_argv(path, held, root, answer, envp, argv);
}

int tool_run_argv(const char *path, unsigned long held, long root, long answer, char *const envp[], char *const argv[])
{
	long ipc = k.ipc;
	unsigned long odd = k.odd;
	memset(&k, 0, sizeof k);
	k.on = 1, k.held = held, k.ipc = ipc, k.odd = odd, k.root = root, k.answer = answer;
	fake_spawn_cap = 1;
	if (tool_put("/run/tool/cc.elf", 12) || tool_put(CC, 8) || tool_put("/run/tool/bare", 8)
	    || tool_put("/run/child/0/in.c", 8)
	    || fs(SYS_chdir, (long)"/run", 0, 0, 0)) return -1;
	pid_t pid;
	struct nonos_spawn_action into[] = { { NONOS_SPAWN_CHDIR, 0, 0, 0, 0, "child/0" } };
	int rc = __nonos_spawn(&pid, path, 0, into, 1, 0, argv, envp);
	k.on = 0, k.ipc = 0, k.odd = 0;
	return rc;
}
