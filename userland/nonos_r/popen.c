/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The streams of a started program on NONOS (proc.c says how R starts
 * one): R_nonos_popen as popen, R_nonos_pclose as pclose, each stream kept
 * with its process. A refused start is an empty stream (/dev/null) with no
 * process, whose R_nonos_pclose gives status 127. build.sh and
 * suite/host.sh copy this file to src/unix/nonos_popen.c of the R tree.
 */
#ifdef HAVE_CONFIG_H
#include <config.h>
#endif
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/types.h>
#include <unistd.h>

int R_nonos_spawn(const char *cmd, int child_end, int parent_end, int to, int quiet_in, int group, int sigreset);
int R_nonos_wait(int pid);
void R_nonos_set_refused(int on);

/* The streams of R_nonos_popen: the process behind each, 0 when refused. */
struct started { FILE *fp; pid_t pid; struct started *next; };
static struct started *open_streams;

/* A new entry for fp (NULL when out of memory, fp then closed). */
static FILE *keep(FILE *fp, pid_t pid)
{
	struct started *s = fp ? malloc(sizeof *s) : NULL;
	if (!s) {
		if (fp) fclose(fp);
		if (pid > 0) R_nonos_wait(pid);
		errno = fp ? ENOMEM : errno;
		return NULL;
	}
	*s = (struct started){ fp, pid, open_streams };
	open_streams = s;
	return fp;
}

/* The empty stream of a refused start: reads end at once, writes go nowhere. */
FILE *R_nonos_popen_refused(const char *type)
{
	R_nonos_set_refused(1);
	return keep(fopen("/dev/null", type[0] == 'w' ? "w" : "r"), 0);
}

int R_nonos_is_refused(FILE *fp)
{
	for (struct started *s = open_streams; s; s = s->next)
		if (s->fp == fp) return s->pid == 0;
	return 0;
}

FILE *R_nonos_popen(const char *cmd, const char *type)
{
	int p[2], rd = type && type[0] == 'r' && !type[1];
	if (!type || type[1] || (type[0] != 'r' && type[0] != 'w')) { errno = EINVAL; return NULL; }
	if (pipe(p)) return NULL;
	int pid = R_nonos_spawn(cmd, p[rd ? 1 : 0], p[rd ? 0 : 1], rd ? 1 : 0, 0, 0, 0);
	close(p[rd ? 1 : 0]);
	if (pid < 0) {
		close(p[rd ? 0 : 1]);
		return R_nonos_popen_refused(type);
	}
	FILE *fp = fdopen(p[rd ? 0 : 1], type);
	if (!fp) close(p[rd ? 0 : 1]);
	return keep(fp, pid);
}

/* The status of the stream R_nonos_popen gave: as pclose gives it, and
 * 127 (as a wait status) for a refused start. */
int R_nonos_pclose(FILE *fp)
{
	for (struct started **at = &open_streams; *at; at = &(*at)->next) {
		struct started *s = *at;
		if (s->fp != fp) continue;
		*at = s->next;
		int closed = fclose(fp), ws = s->pid > 0 ? R_nonos_wait(s->pid) : 127 << 8;
		R_nonos_set_refused(s->pid == 0);
		free(s);
		return closed && ws >= 0 ? -1 : ws;
	}
	errno = ECHILD;
	return -1;
}
