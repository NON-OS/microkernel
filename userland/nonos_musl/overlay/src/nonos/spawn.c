/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * posix_spawn: a signed program started as the child of this process with
 * MkProcSpawn, the Command of the call Rust std makes on NONOS.
 *
 * A program is named by its store path, with or without ".elf", or for
 * posix_spawnp by a bare name looked up under /capsules. Its four signed
 * files (.elf, .nonos_id_cert.bin, .manifest.bin, .zk_trailer.bin) are read
 * and handed to the kernel, which verifies them as any capsule load and
 * bounds the child inside the capabilities of this process. Spawning needs
 * ProcessSpawn; a process without it gets EPERM and never makes the call,
 * since the kernel ends a capsule that calls outside its manifest.
 *
 * The child gets its argument vector, working directory and environment in
 * the nonos-start/1 header crt1.c reads. It inherits no descriptors: a
 * The streams of NONOS program are its stdin and one output stream, stdout and
 * stderr together, each with a route MkProcSpawn sets (the kernel
 * process::stdio_route). So the file actions are read as what they make of
 * the child descriptors 0, 1 and 2:
 *
 *   stdin   the read end of a pipe: the writes of the parent to that pipe go to the
 *           child (MkProcInput), and closing it ends the input of the child. This
 *           the stdin of process, or /dev/tty: the child reads what this
 *           process would, the Terminal shared as a Unix child shares it
 *           (route Parent). /dev/null or closed: end of input at once.
 *   stdout  the write end of a pipe: reading that pipe reads the child output
 *           (MkProcOutput), and a child that gets ahead of its reader waits
 *           instead of losing output (route Pipe). This process stdout, or
 *           /dev/tty: the child writes where this process does, as it writes
 *           (route Parent). /dev/null or closed: nowhere (route Null).
 *   stderr  the same stream as stdout. A separate pipe for it reads end of
 *           file once its other ends are closed: nothing is written to it.
 *
 * A kernel older than the routes refuses any of them (EINVAL); the spawn is
 * then made without, and this process copies or drops the child output
 * itself while it waits for the child, as before the routes.
 *
 * A file, a socket or the pipe of another child as one of those streams needs a
 * relay this library does not have: posix_spawn fails with ENOTSUP rather
 * than drop the stream. Actions on descriptors above 2 are checked and
 * performed (an open can create a file) but give the child nothing.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include "lock.h"
#include "nonos.h"
#include "fd.h"
#include "spawn_nonos.h"

/* Capability::ProcessSpawn (userland/platform/nonos_manifest caps/bit.rs). */
#define CAP_PROCESS_SPAWN (1ULL << 44)
/* The kernel bound on the start blob (ARGV_BYTES_MAX). */
#define START_MAX 4096
#define OUT_CHUNK 4096
#define MSOW_CHUNK 240

/* The reserved word of MkProcSpawn: stdout route in bits 0-1, stdin in 4-5
 * (process::stdio_route). */
enum { OUT_OWN = 0, OUT_PIPE = 1, OUT_PARENT = 2, OUT_NULL = 3 };
enum { IN_OWN = 0, IN_PARENT = 1 << 4 };

extern char **__environ;

/* --------------------------------------------------- children output */

enum { DRAIN_NONE, DRAIN_COPY, DRAIN_DROP };

#define MAX_CHILDREN 64      /* the kernel limit of live children */
static volatile int kids_lock[1];
static struct { uint32_t pid; int drain; } kids[MAX_CHILDREN];

static void kid_add(uint32_t pid, int drain)
{
	LOCK(kids_lock);
	for (int i = 0; i < MAX_CHILDREN; i++)
		if (!kids[i].pid) { kids[i].pid = pid; kids[i].drain = drain; break; }
	UNLOCK(kids_lock);
}

static int kid_drain(uint32_t pid)
{
	int d = DRAIN_NONE;
	LOCK(kids_lock);
	for (int i = 0; i < MAX_CHILDREN; i++)
		if (kids[i].pid == pid) { d = kids[i].drain; break; }
	UNLOCK(kids_lock);
	return d;
}

/* Copy or drop what the child has written so far; 1 if this child output
 * is drained here at all (so a waiter should come back to it). */
hidden int __nonos_spawn_pump(int pid)
{
	int d = kid_drain(pid);
	if (d == DRAIN_NONE) return 0;
	unsigned char buf[OUT_CHUNK];
	for (;;) {
		long n = __nonos_trap(MK_PROC_OUTPUT, pid, (long)buf, sizeof buf, 0, 0, 0);
		if (n <= 0) break;
		for (long at = 0; d == DRAIN_COPY && at < n; at += MSOW_CHUNK)
			__nonos_trap(MK_STDOUT_WRITE, (long)(buf + at), n - at < MSOW_CHUNK ? n - at : MSOW_CHUNK, 0, 0, 0, 0);
	}
	return 1;
}

/* The child has been reaped: forget it once its last output is out. */
hidden void __nonos_spawn_reaped(int pid)
{
	__nonos_spawn_pump(pid);
	LOCK(kids_lock);
	for (int i = 0; i < MAX_CHILDREN; i++)
		if (kids[i].pid == (uint32_t)pid) kids[i].pid = 0;
	UNLOCK(kids_lock);
}

/* --------------------------------------------------------------- files */

static long sys(long n, long a, long b, long c, long d)
{
	int handled;
	return __nonos_file_syscall(n, a, b, c, d, 0, 0, &handled);
}

/* A whole store file into memory; 0 or an errno. */
static int read_all(const char *path, unsigned char **out, uint32_t *len)
{
	long fd = sys(SYS_openat, AT_FDCWD, (long)path, O_RDONLY | O_CLOEXEC, 0);
	if (fd < 0) return -fd;
	struct stat st;
	long rc = sys(SYS_fstat, fd, (long)&st, 0, 0);
	if (rc < 0 || st.st_size > UINT32_MAX || st.st_size <= 0) {
		sys(SYS_close, fd, 0, 0, 0);
		return rc < 0 ? -rc : st.st_size <= 0 ? ENOEXEC : E2BIG;
	}
	unsigned char *buf = malloc(st.st_size);
	if (!buf) { sys(SYS_close, fd, 0, 0, 0); return ENOMEM; }
	size_t got = 0;
	while (got < (size_t)st.st_size) {
		long r = sys(SYS_read, fd, (long)(buf + got), st.st_size - got, 0);
		if (r <= 0) { free(buf); sys(SYS_close, fd, 0, 0, 0); return r < 0 ? -r : EIO; }
		got += r;
	}
	sys(SYS_close, fd, 0, 0, 0);
	*out = buf;
	*len = got;
	return 0;
}

/* ------------------------------------------------- the child streams */

struct model {
	struct nonos_ofd *fd[3];         /* what the 0, 1 of the child, 2 would be; 0: closed */
	char cwd[NONOS_PATH_MAX + 1];
	unsigned char closed_hi[NONOS_FD_MAX];   /* descriptors above 2 an action closed */
};

static void ref(struct nonos_ofd *o) { if (o) __atomic_fetch_add(&o->refs, 1, __ATOMIC_RELAXED); }

static void model_free(struct model *m)
{
	for (int i = 0; i < 3; i++) if (m->fd[i]) __nonos_ofd_put(m->fd[i]);
}

/* What descriptor fd stands for in the child as the actions have made it
 * so far, with a reference; 0 and EBADF when it is closed or was never
 * open. */
static int model_get(struct model *m, int fd, struct nonos_ofd **o)
{
	if (fd < 0 || fd >= NONOS_FD_MAX) return EBADF;
	if (fd < 3) {
		if (!m->fd[fd]) return EBADF;
		ref(m->fd[fd]);
		*o = m->fd[fd];
		return 0;
	}
	if (m->closed_hi[fd] || !(*o = __nonos_fd_get(fd))) return EBADF;
	return 0;
}

static void model_set(struct model *m, int fd, struct nonos_ofd *o)
{
	if (fd < 3) {
		if (m->fd[fd]) __nonos_ofd_put(m->fd[fd]);
		m->fd[fd] = o;
	} else {
		m->closed_hi[fd] = !o;
		if (o) __nonos_ofd_put(o);
	}
}

static int model_chdir(struct model *m, const char *path)
{
	char joined[2 * (NONOS_PATH_MAX + 1)], abs[NONOS_PATH_MAX + 1];
	if (strlen(path) > NONOS_PATH_MAX) return ENAMETOOLONG;
	if (path[0] == '/') strcpy(joined, path);
	else if (snprintf(joined, sizeof joined, "%s/%s", m->cwd, path) >= (int)sizeof joined) return ENAMETOOLONG;
	int rc = __nonos_resolve(AT_FDCWD, joined, abs);
	if (rc) return -rc;
	struct stat st;
	long r = sys(SYS_newfstatat, AT_FDCWD, (long)abs, (long)&st, 0);
	if (r < 0) return -r;
	if (!S_ISDIR(st.st_mode)) return ENOTDIR;
	strcpy(m->cwd, abs);
	return 0;
}

static int apply(struct model *m, const struct nonos_spawn_action *a)
{
	struct nonos_ofd *o;
	int rc;
	switch (a->cmd) {
	case NONOS_SPAWN_CLOSE:
		if ((rc = model_get(m, a->fd, &o))) return rc;
		__nonos_ofd_put(o);
		model_set(m, a->fd, 0);
		return 0;
	case NONOS_SPAWN_DUP2:
		if ((rc = model_get(m, a->srcfd, &o))) return rc;
		if (a->fd < 0 || a->fd >= NONOS_FD_MAX) { __nonos_ofd_put(o); return EBADF; }
		model_set(m, a->fd, o);
		return 0;
	case NONOS_SPAWN_OPEN: {
		/* Opened here, so its effects (a file created, truncated) happen
		 * as the child open would make them, relative to its cwd. */
		char joined[2 * (NONOS_PATH_MAX + 1)];
		if (a->path[0] == '/') snprintf(joined, sizeof joined, "%s", a->path);
		else snprintf(joined, sizeof joined, "%s/%s", m->cwd, a->path);
		long fd = sys(SYS_openat, AT_FDCWD, (long)joined, a->oflag | O_CLOEXEC, a->mode);
		if (fd < 0) return -fd;
		o = __nonos_fd_get(fd);
		sys(SYS_close, fd, 0, 0, 0);
		if (!o) return EBADF;
		if (a->fd < 0 || a->fd >= NONOS_FD_MAX) { __nonos_ofd_put(o); return EBADF; }
		model_set(m, a->fd, o);
		return 0;
	}
	case NONOS_SPAWN_CHDIR:
		return model_chdir(m, a->path);
	case NONOS_SPAWN_FCHDIR:
		if ((rc = model_get(m, a->fd, &o))) return rc;
		rc = o->kind == K_DIR ? (strcpy(m->cwd, o->path), 0) : ENOTDIR;
		__nonos_ofd_put(o);
		return rc;
	default:
		return EINVAL;
	}
}

/* ------------------------------------------------------- the start blob */

static int put_word(char *blob, size_t *at, const char *a, const char *b)
{
	size_t la = strlen(a), lb = b ? strlen(b) : 0;
	if (*at + la + lb + 1 > START_MAX) return E2BIG;
	memcpy(blob + *at, a, la);
	if (b) memcpy(blob + *at + la, b, lb);
	*at += la + lb;
	blob[(*at)++] = 0;
	return 0;
}

static int start_blob(char *blob, size_t *len, const char *cwd, char *const argv[], char *const envp[])
{
	size_t at = 0;
	int rc;
	if ((rc = put_word(blob, &at, "\001nonos-start/1", 0))) return rc;
	if ((rc = put_word(blob, &at, "cwd=", cwd))) return rc;
	for (char *const *e = envp; e && *e; e++)
		if ((rc = put_word(blob, &at, "env=", *e))) return rc;
	if ((rc = put_word(blob, &at, "\001", 0))) return rc;
	for (char *const *v = argv; v && *v; v++)
		if ((rc = put_word(blob, &at, *v, 0))) return rc;
	/* No NUL after the last word, as the blobs of the kernel are built. */
	*len = at - 1;
	return 0;
}

/* ------------------------------------------------------------- spawning */

struct spawn_request {
	uint64_t elf_ptr, cert_ptr, manifest_ptr, trailer_ptr, requested_caps, args_ptr;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, args_len, reserved;
};

static int program_base(const char *path, int search, char base[NONOS_PATH_MAX + 1])
{
	char named[NONOS_PATH_MAX + 1];
	if (!*path) return ENOENT;
	if (search && !strchr(path, '/')) {
		if (snprintf(named, sizeof named, "/capsules/%s", path) >= (int)sizeof named) return ENAMETOOLONG;
		path = named;
	}
	int rc = __nonos_resolve(AT_FDCWD, path, base);
	if (rc) return -rc;
	size_t l = strlen(base);
	if (l > 4 && !strcmp(base + l - 4, ".elf")) base[l - 4] = 0;
	return 0;
}

hidden int __nonos_spawn(pid_t *res, const char *path, int search,
                         const struct nonos_spawn_action *acts, int nacts, int attr_flags,
                         char *const argv[], char *const envp[])
{
	static const char *const ext[4] = { ".elf", ".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin" };
	unsigned char *file[4] = { 0 };
	uint32_t flen[4] = { 0 };
	struct model m = { 0 };
	char base[NONOS_PATH_MAX + 1], name[NONOS_PATH_MAX + 32];
	int rc;

	/* No process groups, sessions or scheduling classes to put a child in;
	 * signal masks and defaults are kept, with nothing to deliver. */
	if (attr_flags & (POSIX_SPAWN_SETPGROUP | POSIX_SPAWN_SETSID |
	                  POSIX_SPAWN_SETSCHEDULER | POSIX_SPAWN_SETSCHEDPARAM)) return ENOTSUP;
	if (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_PROCESS_SPAWN, 0, 0, 0, 0) != 1) return EPERM;
	if ((rc = program_base(path, search, base))) return rc;

	/* The descriptors of the child start as the 0, 1 of this process and 2, less any
	 * closed on exec; the actions then make what they make of them. */
	for (int i = 0; i < 3; i++)
		if (sys(SYS_fcntl, i, F_GETFD, 0, 0) == 0) m.fd[i] = __nonos_fd_get(i);
	long cr = sys(SYS_getcwd, (long)m.cwd, sizeof m.cwd, 0, 0);
	if (cr < 0) { model_free(&m); return -cr; }
	for (int i = 0; i < nacts; i++)
		if ((rc = apply(&m, &acts[i]))) { model_free(&m); return rc; }

	struct nonos_ofd *in = m.fd[0], *out = m.fd[1], *err = m.fd[2];
	int drain;                /* without the routes: what this process does with the output */
	uint32_t routes;
	if (in && in->kind != K_STDIN && in->kind != K_TTY && !__nonos_is_dev_null(in) && in->kind != K_PIPE_R) rc = ENOTSUP;
	routes = in && (in->kind == K_STDIN || in->kind == K_TTY) ? IN_PARENT : IN_OWN;
	if (!out || __nonos_is_dev_null(out)) { drain = DRAIN_DROP; routes |= OUT_NULL; }
	else if (out->kind == K_STDOUT || out->kind == K_TTY) { drain = DRAIN_COPY; routes |= OUT_PARENT; }
	else if (out->kind == K_PIPE_W) { drain = DRAIN_NONE; routes |= OUT_PIPE; }
	else rc = ENOTSUP;
	if (err && err != out && err->kind != K_STDOUT && err->kind != K_TTY && !__nonos_is_dev_null(err)
	    && err->kind != K_PIPE_W) rc = ENOTSUP;
	if (rc) { model_free(&m); return rc; }

	char blob[START_MAX];
	size_t blen;
	if ((rc = start_blob(blob, &blen, m.cwd, argv, envp ? envp : __environ))) { model_free(&m); return rc; }
	for (int i = 0; i < 4 && !rc; i++) {
		snprintf(name, sizeof name, "%s%s", base, ext[i]);
		rc = read_all(name, &file[i], &flen[i]);
	}
	if (!rc) {
		struct spawn_request req = {
			.elf_ptr = (uintptr_t)file[0], .cert_ptr = (uintptr_t)file[1],
			.manifest_ptr = (uintptr_t)file[2], .trailer_ptr = (uintptr_t)file[3],
			.requested_caps = 0, .args_ptr = (uintptr_t)blob,
			.elf_len = flen[0], .cert_len = flen[1], .manifest_len = flen[2],
			.trailer_len = flen[3], .args_len = blen, .reserved = routes,
		};
		long pid = __nonos_trap(MK_PROC_SPAWN, (long)&req, 0, 0, 0, 0, 0);
		if (pid == -EINVAL && routes) {
			/* A kernel without the routes: spawn without them. */
			req.reserved = routes = 0;
			pid = __nonos_trap(MK_PROC_SPAWN, (long)&req, 0, 0, 0, 0, 0);
		}
		if (pid < 0) rc = pid == -EACCES ? ENOEXEC : -pid;   /* EACCES: the files did not verify */
		else {
			if (in && in->kind == K_PIPE_R) __nonos_pipe_to_child(in->pipe, pid);
			else if (!(routes & IN_PARENT))
				__nonos_trap(MK_PROC_INPUT, pid, 0, 0, 0, 0, 0);    /* end of input at once */
			if (out && out->kind == K_PIPE_W) __nonos_pipe_from_child(out->pipe, pid);
			/* With a route, the kernel takes the output where it goes. */
			kid_add(pid, routes ? DRAIN_NONE : drain);
			if (res) *res = pid;
		}
	}
	for (int i = 0; i < 4; i++) free(file[i]);
	model_free(&m);
	return rc;
}
