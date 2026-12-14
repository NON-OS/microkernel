/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The files of a program posix_spawn starts (spawn.c), and the form
 * MkProcSpawn is asked in (adr/0006-clang-lld-image-bound-plan-side-child.md).
 * A program with a certificate is the signed form: its four files, asked
 * again without the stdio routes when a kernel older than them answers
 * EINVAL, and EACCES, files that did not verify, read as ENOEXEC.
 *
 * One with no certificate goes as the tool form when this process is
 * rooted, the one form a rooted process is not refused
 * (src/security/local_build/start_rule.rs): MkFileRoot of this process with
 * an empty buffer answers 0 for not rooted and ERANGE for rooted; any other
 * answer is the errno of the start, with no request made. MkFileRoot needs
 * IPC, so without it nothing is asked. Not rooted, the ENOENT of the
 * certificate stays the answer, as any other read error of it does always.
 * The tool form carries <base>.elf, else the file at the path, the working
 * directory of the child as the root in the manifest field, the bits of the
 * local ceiling held as the caps, and TOOL_FORM beside the routes. Asked
 * once, its refusal is returned as the kernel gives it: a request without
 * the routes would clear the form bit too and ask the copy form.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "fd.h"
#include "spawn_nonos.h"

/* Capability::IPC, which MkFileRoot needs (abi/syscalls.toml desc.MFRT). */
#define CAP_IPC (1ULL << 3)
/* security::local_build::rules_admit::LOCAL_CEILING: CoreExec, IPC, Memory
 * and FileSystem. */
#define LOCAL_CEILING ((1ULL << 0) | (1ULL << 3) | (1ULL << 4) | (1ULL << 6))
/* src/syscall/microkernel/proc_spawn/form.rs TOOL_FORM. */
#define TOOL_FORM (1u << 9)

struct spawn_request {
	uint64_t elf_ptr, cert_ptr, manifest_ptr, trailer_ptr, requested_caps, args_ptr;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, args_len, reserved;
};

#define sys(n, a, b, c) __nonos_file_syscall(n, a, b, c, 0, 0, 0, &handled)
/* The whole file at base followed by ext into memory; 0 or an errno. */
static int read_all(const char *base, const char *ext, unsigned char **out, uint32_t *len)
{
	char path[NONOS_PATH_MAX + 32];
	int handled;
	snprintf(path, sizeof path, "%s%s", base, ext);
	long fd = sys(SYS_openat, AT_FDCWD, (long)path, O_RDONLY | O_CLOEXEC);
	if (fd < 0) return -fd;
	struct stat st;
	long rc = sys(SYS_fstat, fd, (long)&st, 0);
	if (rc < 0 || st.st_size > UINT32_MAX || st.st_size <= 0) {
		sys(SYS_close, fd, 0, 0);
		return rc < 0 ? -rc : st.st_size <= 0 ? ENOEXEC : E2BIG;
	}
	unsigned char *buf = malloc(st.st_size);
	if (!buf) { sys(SYS_close, fd, 0, 0); return ENOMEM; }
	size_t got = 0;
	while (got < (size_t)st.st_size) {
		long r = sys(SYS_read, fd, (long)(buf + got), st.st_size - got);
		if (r <= 0) { free(buf); sys(SYS_close, fd, 0, 0); return r < 0 ? -r : EIO; }
		got += r;
	}
	sys(SYS_close, fd, 0, 0);
	*out = buf;
	*len = got;
	return 0;
}

/* 1 rooted, 0 not, or the negative errno of MkFileRoot. */
static long rooted(void)
{
	if (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_IPC, 0, 0, 0, 0) != 1) return 0;
	long r = __nonos_trap(MK_FILE_ROOT, __nonos_pid, 0, 0, 0, 0, 0);
	if (r == -ERANGE) return 1;
	return r > 0 ? -EIO : r;
}

#define spawn(req) __nonos_trap(MK_PROC_SPAWN, (long)(req), 0, 0, 0, 0, 0)
hidden long __nonos_spawn_send(const char *base, const char *root, uint32_t *routes, const char *blob, size_t blen)
{
	unsigned char *f[4] = { 0 };     /* elf, cert, manifest, trailer */
	uint32_t n[4] = { 0 };
	struct spawn_request req = { .args_ptr = (uintptr_t)blob, .args_len = blen, .reserved = *routes };
	long pid, r, rc = read_all(base, ".nonos_id_cert.bin", &f[1], &n[1]);
	int tool = 0;
	if (!rc && !(rc = read_all(base, ".elf", &f[0], &n[0])) && !(rc = read_all(base, ".manifest.bin", &f[2], &n[2])))
		rc = read_all(base, ".zk_trailer.bin", &f[3], &n[3]);
	if (rc == ENOENT && !f[1] && (r = rooted()) != 0) {
		tool = 1;
		if (r < 0) rc = -r;
		else if ((rc = read_all(base, ".elf", &f[0], &n[0])) == ENOENT) rc = read_all(base, "", &f[0], &n[0]);
		for (int b = 0; r > 0 && b < 64; b++)
			if ((LOCAL_CEILING >> b & 1) && __nonos_trap(MK_CAP_CHECK, __nonos_pid, 1L << b, 0, 0, 0, 0) == 1)
				req.requested_caps |= 1ULL << b;
		req.reserved |= TOOL_FORM;
	}
	req.elf_ptr = (uintptr_t)f[0], req.elf_len = n[0];
	req.cert_ptr = (uintptr_t)f[1], req.cert_len = n[1];
	req.manifest_ptr = (uintptr_t)f[2], req.manifest_len = n[2];
	req.trailer_ptr = (uintptr_t)f[3], req.trailer_len = n[3];
	if (tool) req.manifest_ptr = (uintptr_t)root, req.manifest_len = strlen(root);
	if (rc) {
		pid = -rc;
	} else if ((pid = spawn(&req)) == -EINVAL && *routes && !tool) {
		/* A kernel without the routes: the signed form without them. */
		req.reserved = *routes = 0;
		pid = spawn(&req);
	}
	if (!rc && !tool && pid == -EACCES) pid = -ENOEXEC;   /* the files did not verify */
	for (int i = 0; i < 4; i++) free(f[i]);
	return pid;
}
