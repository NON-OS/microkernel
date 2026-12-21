/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * erl: the NONOS BEAM emulator started as `erl ARGS` starts it, with the
 * arguments erlexec of the release would give it, as erl_main.c of the
 * release starts it. ERL_ROOT names the root native.sh lays out: bin/ with
 * start_clean.boot, lib/ with kernel, stdlib and compiler, and inetrc,
 * which has the kernel read names from the hosts file alone, as
 * erlang-test has it (suite/inetrc), so no inet_gethost is asked for.
 * There is no erlexec, which would start the emulator as a process of its
 * own, and no erl_child_setup, so no port program is started (calls.md).
 * Every argument goes to init as a plain argument: -noshell, -eval, -s,
 * -run, -pa and the like. Emulator flags (+S and the like) are fixed here,
 * as the flags of erlang-test are (suite/runner.c).
 */
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Of the emulator (erts/emulator/sys/unix/erl_main.c of the release). */
void sys_init_signal_stack(void);
void erl_start(int argc, char **argv);

/* Ctrl-C ends the emulator, with no break menu to read; the literal area
 * is 64 MiB of address space, not the 1 GiB of the default, as NONOS
 * maps every page of a reservation; no scheduler spins while it waits. */
static const char *const emu_flags[] = {
	"-Bd", "-MIscs", "64", "-sbwt", "none", "-sbwtdcpu", "none", "-sbwtdio", "none",
};
#define N_EMU (sizeof emu_flags / sizeof emu_flags[0])
#define N_FIXED 16
#define MAX_ARGS 64
#define ROOT_MAX 200

int main(int argc, char **argv)
{
	const char *root = getenv("ERL_ROOT");
	char bin[ROOT_MAX + 8], boot[ROOT_MAX + 24], rc[ROOT_MAX + 16];
	char *args[1 + N_EMU + N_FIXED + MAX_ARGS + 1];
	int n = 0;
	if (!root || root[0] != '/') {
		fprintf(stderr, "erl: ERL_ROOT must name the root of the layout, an absolute path\n");
		return 2;
	}
	if (strlen(root) > ROOT_MAX) {
		fprintf(stderr, "erl: ERL_ROOT is longer than %d bytes\n", ROOT_MAX);
		return 2;
	}
	if (argc - 1 > MAX_ARGS) {
		fprintf(stderr, "erl: %d arguments, more than %d\n", argc - 1, MAX_ARGS);
		return 2;
	}
	snprintf(bin, sizeof bin, "%s/bin", root);
	snprintf(boot, sizeof boot, "%s/bin/start_clean", root);
	snprintf(rc, sizeof rc, "\"%s/inetrc\"", root);
	if (setenv("BINDIR", bin, 1)) {
		fprintf(stderr, "erl: BINDIR not set: %s\n", strerror(errno));
		return 2;
	}
	const char *home = getenv("HOME");
	if (!home || !home[0]) home = root;
	args[n++] = argv[0];
	for (size_t i = 0; i < N_EMU; i++) args[n++] = (char *)emu_flags[i];
	const char *fixed[N_FIXED] = {
		"--", "-root", root, "-bindir", bin, "-progname", "erl", "--",
		"-home", home, "--", "-boot", boot, "-kernel", "inetrc", rc,
	};
	for (int i = 0; i < N_FIXED; i++) args[n++] = (char *)fixed[i];
	for (int i = 1; i < argc; i++) args[n++] = argv[i];
	args[n] = 0;
	sys_init_signal_stack();
	erl_start(n, args);
	return 0;
}
