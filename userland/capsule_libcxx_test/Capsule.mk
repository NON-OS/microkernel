# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# libcxx-test: the libc++ std/containers tests (LLVM 21.1.8, the release
# userland/nonos_libcxx builds) linked against libc++ on the NONOS C library
# as one program, run by the same runner as libc-test
# (userland/nonos_musl/test/runner.c). Run from the Terminal: `libcxx-test`,
# or `libcxx-test resume` after a test that ended the process. A development
# tool alone: only a development seal signs it, with the throwaway keys of
# that image, and no release image carries it. It may hold Debug so its
# results reach the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := libcxx-test
CAPSULE_HANDLE             := libcxx-test
CAPSULE_DIR                := userland/capsule_libcxx_test
CAPSULE_BIN_NAME           := libcxx-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.libcxx-test
CAPSULE_SERVICE_ENDPOINT   := service:5222:tool.libcxx-test
CAPSULE_REPLY_ENDPOINT     := reply:5223:endpoint.tool.libcxx-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner keeps its place in the
# store and the tests make their own temporary files; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-libcxx-test
# Built for the machine the user target names, as capsule_zig_test is: the
# C library, libc++ and the program each in a directory of its own.
LIBCXX_TEST_ARCH           := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
LIBCXX_TEST_SUFFIX         := $(if $(filter x86_64,$(LIBCXX_TEST_ARCH)),,-$(LIBCXX_TEST_ARCH))
LIBCXX_TEST_OUT            := target/upstream-libcxx-test$(LIBCXX_TEST_SUFFIX)
LIBCXX_TEST_LIB            := target/nonos_libcxx$(LIBCXX_TEST_SUFFIX)
LIBCXX_TEST_MUSL           := target/nonos_musl$(LIBCXX_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(LIBCXX_TEST_OUT)/bin/libcxx-test
CAPSULE_METADATA           := libc++ std/containers tests, libc++ on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := C++ library tests
CAPSULE_SUMMARY          := Runs the tests of the C++ standard library.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the binary the Nix build makes in capsules.nix: the C
# library, libc++ on it (userland/nonos_libcxx/build.sh fetches and checks the
# pinned LLVM tarball), then the std/containers tests as one program.
$(LIBCXX_TEST_OUT)/bin/libcxx-test: $(LIBCXX_TEST_MUSL)/nonos-cc userland/nonos_libcxx/build.sh \
		$(wildcard userland/nonos_libcxx/test/* userland/nonos_musl/test/runner*)
	NONOS_SYSROOT=$(LIBCXX_TEST_MUSL)/sysroot userland/nonos_libcxx/build.sh $(LIBCXX_TEST_LIB) $(LIBCXX_TEST_ARCH)
	ONLY=std/containers TEST_CXX=$(LIBCXX_TEST_LIB)/nonos-c++ TEST_CC=$(LIBCXX_TEST_MUSL)/nonos-cc \
		userland/nonos_libcxx/test/build-libcxx-test.sh \
		$(LIBCXX_TEST_LIB)/src/libcxx $(LIBCXX_TEST_OUT)/build $(LIBCXX_TEST_ARCH)
	mkdir -p $(@D) && cp $(LIBCXX_TEST_OUT)/build/libcxx-test $@
