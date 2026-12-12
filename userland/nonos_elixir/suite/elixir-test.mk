# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of elixir-test, read after the Makefile of the emulator of a
# build tree of userland/nonos_erlang (build.sh: make -C erts/emulator -f
# TARGET/Makefile -f this file), so its compiler, flags and libraries are
# the ones the build linked the emulator with: the link line of beam, with
# runner.o and pack.o in the place of erl_main.o, as
# userland/nonos_erlang/suite/erlang-test.mk links erlang-test. runner.c
# needs no header of the release and is held to -Werror. Nothing of the
# tree is made again. ELIXIR_TEST_DIR holds elixir-test.pack and receives
# the objects and the program.

ELIXIR_TEST_SUITE := $(dir $(lastword $(MAKEFILE_LIST)))
ELIXIR_TEST_OBJS := $(ELIXIR_TEST_DIR)/runner.o $(ELIXIR_TEST_DIR)/pack.o

$(ELIXIR_TEST_DIR)/runner.o: $(ELIXIR_TEST_SUITE)runner.c
	$(CC) -c -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror \
		-I$(ELIXIR_TEST_SUITE)../../nonos_ruby/suite -o $@ $(ELIXIR_TEST_SUITE)runner.c

$(ELIXIR_TEST_DIR)/pack.o: $(ELIXIR_TEST_SUITE)pack.c $(ELIXIR_TEST_DIR)/elixir-test.pack
	$(CC) -c -DELIXIR_TEST_PACK='"$(ELIXIR_TEST_DIR)/elixir-test.pack"' -o $@ $(ELIXIR_TEST_SUITE)pack.c

$(ELIXIR_TEST_DIR)/elixir-test: $(ELIXIR_TEST_OBJS) $(filter-out %/erl_main.o,$(INIT_OBJS)) $(OBJS) $(DEPLIBS)
	$(EMU_LD) -o $@ $(LDFLAGS) $(EMU_LDFLAGS) $(ELIXIR_TEST_OBJS) \
		$(filter-out %/erl_main.o,$(INIT_OBJS)) $(OBJS) $(STATIC_NIF_LIBS) $(STATIC_DRIVER_LIBS) $(LIBS)
