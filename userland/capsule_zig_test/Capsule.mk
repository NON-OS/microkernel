# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# zig-test: Zig std over the NONOS C library (src/zig_test.zig), built by
# nonos-zig (userland/nonos_zig) into a static program whose every trap into
# the kernel is in the NONOS C library. Run from the Terminal: `zig-test`.
# A development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may hold
# Debug so its results reach the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := zig-test
CAPSULE_HANDLE             := zig-test
CAPSULE_DIR                := userland/capsule_zig_test
CAPSULE_BIN_NAME           := zig-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.zig-test
CAPSULE_SERVICE_ENDPOINT   := service:5224:tool.zig-test
CAPSULE_REPLY_ENDPOINT     := reply:5225:endpoint.tool.zig-test.reply
# CoreExec | IPC | Memory | FileSystem: a file under /tmp and a thread; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-zig-test
# Built for the machine the user target names, as capsule_libc_test is: the
# C library, the Zig toolchain and the program each in a directory of its own.
ZIG_TEST_ARCH              := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
ZIG_TEST_SUFFIX            := $(if $(filter x86_64,$(ZIG_TEST_ARCH)),,-$(ZIG_TEST_ARCH))
ZIG_TEST_OUT               := target/upstream-zig-test$(ZIG_TEST_SUFFIX)
ZIG_TEST_TOOLS             := target/nonos_zig$(ZIG_TEST_SUFFIX)
ZIG_TEST_MUSL              := target/nonos_musl$(ZIG_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(ZIG_TEST_OUT)/bin/zig-test
CAPSULE_METADATA           := Zig std checks, Zig on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Zig tests
CAPSULE_SUMMARY          := Runs checks written in Zig.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the binary the Nix build makes in capsules.nix: the C
# library, the Zig toolchain on it (userland/nonos_zig/build.sh fetches and
# checks the pinned Zig release), then src/zig_test.zig through nonos-zig.
$(ZIG_TEST_OUT)/bin/zig-test: $(ZIG_TEST_MUSL)/nonos-cc userland/nonos_zig/build.sh \
		userland/nonos_zig/nonos-zig.in $(wildcard userland/nonos_zig/std-syscall*.patch) \
		$(wildcard userland/capsule_zig_test/src/*.zig)
	NONOS_MUSL=$(ZIG_TEST_MUSL) userland/nonos_zig/build.sh $(ZIG_TEST_TOOLS) $(ZIG_TEST_ARCH)
	mkdir -p $(@D)
	$(ZIG_TEST_TOOLS)/nonos-zig userland/capsule_zig_test/src/zig_test.zig -o $@
