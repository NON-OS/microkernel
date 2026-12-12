# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of erlang-test, read after the Makefile of the emulator of a
# build tree (build.sh: make -C erts/emulator -f TARGET/Makefile -f this
# file), so its compiler, flags and libraries are the ones the build
# linked the emulator with: the link line of beam, with runner.o and
# pack.o in the place of erl_main.o. runner.c needs no header of the
# release and is held to -Werror. Nothing of the tree is made again.
# ERLANG_TEST_DIR holds erlang-test.pack and receives the objects and the
# program.

ERLANG_TEST_SUITE := $(dir $(lastword $(MAKEFILE_LIST)))
ERLANG_TEST_OBJS := $(ERLANG_TEST_DIR)/runner.o $(ERLANG_TEST_DIR)/pack.o

$(ERLANG_TEST_DIR)/runner.o: $(ERLANG_TEST_SUITE)runner.c
	$(CC) -c -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror \
		-I$(ERLANG_TEST_SUITE)../../nonos_ruby/suite -o $@ $(ERLANG_TEST_SUITE)runner.c

$(ERLANG_TEST_DIR)/pack.o: $(ERLANG_TEST_SUITE)pack.c $(ERLANG_TEST_DIR)/erlang-test.pack
	$(CC) -c -DERLANG_TEST_PACK='"$(ERLANG_TEST_DIR)/erlang-test.pack"' -o $@ $(ERLANG_TEST_SUITE)pack.c

$(ERLANG_TEST_DIR)/erlang-test: $(ERLANG_TEST_OBJS) $(filter-out %/erl_main.o,$(INIT_OBJS)) $(OBJS) $(DEPLIBS)
	$(EMU_LD) -o $@ $(LDFLAGS) $(EMU_LDFLAGS) $(ERLANG_TEST_OBJS) \
		$(filter-out %/erl_main.o,$(INIT_OBJS)) $(OBJS) $(STATIC_NIF_LIBS) $(STATIC_DRIVER_LIBS) $(LIBS)
