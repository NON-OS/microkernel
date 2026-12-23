# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# elixir-test: the BEAM emulator of the pinned Erlang/OTP release, built
# by userland/nonos_erlang for the NONOS C library with no JIT, with
# kernel, stdlib, compiler, the elixir, eex, ex_unit and logger
# applications of the pinned Elixir release (userland/nonos_elixir) and
# the ExUnit test files of its lib/elixir/test/elixir carried inside, run
# one file at a time by its own runner (userland/nonos_elixir/suite). Run
# from the Terminal: `elixir-test`, `elixir-test resume` after a batch or a
# file that ended the process, or `elixir-test N` from file N. A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may
# hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := elixir-test
CAPSULE_HANDLE             := elixir-test
CAPSULE_DIR                := userland/capsule_elixir_test
CAPSULE_BIN_NAME           := elixir-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.elixir-test
CAPSULE_SERVICE_ENDPOINT   := service:5268:tool.elixir-test
CAPSULE_REPLY_ENDPOINT     := reply:5269:endpoint.tool.elixir-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried
# applications and test files and the files the tests make under /tmp;
# no network: no distribution, no epmd and no socket.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-elixir-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
ELIXIR_TEST_ARCH           := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
ELIXIR_TEST_SUFFIX         := $(if $(filter x86_64,$(ELIXIR_TEST_ARCH)),,-$(ELIXIR_TEST_ARCH))
ELIXIR_TEST_OUT            := target/upstream-elixir-test$(ELIXIR_TEST_SUFFIX)
ELIXIR_TEST_MUSL           := target/nonos_musl$(ELIXIR_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(ELIXIR_TEST_OUT)/bin/elixir-test
CAPSULE_METADATA           := Elixir ExUnit test suite, BEAM on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Elixir tests
CAPSULE_SUMMARY          := Runs the ExUnit tests of Elixir.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in
# tools/nix/beam-test.nix: the C library, then the emulator of
# userland/nonos_erlang/build.sh (as erlang-test builds it, kept only once
# nonos-native-check holds every object and the program), then Elixir
# compiled by the Erlang of the build machine and elixir-test linked in that
# emulator build (userland/nonos_elixir/suite/build.sh).
$(ELIXIR_TEST_OUT)/erlang/beam: $(ELIXIR_TEST_MUSL)/nonos-cc userland/nonos_erlang/build.sh \
		userland/nonos_erlang/host.sh userland/nonos_erlang/prepare.sh userland/nonos_erlang/forker.patch \
		userland/nonos_erlang/configure.args userland/nonos_erlang/config.nonos userland/nonos_erlang/apps.txt \
		$(wildcard tools/nonos_erlang/*.py)
	NONOS_MUSL=$(ELIXIR_TEST_MUSL) bash userland/nonos_erlang/build.sh $(ELIXIR_TEST_OUT)/erlang $(ELIXIR_TEST_ARCH)

$(ELIXIR_TEST_OUT)/bin/elixir-test: $(ELIXIR_TEST_OUT)/erlang/beam userland/nonos_elixir/build.sh \
		$(wildcard userland/nonos_elixir/suite/*) userland/nonos_erlang/suite/erlang_test_sink.erl \
		userland/nonos_erlang/suite/inetrc userland/nonos_ruby/suite/unpack.h $(wildcard tools/nonos_elixir/*.py)
	NONOS_MUSL=$(ELIXIR_TEST_MUSL) bash userland/nonos_elixir/suite/build.sh $(ELIXIR_TEST_OUT) $(ELIXIR_TEST_ARCH)
