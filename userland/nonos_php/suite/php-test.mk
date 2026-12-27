# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of php-test, read after the Makefile of a PHP build tree
# (build.sh: make -C BUILD -f Makefile -f this file), so its compiler,
# flags and libraries are the ones that build linked `php` with: the link
# line of the CLI program, with runner.o, sapi.o, match.o and pack.o and
# libs/libphp.a, the embed library of the build, in the place of its
# objects. sapi.c and match.c are compiled as the files of PHP are, with
# its include directories and flags, and held to -Werror; runner.c needs
# no header of PHP. Nothing of the PHP tree is made again. PHP_TEST_DIR
# holds php-test.pack and receives the objects and the program.

PHP_TEST_SUITE := $(dir $(lastword $(MAKEFILE_LIST)))
PHP_TEST_HEADERS := -I$(PHP_TEST_SUITE)../../nonos_ruby/suite -I$(PHP_TEST_SUITE)../../nonos_perl/suite
PHP_TEST_OBJS := $(PHP_TEST_DIR)/runner.o $(PHP_TEST_DIR)/sapi.o $(PHP_TEST_DIR)/match.o $(PHP_TEST_DIR)/pack.o

$(PHP_TEST_DIR)/runner.o: $(wildcard $(PHP_TEST_SUITE)*.[ch])
	$(CC) -c -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror $(PHP_TEST_HEADERS) -o $@ $(PHP_TEST_SUITE)runner.c

$(PHP_TEST_DIR)/sapi.o: $(PHP_TEST_SUITE)sapi.c $(PHP_TEST_SUITE)ini.h $(PHP_TEST_SUITE)engine.h
	$(CC) -c $(CFLAGS_CLEAN) $(COMMON_FLAGS) -Werror -o $@ $(PHP_TEST_SUITE)sapi.c

$(PHP_TEST_DIR)/match.o: $(PHP_TEST_SUITE)match.c $(PHP_TEST_SUITE)engine.h
	$(CC) -c $(CFLAGS_CLEAN) $(COMMON_FLAGS) -Werror -o $@ $(PHP_TEST_SUITE)match.c

$(PHP_TEST_DIR)/pack.o: $(PHP_TEST_SUITE)pack.c $(PHP_TEST_DIR)/php-test.pack
	$(CC) -c -DPHP_TEST_PACK='"$(PHP_TEST_DIR)/php-test.pack"' -o $@ $(PHP_TEST_SUITE)pack.c

$(PHP_TEST_DIR)/php-test: $(PHP_TEST_OBJS) libs/libphp.a
	$(CC) $(CFLAGS_CLEAN) $(EXTRA_LDFLAGS_PROGRAM) $(LDFLAGS) -o $@ $(PHP_TEST_OBJS) libs/libphp.a \
		$(EXTRA_LIBS) $(ZEND_EXTRA_LIBS)
