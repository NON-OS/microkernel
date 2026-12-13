/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * How R starts a program on NONOS: one posix_spawn of /bin/sh -c CMD,
 * never fork. port.sh copies this file and popen.c to src/unix of the R
 * tree (nonos_proc.c, nonos_popen.c) and applies proc-main.patch,
 * proc-unix.patch and proc-pipe.patch, which route R_popen and R_system
 * of src/main/sysutils.c, the timeout and process group variants and
 * do_system of src/unix/sys-unix.c and the pipes of the PostScript device
 * here, and make R_CleanTempDir of src/main/platform.c remove the
 * temporary directory with R_unlink in this process, starting no rm. NONOS
 * has no fork (the C library answers ENOSYS); posix_spawn of the C library
 * starts a signed program of the store or refuses (EPERM without
 * ProcessSpawn, ENOENT for a program the store does not carry). NONOS has
 * no process groups: the C library refuses a start into its own group with
 * ENOTSUP (overlay/src/nonos/spawn.c), and the group variants then start
 * the program in the group of R, as spawn_sh says. A refused
 * start is a program that ended with status 127 and printed nothing: no R
 * error, an empty stream for popen (popen.c), and R_nonos_refused true, so
 * that system(intern = TRUE) gives an empty result with status 127 and
 * Sys.which answers "".
 */
#ifdef HAVE_CONFIG_H
#include <config.h>
#endif
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

extern char **environ;

static int last_refused;

/* Whether the last start was refused (popen.c sets it for a stream). */
int R_nonos_refused(void) { return last_refused; }
void R_nonos_set_refused(int on) { last_refused = on; }

/* posix_spawn of /bin/sh -c cmd; the child of a timeout variant (sigreset)
 * starts as the fork of the release made it: SIGCHLD unblocked, SIGTTIN and
 * SIGTTOU at their default. In its own process group when group, and in
 * the group of R where the C library has none (ENOTSUP, as on NONOS). */
static int spawn_sh(pid_t *pid, const char *cmd, const posix_spawn_file_actions_t *fa, int group, int sigreset)
{
	char sh[] = "sh", c[] = "-c";
	char *argv[] = { sh, c, (char *)cmd, NULL };
	posix_spawnattr_t at;
	sigset_t mask, dfl;
	short flags = group ? POSIX_SPAWN_SETPGROUP : 0;
	int rc = posix_spawnattr_init(&at);
	if (rc) return rc;
	if (sigreset) {
		sigprocmask(SIG_BLOCK, NULL, &mask);
		sigdelset(&mask, SIGCHLD);
		sigemptyset(&dfl);
		sigaddset(&dfl, SIGTTIN);
		sigaddset(&dfl, SIGTTOU);
		posix_spawnattr_setsigmask(&at, &mask);
		posix_spawnattr_setsigdefault(&at, &dfl);
		flags |= POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF;
	}
	posix_spawnattr_setpgroup(&at, 0);
	posix_spawnattr_setflags(&at, flags);
	rc = posix_spawn(pid, "/bin/sh", fa, &at, argv, environ);
	if (rc == ENOTSUP && group) {
		posix_spawnattr_setflags(&at, flags & ~POSIX_SPAWN_SETPGROUP);
		rc = posix_spawn(pid, "/bin/sh", fa, &at, argv, environ);
	}
	posix_spawnattr_destroy(&at);
	return rc;
}

/* /bin/sh -c cmd with child_end as its descriptor to (0 or 1) when
 * child_end >= 0, standard input /dev/null when quiet_in, group and
 * sigreset as spawn_sh takes them. The pid, or -1 when the start is
 * refused. The caller closes child_end, refused or not. */
int R_nonos_spawn(const char *cmd, int child_end, int parent_end, int to, int quiet_in, int group, int sigreset)
{
	posix_spawn_file_actions_t fa;
	pid_t pid = -1;
	int rc = posix_spawn_file_actions_init(&fa);
	if (rc) { errno = rc; return last_refused = 1, -1; }
	/* The end R keeps is never the child: no later child holds it open. */
	if (parent_end >= 0) fcntl(parent_end, F_SETFD, FD_CLOEXEC);
	if (child_end >= 0) {
		posix_spawn_file_actions_adddup2(&fa, child_end, to);
		if (child_end != to) posix_spawn_file_actions_addclose(&fa, child_end);
	}
	if (quiet_in && to != 0) posix_spawn_file_actions_addopen(&fa, 0, "/dev/null", O_RDONLY, 0);
	rc = spawn_sh(&pid, cmd, &fa, group, sigreset);
	posix_spawn_file_actions_destroy(&fa);
	last_refused = rc != 0;
	if (rc) { errno = rc; return -1; }
	return pid;
}

/* The status of process pid as waitpid gives it, -1 with errno when lost. */
int R_nonos_wait(int pid)
{
	int ws = 0;
	while (waitpid(pid, &ws, 0) < 0)
		if (errno != EINTR) return -1;
	return ws;
}

/* As system(): the wait status, 127 as a wait status for a refused start. */
int R_nonos_system(const char *cmd)
{
	if (!cmd) return 1;
	int pid = R_nonos_spawn(cmd, -1, -1, 0, 0, 0, 0);
	return pid < 0 ? 127 << 8 : R_nonos_wait(pid);
}
