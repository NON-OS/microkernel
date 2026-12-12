# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of perl-test, read after the makefile of a Perl build tree
# (build.sh: make -C BUILD -f makefile -f this file), so its compiler,
# flags and libraries are the ones that build linked `perl` with: the link
# line is the one of $(PERL_EXE), with runner.o, interp.o, perlxsi.o and
# pack.o in the place of perlmain.o. interp.c is compiled as perlmain.c
# is, with the flags of the core (cflags); xs_init is written by
# ExtUtils::Embed from the static extensions of the build. Nothing of the
# Perl tree is made again. PERL_TEST_DIR holds perl-test.pack and receives
# the objects and the program. interp.c is held to -Werror except for
# -Wc++-keyword, which the C++ compatibility warnings of cflags raise on the
# wchar_t of the proto.h Perl generates (clang 21), as they do for perl.

PERL_TEST_SUITE := $(dir $(lastword $(MAKEFILE_LIST)))
PERL_TEST_UNPACK := $(PERL_TEST_SUITE)../../nonos_ruby/suite
PERL_TEST_OBJS := $(PERL_TEST_DIR)/runner$(OBJ_EXT) $(PERL_TEST_DIR)/interp$(OBJ_EXT) \
	$(PERL_TEST_DIR)/perlxsi$(OBJ_EXT) $(PERL_TEST_DIR)/pack$(OBJ_EXT)

$(PERL_TEST_DIR)/runner$(OBJ_EXT): $(wildcard $(PERL_TEST_SUITE)*.[ch]) $(PERL_TEST_UNPACK)/unpack.h
	$(CC) -c $(OPTIMIZE) -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror -I$(PERL_TEST_UNPACK) \
		-o $@ $(PERL_TEST_SUITE)runner.c

$(PERL_TEST_DIR)/interp$(OBJ_EXT): $(PERL_TEST_SUITE)interp.c $(PERL_TEST_SUITE)interp.h
	`$(CCCMD)` -Werror -Wno-error=c++-keyword -I. -o $@ $(PERL_TEST_SUITE)interp.c

$(PERL_TEST_DIR)/perlxsi.c: $(MINIPERL_EXE) $(static_ext)
	$(MINIPERL) -MExtUtils::Embed -e xsinit -- -o $@ -std

$(PERL_TEST_DIR)/perlxsi$(OBJ_EXT): $(PERL_TEST_DIR)/perlxsi.c
	`$(CCCMD)` -I. -o $@ $(PERL_TEST_DIR)/perlxsi.c

$(PERL_TEST_DIR)/pack$(OBJ_EXT): $(PERL_TEST_SUITE)pack.c $(PERL_TEST_DIR)/perl-test.pack
	$(CC) -c -DPERL_TEST_PACK='"$(PERL_TEST_DIR)/perl-test.pack"' -o $@ $(PERL_TEST_SUITE)pack.c

$(PERL_TEST_DIR)/perl-test: $(PERL_TEST_OBJS) $(LIBPERL) $(static_ext) ext.libs
	$(CC) -o $@ $(CLDFLAGS) $(CCDLFLAGS) $(PERL_TEST_OBJS) $(static_ext) $(LLIBPERL) `cat ext.libs` $(libs)
