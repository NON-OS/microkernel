# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# cc-test: clang and ld.lld of the pinned LLVM, built for NONOS by
# userland/nonos_llvm, run in this one program as libraries: it compiles
# and links hello world and the SQLite amalgamation it carries, checks each
# program as the loader takes it and runs them, one record a step
# (userland/nonos_llvm/cc). Run from the Terminal: `cc-test`, or
# `cc-test N` from step N, each start one fresh run with no resume. A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may
# hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := cc-test
CAPSULE_HANDLE             := cc-test
CAPSULE_DIR                := userland/capsule_cc_test
CAPSULE_BIN_NAME           := cc-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.cc-test
CAPSULE_SERVICE_ENDPOINT   := service:5262:tool.cc-test
CAPSULE_REPLY_ENDPOINT     := reply:5263:endpoint.tool.cc-test.reply
# CoreExec | IPC | Memory | FileSystem: the carried toolchain, the sources
# and what is built from them are written under /tmp/cc; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
# LocalSign and ProcessSpawn, for a development seal alone (ADR 0006,
# the entry page of the plan): the kernel asks them at the registry entry
# under nonos-dev-attest (tool_capsules/start_caps.rs), never in a release
# catalogue (scripts/check_tool_start_caps.py).
CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000
CAPSULE_FEATURE            := nonos-capsule-cc-test
# x86_64 alone: the driver config is that of x86_64-nonos-user.
CC_TEST_OUT                := target/upstream-cc-test
CC_TEST_MUSL               := target/nonos_musl
CAPSULE_PREBUILT_BIN       := $(CC_TEST_OUT)/bin/cc-test
CAPSULE_METADATA           := clang and ld.lld on NONOS, hello world and SQLite built and run

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := C test
CAPSULE_SUMMARY          := Builds and runs hello world and SQLite with clang.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, libc++ on it, then clang, ld.lld and cc-test
# (userland/nonos_llvm/build.sh fetches and checks the pinned LLVM and
# SQLite, builds the table generators for the build machine, cross builds
# the rest, and keeps each program only once nonos-native-check holds it).
$(CC_TEST_OUT)/bin/cc-test: $(CC_TEST_MUSL)/nonos-cc userland/nonos_libcxx/build.sh \
		$(wildcard userland/nonos_llvm/* userland/nonos_llvm/cc/* userland/nonos_llvm/test/*) \
		$(wildcard userland/nonos_llvm/patches/* tools/nonos_llvm/*.py) userland/nonos_ruby/suite/unpack.h
	NONOS_SYSROOT=$(CC_TEST_MUSL)/sysroot userland/nonos_libcxx/build.sh $(CC_TEST_OUT)/libcxx x86_64
	NONOS_MUSL=$(CC_TEST_MUSL) NONOS_LIBCXX=$(CC_TEST_OUT)/libcxx bash userland/nonos_llvm/build.sh $(CC_TEST_OUT)/llvm
	mkdir -p $(@D) && cp $(CC_TEST_OUT)/llvm/bin/cc-test $@
