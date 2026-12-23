# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# swift-embedded-test: the executable tests of test/embedded of the pinned
# Swift source that userland/nonos_swift/suite/cases.txt runs, each
# compiled ahead as Embedded Swift by the pinned compiler into a module of
# its own and linked with the NONOS C library into one program, with their
# CHECK lines carried inside, run one test a case by its own runner
# (userland/nonos_swift/suite). Run from the Terminal:
# `swift-embedded-test`, `swift-embedded-test resume` after a batch or a
# case that ended the process, or `swift-embedded-test N` from case N. A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may
# hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := swift-embedded-test
CAPSULE_HANDLE             := swift-embedded-test
CAPSULE_DIR                := userland/capsule_swift_embedded_test
CAPSULE_BIN_NAME           := swift-embedded-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.swift-embedded-test
CAPSULE_SERVICE_ENDPOINT   := service:5276:tool.swift-embedded-test
CAPSULE_REPLY_ENDPOINT     := reply:5277:endpoint.tool.swift-embedded-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the output of each
# case and its place under /tmp; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-swift-embedded-test
# x86_64 alone: aarch64 is the second unit of the route
# (docs/proposals/native-runtimes-swift.md).
SWIFT_TEST_OUT             := target/upstream-swift-embedded-test
SWIFT_TEST_MUSL            := target/nonos_musl
CAPSULE_PREBUILT_BIN       := $(SWIFT_TEST_OUT)/bin/swift-embedded-test
CAPSULE_METADATA           := Embedded Swift tests, Swift on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Embedded Swift test
CAPSULE_SUMMARY          := Runs Embedded Swift programs.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, then swift-hello and swift-embedded-test compiled by the
# swift-frontend of the development shell (NONOS_SWIFT_FRONTEND, its
# embedded standard library NONOS_SWIFT_RESOURCE and the Swift source
# NONOS_SWIFT_SRC, tools/nix/shell.nix) and linked by nonos-cc
# (userland/nonos_swift/build.sh), each kept only once nonos-native-check
# holds it.
$(SWIFT_TEST_OUT)/bin/swift-embedded-test: $(SWIFT_TEST_MUSL)/nonos-cc \
		$(wildcard userland/nonos_swift/*.sh userland/nonos_swift/*.swift userland/nonos_swift/suite/*) \
		$(wildcard tools/nonos_swift/*.py) userland/nonos_perl/suite/place.h
	NONOS_MUSL=$(SWIFT_TEST_MUSL) bash userland/nonos_swift/build.sh $(SWIFT_TEST_OUT)
