# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# haskell-test: chosen tests of the testsuite of the pinned GHC release,
# compiled ahead by the GHC cross compiler of userland/nonos_haskell for the
# NONOS C library into one program of the threaded runtime, with their
# expected outputs carried inside, run one test a case by its own runner
# (userland/nonos_haskell/suite). Run from the Terminal: `haskell-test`,
# `haskell-test resume` after a batch or a case that ended the process, or
# `haskell-test N` from case N. A development tool alone: only a
# development seal signs it, with the throwaway keys of that image, and no
# release image carries it. It may hold Debug so its records reach the
# serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := haskell-test
CAPSULE_HANDLE             := haskell-test
CAPSULE_DIR                := userland/capsule_haskell_test
CAPSULE_BIN_NAME           := haskell-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.haskell-test
CAPSULE_SERVICE_ENDPOINT   := service:5272:tool.haskell-test
CAPSULE_REPLY_ENDPOINT     := reply:5273:endpoint.tool.haskell-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried
# expected outputs, the output of each case and its place under /tmp; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-haskell-test
# x86_64 alone: userland/nonos_haskell/prepare.sh names no other port.
HASKELL_TEST_OUT           := target/upstream-haskell-test
HASKELL_TEST_MUSL          := target/nonos_musl
CAPSULE_PREBUILT_BIN       := $(HASKELL_TEST_OUT)/bin/haskell-test
CAPSULE_METADATA           := GHC test suite, Haskell on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Haskell tests
CAPSULE_SUMMARY          := Runs the test suite of the Haskell compiler.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The modules that fetch and unpack the pinned archives feed the compiler;
# the ones that choose, pack and wrap the cases feed haskell-test alone, so
# editing them never builds the compiler again.
HASKELL_TEST_PINS := $(addprefix tools/nonos_haskell/,__init__.py __main__.py pins.py source.py) \
		tools/nonos_rust_musl/tree.py
HASKELL_TEST_CASES := $(addprefix tools/nonos_haskell/,pack.py wrap.py select.py text.py setup.py)

# The make build of the program the Nix build makes in capsules.nix: the C
# library, then the cross compiler (userland/nonos_haskell/build.sh fetches
# and checks the pinned archives, builds libffi, hadrian and the stage 1
# compiler with the runtime and libraries for NONOS, and keeps them only
# once nonos-native-check holds every object and the hello programs), then
# haskell-test with it (userland/nonos_haskell/suite/build.sh).
$(HASKELL_TEST_OUT)/ghc: $(HASKELL_TEST_MUSL)/nonos-cc userland/nonos_haskell/build.sh \
		userland/nonos_haskell/prepare.sh userland/nonos_haskell/libffi.sh \
		userland/nonos_haskell/configure.args userland/nonos_haskell/hadrian.settings \
		userland/nonos_haskell/hello.hs $(HASKELL_TEST_PINS)
	NONOS_MUSL=$(HASKELL_TEST_MUSL) bash userland/nonos_haskell/build.sh $(HASKELL_TEST_OUT)

$(HASKELL_TEST_OUT)/bin/haskell-test: $(HASKELL_TEST_OUT)/ghc $(wildcard userland/nonos_haskell/suite/*) \
		$(HASKELL_TEST_CASES) userland/nonos_ruby/suite/unpack.h userland/nonos_perl/suite/place.h \
		tools/nonos_ruby/pack.py
	NONOS_MUSL=$(HASKELL_TEST_MUSL) bash userland/nonos_haskell/suite/build.sh $(HASKELL_TEST_OUT)
