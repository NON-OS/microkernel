# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# erlang-test: the BEAM emulator of the pinned Erlang/OTP release, built
# by userland/nonos_erlang for the NONOS C library with no JIT, with
# kernel, stdlib, compiler, the boot file and chosen test suites of
# lib/stdlib/test and erts/emulator/test carried inside, run one case at a
# time by its own runner (userland/nonos_erlang/suite). Run from the
# Terminal: `erlang-test`, `erlang-test resume` after a batch or a case
# that ended the process, or `erlang-test N` from case N. A development
# tool alone: only a development seal signs it, with the throwaway keys of
# that image, and no release image carries it. It may hold Debug so its
# records reach the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := erlang-test
CAPSULE_HANDLE             := erlang-test
CAPSULE_DIR                := userland/capsule_erlang_test
CAPSULE_BIN_NAME           := erlang-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.erlang-test
CAPSULE_SERVICE_ENDPOINT   := service:5256:tool.erlang-test
CAPSULE_REPLY_ENDPOINT     := reply:5257:endpoint.tool.erlang-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried
# libraries and suites, the private directory of each case and its place
# under /tmp; no network: no distribution, no epmd and no socket.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-erlang-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
ERLANG_TEST_ARCH           := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
ERLANG_TEST_SUFFIX         := $(if $(filter x86_64,$(ERLANG_TEST_ARCH)),,-$(ERLANG_TEST_ARCH))
ERLANG_TEST_OUT            := target/upstream-erlang-test$(ERLANG_TEST_SUFFIX)
ERLANG_TEST_MUSL           := target/nonos_musl$(ERLANG_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(ERLANG_TEST_OUT)/bin/erlang-test
CAPSULE_METADATA           := Erlang/OTP test suite, BEAM on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Erlang tests
CAPSULE_SUMMARY          := Runs the test suite of Erlang/OTP.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in
# tools/nix/beam-test.nix: the C library, then the emulator
# (userland/nonos_erlang/build.sh fetches and checks the pinned release,
# builds the Erlang of the build machine with host.sh, then the emulator
# with nonos-cc, kept only once nonos-native-check holds every object and
# the program), then erlang-test linked in that build
# (userland/nonos_erlang/suite/build.sh).
$(ERLANG_TEST_OUT)/erlang/beam: $(ERLANG_TEST_MUSL)/nonos-cc userland/nonos_erlang/build.sh \
		userland/nonos_erlang/host.sh userland/nonos_erlang/prepare.sh userland/nonos_erlang/forker.patch \
		userland/nonos_erlang/configure.args userland/nonos_erlang/config.nonos userland/nonos_erlang/apps.txt \
		$(wildcard tools/nonos_erlang/*.py)
	NONOS_MUSL=$(ERLANG_TEST_MUSL) bash userland/nonos_erlang/build.sh $(ERLANG_TEST_OUT)/erlang $(ERLANG_TEST_ARCH)

$(ERLANG_TEST_OUT)/bin/erlang-test: $(ERLANG_TEST_OUT)/erlang/beam $(wildcard userland/nonos_erlang/suite/*) \
		userland/nonos_ruby/suite/unpack.h tools/nonos_ruby/pack.py
	NONOS_MUSL=$(ERLANG_TEST_MUSL) bash userland/nonos_erlang/suite/build.sh $(ERLANG_TEST_OUT)/erlang $(ERLANG_TEST_ARCH)
	mkdir -p $(@D) && cp $(ERLANG_TEST_OUT)/erlang/bin/erlang-test $@
