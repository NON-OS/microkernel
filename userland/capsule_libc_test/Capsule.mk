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
# Debug, for the serial console, and ProcessSpawn (1 << 44), for the spawn
# the echo of the test (userland/capsule_echo): without either only those fail.
CAPSULE_OPTIONAL_CAPS      := 0x100000000100
CAPSULE_CAPS_CEILING       := 0x10000000015D
# ThreadRedirect (1 << 50), for asynchronous cancellation
# (overlay/src/nonos/cancel_async.c), only on a development image: the
# development seal adds it, capsules.json never carries it
# (scripts/check_thread_redirect_cap.py). Without it only that test fails.
CAPSULE_DEV_OPTIONAL_CAPS  := 0x4000000000000
# Built for the machine the user target names: the C library and the suite
# both, each into a directory of its own.
# A machine the C library has no port for stops build.sh, so this capsule is
# never built for one target as another.
LIBC_TEST_ARCH             := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
LIBC_TEST_SUFFIX           := $(if $(filter x86_64,$(LIBC_TEST_ARCH)),,-$(LIBC_TEST_ARCH))
LIBC_TEST_OUT              := target/upstream-libc-test$(LIBC_TEST_SUFFIX)
LIBC_TEST_MUSL             := target/nonos_musl$(LIBC_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(LIBC_TEST_OUT)/bin/libc-test
CAPSULE_METADATA           := libc-test conformance suite, NONOS C library

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
CAPSULE_SUMMARY          := Runs the tests of the C library.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the binary the Nix build makes in capsules.nix. The suite
# is the revision capsules.nix pins, fetched into target/ unless a checkout
# is named; a named checkout is used as it stands. The C library comes from
# its one rule in mk/24-nonos-musl.mk, for the machine LIBC_TEST_ARCH names.
LIBC_TEST_REV := 63e36e934e8f2bedf645303a90b64098e2af6c8f
LIBC_TEST_SRC ?= target/libc-test-src
target/libc-test-src/src:
	rm -rf target/libc-test-src
	git clone -q https://repo.or.cz/libc-test.git target/libc-test-src
	git -C target/libc-test-src checkout -q $(LIBC_TEST_REV)
$(LIBC_TEST_OUT)/bin/libc-test: $(LIBC_TEST_MUSL)/nonos-cc $(wildcard userland/nonos_musl/test/* userland/nonos_musl/test/nonos/*) | $(LIBC_TEST_SRC)/src
	LIBC_TEST_CC=$(LIBC_TEST_MUSL)/nonos-cc OBJCOPY=llvm-objcopy \
		userland/nonos_musl/test/build-libc-test.sh $(LIBC_TEST_SRC) $(LIBC_TEST_OUT)/build
	mkdir -p $(@D) && cp $(LIBC_TEST_OUT)/build/libc-test $@
