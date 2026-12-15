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
 * answer, with no request and no MkCapCheck of the ceiling; without IPC
 * MkFileRoot is never asked. The kernel side is tool_form_fake.c.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "tool_form_fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

int tool_form_rooted(void)
{
	int rc = tool_run(CC, CEILING | SPAWN_BIT | (1L << 33), -ERANGE, -EINVAL);
	CHECK(rc == EINVAL, "a rooted start: %d, not the EINVAL of the kernel", rc);
	CHECK(k.spawns == 1, "MkProcSpawn asked %ld times for one refusal", k.spawns);
	CHECK(k.reserved == (0x12 | TOOL_FORM), "the form word %#x, not the routes and the tool form", k.reserved);
	CHECK(k.manifest_len == 12 && !memcmp(k.manifest, "/run/child/0", 12),
	      "the root sent is \"%.*s\"", (int)k.manifest_len, k.manifest);
	CHECK(k.elf_len == 12 && !k.cert_len && !k.trailer_len, "files %u %u %u, not cc.elf before the file cc",
	      k.elf_len, k.cert_len, k.trailer_len);
	CHECK(k.caps == CEILING, "caps %#llx, not the local ceiling held", (unsigned long long)k.caps);
	k.odd = 1L << 4;
	rc = tool_run(CC, CEILING | SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(k.caps == (CEILING & ~(1UL << 4)), "Memory answered EPERM: caps %#llx", (unsigned long long)k.caps);
	rc = tool_run("/run/tool/bare", IPC_BIT | SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == EPERM && k.elf_len == 8 && k.caps == IPC_BIT, "a file with no .elf: %d, %u bytes", rc, k.elf_len);
	return 0;
}

/* EPERM, the answer of every build until unit 8, EAGAIN and EACCES: each
 * as the kernel gives it, asked once. */
int tool_form_refusals(void)
{
	static const long answers[] = { -EPERM, -EAGAIN, -EACCES };
	for (int i = 0; i < 3; i++) {
		int rc = tool_run(CC, CEILING | SPAWN_BIT, -ERANGE, answers[i]);
		CHECK(rc == -answers[i] && k.spawns == 1, "the kernel answered %ld: %d after %ld requests",
		      answers[i], rc, k.spawns);
	}
	return 0;
}

int tool_form_unrooted(void)
{
	int rc = tool_run(CC, CEILING | SPAWN_BIT, 0, -EPERM);
	CHECK(rc == ENOENT && !k.spawns && k.asks == 1, "not rooted: %d, %ld requests", rc, k.spawns);
	rc = tool_run(CC, SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == ENOENT && !k.spawns && !k.asks, "no IPC: %d, MkFileRoot asked %ld times", rc, k.asks);
	return 0;
}

int tool_form_root_error(void)
{
	static const long answers[] = { -EPERM, -ESRCH, -EFAULT };
	for (int i = 0; i < 3; i++) {
		int rc = tool_run(CC, CEILING | SPAWN_BIT, answers[i], 0);
		CHECK(rc == -answers[i] && !k.spawns && !k.checks, "MkFileRoot answered %ld: %d, %ld requests, %ld checks",
		      answers[i], rc, k.spawns, k.checks);
	}
	return 0;
}

/* A MkCapCheck of IPC that answers an error is not IPC held: no MkFileRoot
 * and no request. A MkFileRoot answer past the empty buffer is EIO. */
int tool_form_odd_answers(void)
{
	k.ipc = -EPERM;
	int rc = tool_run(CC, CEILING | SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == ENOENT && !k.asks && !k.spawns, "MkCapCheck of IPC answered EPERM: %d, %ld asks", rc, k.asks);
	rc = tool_run(CC, CEILING | SPAWN_BIT, 12, -EPERM);
	CHECK(rc == EIO && k.asks == 1 && !k.spawns, "MkFileRoot answered 12: %d, %ld requests", rc, k.spawns);
	return 0;
}

/* A certificate with no image beside it is ENOENT, rooted or not: the
 * tool form is for a file with no certificate alone. */
int tool_form_cert_alone(void)
{
	if (tool_put("/run/tool/half.nonos_id_cert.bin", 8) || tool_put("/run/tool/half", 8)) return 1;
	int rc = tool_run("/run/tool/half", CEILING | SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == ENOENT && !k.asks && !k.spawns, "a certificate alone: %d, %ld asks, %ld requests",
	      rc, k.asks, k.spawns);
	return 0;
}

/* A certificate that is there but cannot be read, here empty, keeps its
 * ENOEXEC: no MkFileRoot and no request, rooted or not. */
int tool_form_cert_unread(void)
{
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/run/tool/cc.nonos_id_cert.bin", O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0 || fs(SYS_close, fd, 0, 0, 0)) return 1;
	int rc = tool_run(CC, CEILING | SPAWN_BIT, -ERANGE, -EPERM);
	fs(SYS_unlinkat, AT_FDCWD, (long)"/run/tool/cc.nonos_id_cert.bin", 0, 0);
	CHECK(rc == ENOEXEC && !k.asks && !k.spawns, "an empty certificate: %d, %ld asks, %ld requests",
	      rc, k.asks, k.spawns);
	return 0;
}

/* A <base>.elf that is there but cannot be read, here empty, keeps its
 * ENOEXEC: the file at the path stands in for a missing .elf alone. */
int tool_form_elf_unread(void)
{
	if (tool_put("/run/tool/odd.elf", 0) || tool_put("/run/tool/odd", 8)) return 1;
	int rc = tool_run("/run/tool/odd", CEILING | SPAWN_BIT, -ERANGE, -EPERM);
	CHECK(rc == ENOEXEC && !k.spawns, "an empty .elf: %d, %ld requests", rc, k.spawns);
	return 0;
}
