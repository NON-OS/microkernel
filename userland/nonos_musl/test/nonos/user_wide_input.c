/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One message of a mebibyte on the standard input of a child, read in
 * pieces far shorter than it. The child is sh, which runs its standard
 * input a line at a time until it ends (userland/capsule_sh), started by
 * its path, /bin/sh: posix_spawnp looks a bare name up under /capsules
 * alone (nonos_musl overlay/src/nonos/spawn.c), where no sh is laid, and
 * the test failed there with "sh did not start". The parent
 * hands the whole script to the kernel in one MkProcInput, so each read
 * of the child takes the front of that one message and leaves the rest
 * first in line (src/ipc/nonos_inbox/take.rs). Line i of the script is
 * `test "$n" = <i-1> && n=<i>`, so one byte lost, doubled or out of order
 * stops the count, and the last line says how far it came only if it came
 * all the way. A call the kernel cannot take yet, its queue full or its
 * heap short (EBUSY, ENOMEM), is made again after a pause, as the Terminal
 * makes it again; the line after says how many times. The name sorts
 * after the other tests of NONOS itself, so a boot starts the runner at
 * it by index (wide-input.steps). Elsewhere, as in the Linux baseline,
 * there is no such call and it passes having checked nothing.
 */
#include <errno.h>
#include <fcntl.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
#include "test.h"
#include "../../overlay/src/nonos/nonos.h"

#define NAME "nonos/user_wide_input"
#define WIDE (1 << 20)
#define LAST_TRY_MS 60000

extern char **environ;

#define CHECK(c, ...) do { if (!(c)) { t_error("FAIL " NAME ": " __VA_ARGS__); goto out; } } while (0)

/* The script: a count kept by every line, padded with empty lines, which
 * sh skips, to exactly WIDE bytes. The last count it holds is returned. */
static long script(char *s)
{
	const char *last = "test \"$n\" = %07ld && echo WIDE-INPUT-OK %07ld\n";
	size_t at = (size_t)snprintf(s, WIDE, "n=0000000\n");
	long i = 0;
	char line[64];
	for (;;) {
		int l = snprintf(line, sizeof line, "test \"$n\" = %07ld && n=%07ld\n", i, i + 1);
		if (at + (size_t)l + 64 > WIDE) break;
		memcpy(s + at, line, (size_t)l);
		at += (size_t)l;
		i++;
	}
	at += (size_t)snprintf(s + at, WIDE - at, last, i, i);
	memset(s + at, '\n', WIDE - at);
	return i;
}

static void pause_ms(long ms)
{
	struct timespec t = { ms / 1000, (ms % 1000) * 1000000 };
	nanosleep(&t, 0);
}

int main(void)
{
	struct utsname u;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) return t_status;
	int in[2] = { -1, -1 }, out[2] = { -1, -1 };
	pid_t pid = -1;
	char *s = malloc(WIDE), got[256];
	CHECK(s, "no room for the script\n");
	long count = script(s);
	CHECK(pipe(in) == 0 && pipe(out) == 0, "no pipes: %s\n", strerror(errno));
	posix_spawn_file_actions_t fa;
	posix_spawn_file_actions_init(&fa);
	posix_spawn_file_actions_adddup2(&fa, in[0], 0);
	posix_spawn_file_actions_adddup2(&fa, out[1], 1);
	char *argv[] = { "sh", 0 };
	int rc = posix_spawn(&pid, "/bin/sh", &fa, 0, argv, environ);
	posix_spawn_file_actions_destroy(&fa);
	CHECK(rc == 0, "sh did not start: %s\n", strerror(rc));
	close(in[0]); in[0] = -1;
	close(out[1]); out[1] = -1;

	/* The whole script in one message, made again while the kernel says
	 * it cannot take it yet. */
	long refused = 0, waited = 0, put;
	for (;;) {
		put = __nonos_trap(MK_PROC_INPUT, pid, (long)s, WIDE, 0, 0, 0);
		if ((put != -EBUSY && put != -ENOMEM) || waited >= LAST_TRY_MS) break;
		refused++;
		pause_ms(10);
		waited += 10;
	}
	CHECK(put == WIDE, "MkProcInput of %d bytes gave %ld after %ld refusals\n", WIDE, put, refused);
	/* Closing the write end ends the input of the child (pipe.c). */
	close(in[1]); in[1] = -1;

	/* What sh says, to its end: only the last line, and nothing it could
	 * not run. */
	char want[64];
	snprintf(want, sizeof want, "WIDE-INPUT-OK %07ld\n", count);
	size_t have = 0;
	int stray = 0;
	for (;;) {
		ssize_t r = read(out[0], got + have, sizeof got - 1 - have);
		if (r <= 0) break;
		have += (size_t)r;
		if (have == sizeof got - 1) { stray = 1; have = 0; }
	}
	got[have] = 0;
	int status = 0;
	CHECK(waitpid(pid, &status, 0) == pid, "no exit of sh: %s\n", strerror(errno));
	pid = -1;
	CHECK(!stray && !strcmp(got, want), "sh said \"%s\", not \"%.*s\"\n", got, (int)strlen(want) - 1, want);
	CHECK(WIFEXITED(status) && WEXITSTATUS(status) == 0, "sh ended with status %#x\n", status);
	printf(NAME ": %d bytes in one message, %ld lines counted, %ld refusals first\n", WIDE, count, refused);
out:
	if (pid > 0) waitpid(pid, 0, 0);
	for (int i = 0; i < 2; i++) {
		if (in[i] >= 0) close(in[i]);
		if (out[i] >= 0) close(out[i]);
	}
	free(s);
	return t_status;
}
