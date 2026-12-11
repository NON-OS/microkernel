# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# libc-test: the libc-test conformance suite (repo.or.cz/libc-test.git, pinned
# in tools/nix/capsules.nix) built against the NONOS C library
# (userland/nonos_musl) as one program, userland/nonos_musl/test/runner.c.
# Run from the Terminal: `libc-test`, or `libc-test resume` after a test that
# ended the process. A development tool: it may hold Debug so its results reach
# the serial console, which is where a boot lane reads them; without it they
# reach the Terminal alone.

CAPSULE_SLUG               := libc-test
CAPSULE_HANDLE             := libc-test
CAPSULE_DIR                := userland/capsule_libc_test
CAPSULE_BIN_NAME           := libc-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.libc-test
CAPSULE_SERVICE_ENDPOINT   := service:5214:tool.libc-test
CAPSULE_REPLY_ENDPOINT     := reply:5215:endpoint.tool.libc-test.reply
# CoreExec | Network | IPC | Memory | FileSystem: the sandbox set, with
# Network for the socket tests.
CAPSULE_REQUIRED_CAPS      := 0x5D
# Debug, for the serial console: nothing fails without it.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x15D
CAPSULE_PREBUILT_BIN       := target/upstream-libc-test/bin/libc-test
CAPSULE_METADATA           := libc-test conformance suite, NONOS C library

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
include nonos-mk/capsule.mk

# The make build of the binary the Nix build makes in capsules.nix.
LIBC_TEST_SRC ?= $(HOME)/libc-test
target/upstream-libc-test/bin/libc-test: $(wildcard userland/nonos_musl/overlay/*/* userland/nonos_musl/overlay/*/*/* userland/nonos_musl/overlay/*/*/*/* userland/nonos_musl/test/*)
	userland/nonos_musl/build.sh target/nonos_musl
	LIBC_TEST_CC=target/nonos_musl/nonos-cc userland/nonos_musl/test/build-libc-test.sh $(LIBC_TEST_SRC) target/upstream-libc-test/build
	mkdir -p $(@D) && cp target/upstream-libc-test/build/libc-test $@
