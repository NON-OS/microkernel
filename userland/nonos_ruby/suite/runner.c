/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * ruby-test: the NONOS ruby with the bootstrap tests, a list of test/ruby
 * files, the test/unit of the tree, the Ruby library and the runner
 * (driver.rb) carried inside as one pack (pack.c). It writes the pack out
 * under RUBY_TEST_ROOT/ruby-test (default /tmp/ruby-test), then starts the
 * interpreter on driver.rb there, as main.c of CRuby starts it, with the
 * arguments it was given: `ruby-test`, `ruby-test N` or `ruby-test resume`.
 * RubyGems is off and the library is the carried one; the external
 * encoding is UTF-8, as in the Linux reference run (host.sh).
 */
#include <errno.h>
#include <fcntl.h>
#include <locale.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

/* As main.c of CRuby: this is a program of the interpreter, not a part. */
#undef RUBY_EXPORT
#include "ruby.h"

#include "unpack.h"

#ifndef RUBY_TEST_ARCH
#error "RUBY_TEST_ARCH names the directory of the library for the machine (ruby-test.mk)"
#endif

extern const unsigned char ruby_test_pack[], ruby_test_pack_end[];

/* The options before the arguments of the person: no RubyGems, the
 * carried library and its machine directory, the test/unit of the tree. */
static const char *const options[] = {
	"--disable-gems", "-EUTF-8", "-Ilib", ("-Ilib/" RUBY_TEST_ARCH), "-Itool/lib", "-Itest/lib",
	"suite/driver.rb",
};
#define N_OPTIONS (sizeof options / sizeof options[0])
#define MAX_ARGS 8

RUBY_GLOBAL_SETUP

static int rb_main(int argc, char **argv)
{
	RUBY_INIT_STACK;
	ruby_init();
	return ruby_run_node(ruby_options(argc, argv));
}

int main(int argc, char **argv)
{
	const char *root = getenv("RUBY_TEST_ROOT");
	char work[96];
	char *args[1 + N_OPTIONS + MAX_ARGS + 1];
	int n = 0;
	if (!root || !root[0]) root = "/tmp";
	if (strlen(root) > 64) {
		fprintf(stderr, "ruby-test: RUBY_TEST_ROOT is longer than 64 bytes\n");
		return 2;
	}
	if (argc - 1 > MAX_ARGS) {
		fprintf(stderr, "ruby-test: usage: ruby-test [resume | N]\n");
		return 2;
	}
	snprintf(work, sizeof work, "%s/ruby-test", root);
	unsigned long len = (unsigned long)(ruby_test_pack_end - ruby_test_pack);
	if (unpack_suite(work, ruby_test_pack, len)) {
		fprintf(stderr, "ruby-test: could not write the suite under %s: %s\n", work, strerror(errno));
		return 2;
	}
	args[n++] = argv[0];
	for (size_t i = 0; i < N_OPTIONS; i++) args[n++] = (char *)options[i];
	for (int i = 1; i < argc; i++) args[n++] = argv[i];
	args[n] = 0;
	char **av = args;
	setlocale(LC_CTYPE, "");
	ruby_sysinit(&n, &av);
	return ruby_start_main(rb_main, n, av);
}
