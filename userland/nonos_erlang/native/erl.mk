# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The link of erl, read after the Makefile of the emulator of a build tree
# (native.sh: make -C erts/emulator -f TARGET/Makefile -f this file), so
# its compiler, flags and libraries are the ones the build linked the
# emulator with: the link line of beam, with erl.o in the place of
# erl_main.o. erl.c needs no header of the release and is held to -Werror.
# Nothing of the tree is made again. ERL_NATIVE_DIR receives the object
# and the program.

ERL_NATIVE_SRC := $(dir $(lastword $(MAKEFILE_LIST)))

$(ERL_NATIVE_DIR)/erl.o: $(ERL_NATIVE_SRC)erl.c
	$(CC) -c -O2 -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror -o $@ $(ERL_NATIVE_SRC)erl.c

$(ERL_NATIVE_DIR)/erl: $(ERL_NATIVE_DIR)/erl.o $(filter-out %/erl_main.o,$(INIT_OBJS)) $(OBJS) $(DEPLIBS)
	$(EMU_LD) -o $@ $(LDFLAGS) $(EMU_LDFLAGS) $(ERL_NATIVE_DIR)/erl.o \
		$(filter-out %/erl_main.o,$(INIT_OBJS)) $(OBJS) $(STATIC_NIF_LIBS) $(STATIC_DRIVER_LIBS) $(LIBS)
