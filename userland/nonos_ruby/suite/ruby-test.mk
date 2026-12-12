# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of ruby-test, read after the makefiles of a CRuby build tree
# (build.sh: make -C BUILD -f GNUmakefile -f this file), so its compiler,
# flags and libraries are the ones that build linked `ruby` with: the link
# line is the one template/Makefile.in gives $(PROGRAM), with runner.o and
# pack.o in the place of main.o. Nothing of the CRuby tree is made again.
# RUBY_TEST_DIR holds ruby-test.pack and receives the objects and the
# program. EXTOBJS, EXTLIBS and EXTLDFLAGS are the ones of exts.mk, handed
# over by build.sh, with the encodings ($(ENCOBJS)) after the extensions.

RUBY_TEST_SUITE := $(dir $(lastword $(MAKEFILE_LIST)))
RUBY_TEST_OBJS := $(RUBY_TEST_DIR)/runner.$(OBJEXT) $(RUBY_TEST_DIR)/pack.$(OBJEXT)

$(RUBY_TEST_DIR)/runner.$(OBJEXT): $(RUBY_TEST_SUITE)runner.c $(RUBY_TEST_SUITE)unpack.h
	$(CC) $(CFLAGS) $(XCFLAGS) $(CPPFLAGS) -DRUBY_TEST_ARCH='"$(arch)"' \
		$(COUTFLAG)$@ -c $(RUBY_TEST_SUITE)runner.c

$(RUBY_TEST_DIR)/pack.$(OBJEXT): $(RUBY_TEST_SUITE)pack.c $(RUBY_TEST_DIR)/ruby-test.pack
	$(CC) $(CFLAGS) $(XCFLAGS) $(CPPFLAGS) -DRUBY_TEST_PACK='"$(RUBY_TEST_DIR)/ruby-test.pack"' \
		$(COUTFLAG)$@ -c $(RUBY_TEST_SUITE)pack.c

$(RUBY_TEST_DIR)/ruby-test: $(RUBY_TEST_OBJS)
	$(PURIFY) $(CC) $(EXE_LDFLAGS) $(XLDFLAGS) $(RUBY_TEST_OBJS) $(EXTOBJS) $(LIBRUBYARG) \
		$(MAINLIBS) $(EXTLIBS) $(OUTFLAG)$@
