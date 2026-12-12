/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * elixir-test: the NONOS BEAM emulator of userland/nonos_erlang with the
 * beam files of kernel, stdlib and compiler, the boot file
 * start_clean.boot, the beam files of elixir, eex, ex_unit and logger of
 * the pinned Elixir release, the test files of its lib/elixir/test/elixir
 * and the runner (elixir_test.ex) carried inside as one pack (pack.c). It
 * writes the pack out under ELIXIR_TEST_ROOT/elixir-test (default
 * /tmp/elixir-test) with unpack.h of userland/nonos_ruby/suite, then
 * starts the emulator there, as erl_main.c of the release starts it, with
 * the arguments erlexec would give it for `erl -noshell -noinput -boot
 * start_clean -elixir_root bin/../lib -pa bin/../lib/elixir/ebin -run
 * elixir_test main ARGS`, the start of bin/elixir of the release, whose
 * paths go through bin/.., with the runner in the place of its command
 * line: `elixir-test`, `elixir-test N` or
 * `elixir-test resume`. BINDIR names the bin directory of the pack, which
 * holds no erl_child_setup: no port program is started. The kernel reads
 * the carried inetrc of userland/nonos_erlang/suite: names from the hosts
 * file alone.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "unpack.h"

extern const unsigned char elixir_test_pack[], elixir_test_pack_end[];

/* Of the emulator (erts/emulator/sys/unix/erl_main.c of the release). */
void sys_init_signal_stack(void);
void erl_start(int argc, char **argv);

/* The flags of erlang-test (userland/nonos_erlang/suite/runner.c): Ctrl-C
 * ends the emulator, the literal area is 64 MiB, no scheduler spins. */
static const char *const emu_flags[] = {
	"-Bd", "-MIscs", "64", "-sbwt", "none", "-sbwtdcpu", "none", "-sbwtdio", "none",
};
#define N_EMU (sizeof emu_flags / sizeof emu_flags[0])
#define MAX_ARGS 8
#define N_FIXED 27

int main(int argc, char **argv)
{
	const char *root = getenv("ELIXIR_TEST_ROOT");
	char work[96], bin[112], boot[128], rc[128], lib[112], ebin[128], suite[112];
	char *args[1 + N_EMU + N_FIXED + MAX_ARGS + 1];
	int n = 0;
	if (!root || !root[0]) root = "/tmp";
	if (strlen(root) > 64) {
		fprintf(stderr, "elixir-test: ELIXIR_TEST_ROOT is longer than 64 bytes\n");
		return 2;
	}
	if (argc - 1 > MAX_ARGS) {
		fprintf(stderr, "elixir-test: usage: elixir-test [resume | N]\n");
		return 2;
	}
	snprintf(work, sizeof work, "%s/elixir-test", root);
	snprintf(bin, sizeof bin, "%s/bin", work);
	snprintf(boot, sizeof boot, "%s/bin/start_clean", work);
	snprintf(lib, sizeof lib, "%s/bin/../lib", work);
	snprintf(ebin, sizeof ebin, "%s/bin/../lib/elixir/ebin", work);
	snprintf(suite, sizeof suite, "%s/suite", work);
	snprintf(rc, sizeof rc, "\"%s/inetrc\"", work);
	unsigned long len = (unsigned long)(elixir_test_pack_end - elixir_test_pack);
	if (unpack_suite(work, elixir_test_pack, len)) {
		fprintf(stderr, "elixir-test: could not write the suite under %s: %s\n", work, strerror(errno));
		return 2;
	}
	if (setenv("BINDIR", bin, 1)) {
		fprintf(stderr, "elixir-test: BINDIR not set: %s\n", strerror(errno));
		return 2;
	}
	args[n++] = argv[0];
	for (size_t i = 0; i < N_EMU; i++) args[n++] = (char *)emu_flags[i];
	char *fixed[N_FIXED] = {
		"--", "-root", work, "-bindir", bin, "-progname", "erl", "--", "-home", work, "--",
		"-noshell", "-noinput", "-boot", boot, "-kernel", "inetrc", rc, "-elixir_root", lib,
		"-pa", ebin, "-pa", suite, "-run", "elixir_test", "main",
	};
	for (int i = 0; i < N_FIXED; i++) args[n++] = fixed[i];
	for (int i = 1; i < argc; i++) args[n++] = argv[i];
	args[n] = 0;
	sys_init_signal_stack();
	erl_start(n, args);
	return 0;
}
