/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The tool form of posix_spawn (spawn_form.c), for the table of tests.c:
 * a rooted process with no certificate makes one MkProcSpawn with bit 9,
 * the working directory of the child as root and the local ceiling it
 * holds as caps, and returns each refusal as the kernel answers it, asked
 * once; not rooted, no bit and no request; a MkFileRoot error is the
 * answer, with no request; without IPC MkFileRoot is never asked. While
 * run() spawns, fake_kernel_hook answers MkCapCheck past ProcessSpawn,
 * MkFileRoot and MkProcSpawn; every other call goes to fake.c.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "../../overlay/src/nonos/spawn_nonos.h"

long fs(long n, long a, long b, long c, long d);

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define SPAWN_BIT (1L << 44)
#define IPC_BIT (1L << 3)
#define CEILING 0x59u                /* CoreExec, IPC, Memory, FileSystem */
#define TOOL_FORM (1u << 9)
#define CC "/run/tool/cc"

static struct {
	int on;
	unsigned long held;              /* the caps MkCapCheck answers held */
	long root, answer, asks, spawns; /* MkFileRoot and MkProcSpawn answers, and asks */
	uint64_t caps;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, reserved;
	char manifest[300];
} k;

int fake_kernel_hook(long n, long a, long b, long c, long *r)
{
	if (!k.on || (n == MK_CAP_CHECK && b == SPAWN_BIT)) return 0;
	if (n == MK_CAP_CHECK) return *r = a == (long)__nonos_pid && (k.held & b) == (unsigned long)b, 1;
	if (n == MK_FILE_ROOT) return k.asks++, *r = a == (long)__nonos_pid && !b && !c ? k.root : -EPERM, 1;
	if (n != MK_PROC_SPAWN) return 0;
	const uint64_t *w = (const uint64_t *)a;
	const uint32_t *l = (const uint32_t *)(w + 6);
	k.spawns++, k.caps = w[4];
	k.elf_len = l[0], k.cert_len = l[1], k.manifest_len = l[2], k.trailer_len = l[3], k.reserved = l[5];
	if (l[2] < sizeof k.manifest) memcpy(k.manifest, (const void *)(uintptr_t)w[2], l[2]);
	return *r = k.answer, 1;
}

static int put(const char *path)
{
	long fd = fs(SYS_openat, AT_FDCWD, (long)path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0 || fs(SYS_write, fd, (long)"\177ELF....", 8, 0) != 8) return -1;
	return (int)fs(SYS_close, fd, 0, 0, 0);
}

/* A tool under /run/tool (no certificate) started into child/0, relative
 * to /run; the errno posix_spawn gives. */
static int run(const char *path, unsigned long held, long root, long answer)
{
	memset(&k, 0, sizeof k);
	k.on = 1, k.held = held, k.root = root, k.answer = answer;
	fake_spawn_cap = 1;
	if (put("/run/tool/cc.elf") || put("/run/tool/bare") || put("/run/child/0/in.c")
	    || fs(SYS_chdir, (long)"/run", 0, 0, 0)) return -1;
	pid_t pid;
	char *argv[] = { "cc", 0 }, *envp[] = { 0 };
	struct nonos_spawn_action into[] = { { NONOS_SPAWN_CHDIR, 0, 0, 0, 0, "child/0" } };
	int rc = __nonos_spawn(&pid, path, 0, into, 1, 0, argv, envp);
	k.on = 0;
	return rc;
}

int tool_form_rooted(void)
{
	int rc = run(CC, CEILING | SPAWN_BIT | (1L << 33), -ERANGE, -EINVAL);
	CHECK(rc == EINVAL, "a rooted start: %d, not the EINVAL of the kernel", rc);
	CHECK(k.spawns == 1, "MkProcSpawn asked %ld times for one refusal", k.spawns);
	CHECK(k.reserved & TOOL_FORM, "no tool form bit in %#x", k.reserved);
	CHECK(k.manifest_len == 12 && !memcmp(k.manifest, "/run/child/0", 12),
	      "the root sent is \"%.*s\"", (int)k.manifest_len, k.manifest);
	CHECK(k.elf_len == 8 && !k.cert_len && !k.trailer_len, "files %u %u %u", k.elf_len, k.cert_len, k.trailer_len);
	CHECK(k.caps == CEILING, "caps %#llx, not the local ceiling held", (unsigned long long)k.caps);
	rc = run("/run/tool/bare", IPC_BIT | SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == EPERM && k.elf_len == 8 && k.caps == IPC_BIT, "a file with no .elf: %d, %u bytes", rc, k.elf_len);
	return 0;
}

/* EPERM, the answer of every build until unit 8, EAGAIN and EACCES: each
 * as the kernel gives it, asked once. */
int tool_form_refusals(void)
{
	static const long answers[] = { -EPERM, -EAGAIN, -EACCES };
	for (int i = 0; i < 3; i++) {
		int rc = run(CC, CEILING | SPAWN_BIT, -ERANGE, answers[i]);
		CHECK(rc == -answers[i] && k.spawns == 1, "the kernel answered %ld: %d after %ld requests",
		      answers[i], rc, k.spawns);
	}
	return 0;
}

int tool_form_unrooted(void)
{
	int rc = run(CC, CEILING | SPAWN_BIT, 0, -EPERM);
	CHECK(rc == ENOENT && !k.spawns && k.asks == 1, "not rooted: %d, %ld requests", rc, k.spawns);
	rc = run(CC, SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == ENOENT && !k.spawns && !k.asks, "no IPC: %d, MkFileRoot asked %ld times", rc, k.asks);
	return 0;
}

int tool_form_root_error(void)
{
	static const long answers[] = { -EPERM, -ESRCH, -EFAULT };
	for (int i = 0; i < 3; i++) {
		int rc = run(CC, CEILING | SPAWN_BIT, answers[i], 0);
		CHECK(rc == -answers[i] && !k.spawns, "MkFileRoot answered %ld: %d, %ld requests", answers[i], rc, k.spawns);
	}
	return 0;
}
