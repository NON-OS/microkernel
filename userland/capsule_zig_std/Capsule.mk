# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# zig-std: the Zig std test suite of the pinned source release as one
# program (userland/nonos_zig/std), on the NONOS C library, run by its own
# runner in rounds. Run from the Terminal: `zig-std`, `zig-std resume` after a
# batch or a test that ended the process, or `zig-std N` from test N. A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may hold
# Debug so its results reach the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := zig-std
CAPSULE_HANDLE             := zig-std
CAPSULE_DIR                := userland/capsule_zig_std
CAPSULE_BIN_NAME           := zig-std
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.zig-std
CAPSULE_SERVICE_ENDPOINT   := service:5226:tool.zig-std
CAPSULE_REPLY_ENDPOINT     := reply:5227:endpoint.tool.zig-std.reply
# CoreExec | IPC | Memory | FileSystem: the runner keeps its place in /tmp
# and the tests make their own files and threads; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-zig-std
# Built for the machine the user target names, as capsule_zig_test is.
ZIG_STD_ARCH               := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
ZIG_STD_SUFFIX             := $(if $(filter x86_64,$(ZIG_STD_ARCH)),,-$(ZIG_STD_ARCH))
ZIG_STD_OUT                := target/upstream-zig-std$(ZIG_STD_SUFFIX)
ZIG_STD_MUSL               := target/nonos_musl$(ZIG_STD_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(ZIG_STD_OUT)/bin/zig-std
CAPSULE_METADATA           := Zig std test suite, Zig on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Zig library tests
CAPSULE_SUMMARY          := Runs the tests of the Zig standard library.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the binary the Nix build makes in capsules.nix: the C
# library, then the suite (userland/nonos_zig/std/build.sh fetches and checks
# the pinned Zig and its source release, and keeps the program only once
# check-built.sh holds it to the NONOS C library).
$(ZIG_STD_OUT)/bin/zig-std: $(ZIG_STD_MUSL)/nonos-cc $(wildcard userland/nonos_zig/std/*) \
		$(wildcard userland/nonos_zig/std-syscall*.patch)
	NONOS_MUSL=$(ZIG_STD_MUSL) userland/nonos_zig/std/build.sh $(ZIG_STD_OUT)/build nonos $(ZIG_STD_ARCH)
	mkdir -p $(@D) && cp $(ZIG_STD_OUT)/build/zig-std $@
