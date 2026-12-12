/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * erlang-test: the NONOS BEAM emulator with the beam files of kernel,
 * stdlib and compiler, the boot file start_clean.boot, chosen test suites
 * of the release and the runner (erlang_test.erl) carried inside as one
 * pack (pack.c). It writes the pack out under ERLANG_TEST_ROOT/erlang-test
 * (default /tmp/erlang-test) with unpack.h of userland/nonos_ruby/suite,
 * then starts the emulator there, as erl_main.c of the release starts it,
 * with the arguments erlexec would give it for `erl -noshell -noinput
 * -boot start_clean -run erlang_test main ARGS`: `erlang-test`,
 * `erlang-test N` or `erlang-test resume`. BINDIR names the bin directory
 * of the pack, which holds no erl_child_setup: no port program is started.
 * The kernel reads the carried inetrc: names from the hosts file alone.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "unpack.h"

extern const unsigned char erlang_test_pack[], erlang_test_pack_end[];

/* Of the emulator (erts/emulator/sys/unix/erl_main.c of the release). */
void sys_init_signal_stack(void);
void erl_start(int argc, char **argv);

/* The flags as erlexec passes +Bd +MIscs 64 and the like: Ctrl-C ends the
 * emulator, with no break menu to read; the literal area
 * is 64 MiB of address space, not the 1 GiB of the default, as NONOS
 * maps every page of a reservation; no scheduler spins while it waits. */
static const char *const emu_flags[] = {
	"-Bd", "-MIscs", "64", "-sbwt", "none", "-sbwtdcpu", "none", "-sbwtdio", "none",
};
#define N_EMU (sizeof emu_flags / sizeof emu_flags[0])
#define MAX_ARGS 8
#define N_FIXED 25

int main(int argc, char **argv)
{
	const char *root = getenv("ERLANG_TEST_ROOT");
	char work[96], bin[112], boot[128], rc[128], suite[112], test[112];
	char *args[1 + N_EMU + N_FIXED + MAX_ARGS + 1];
	int n = 0;
	if (!root || !root[0]) root = "/tmp";
	if (strlen(root) > 64) {
		fprintf(stderr, "erlang-test: ERLANG_TEST_ROOT is longer than 64 bytes\n");
		return 2;
	}
	if (argc - 1 > MAX_ARGS) {
		fprintf(stderr, "erlang-test: usage: erlang-test [resume | N]\n");
		return 2;
	}
	snprintf(work, sizeof work, "%s/erlang-test", root);
	snprintf(bin, sizeof bin, "%s/bin", work);
	snprintf(boot, sizeof boot, "%s/bin/start_clean", work);
	snprintf(suite, sizeof suite, "%s/suite", work);
	snprintf(test, sizeof test, "%s/test", work);
	snprintf(rc, sizeof rc, "\"%s/inetrc\"", work);
	unsigned long len = (unsigned long)(erlang_test_pack_end - erlang_test_pack);
	if (unpack_suite(work, erlang_test_pack, len)) {
		fprintf(stderr, "erlang-test: could not write the suite under %s: %s\n", work, strerror(errno));
		return 2;
	}
	if (setenv("BINDIR", bin, 1)) {
		fprintf(stderr, "erlang-test: BINDIR not set: %s\n", strerror(errno));
		return 2;
	}
	args[n++] = argv[0];
	for (size_t i = 0; i < N_EMU; i++) args[n++] = (char *)emu_flags[i];
	char *fixed[N_FIXED] = {
		"--", "-root", work, "-bindir", bin, "-progname", "erl", "--",
		"-home", work, "--", "-noshell", "-noinput", "-boot", boot, "-kernel", "inetrc", rc,
		"-pa", suite, "-pa", test, "-run", "erlang_test", "main",
	};
	for (int i = 0; i < N_FIXED; i++) args[n++] = fixed[i];
	for (int i = 1; i < argc; i++) args[n++] = argv[i];
	args[n] = 0;
	sys_init_signal_stack();
	erl_start(n, args);
	return 0;
}
