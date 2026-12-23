# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# go-std: the tests of each std package of the pinned Go that needs no
# network and no process spawn, compiled ahead for GOOS=nonos and linked a
# batch at a time into one program by a go build overlay
# (userland/nonos_go/std), run one package at a time by its own runner.
# Run from the Terminal: `go-std`, `go-std resume` after a batch or a
# package that ended the process, or `go-std N` from package N. A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may
# hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := go-std
CAPSULE_HANDLE             := go-std
CAPSULE_DIR                := userland/capsule_go_std
CAPSULE_BIN_NAME           := go-std
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.go-std
CAPSULE_SERVICE_ENDPOINT   := service:5266:tool.go-std
CAPSULE_REPLY_ENDPOINT     := reply:5267:endpoint.tool.go-std.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the directory of
# each package and its place under /tmp; no network and no process spawn:
# the packages that need either are left out (userland/nonos_go/std).
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-go-std
# Built for the machine the user target names, each into a directory of its
# own, from batch GO_STD_BATCH (default 1) of userland/nonos_go/std/batches.txt.
GO_STD_ARCH                := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
GO_STD_OUT                 := target/upstream-go-std$(if $(filter x86_64,$(GO_STD_ARCH)),,-$(GO_STD_ARCH))
GO_STD_BATCH               ?= 1
CAPSULE_PREBUILT_BIN       := $(GO_STD_OUT)/bin/go-std
CAPSULE_METADATA           := Go standard library tests, GOOS=nonos

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Go library tests
CAPSULE_SUMMARY          := Runs the tests of the Go standard library.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the
# toolchain of the port ($(GO_NONOS), mk/20-build.mk), then batch
# GO_STD_BATCH built into one program by userland/nonos_go/std/build.sh,
# kept only once nonos-native-check holds it to the trap entries of the
# port. A stamp per batch makes a change of batch a new build.
$(GO_STD_OUT)/batch-$(GO_STD_BATCH).stamp:
	mkdir -p $(@D) && rm -f $(GO_STD_OUT)/batch-*.stamp && touch $@

$(GO_STD_OUT)/bin/go-std: $(GO_NONOS) $(GO_STD_OUT)/batch-$(GO_STD_BATCH).stamp \
		$(wildcard userland/nonos_go/std/*.sh userland/nonos_go/std/*.txt userland/nonos_go/std/*/*.go) \
		$(wildcard tools/nonos_go_std/*.py) tools/nonos-native-check tools/nonos_native_check/traps.awk
	bash userland/nonos_go/std/build.sh $(GO_NONOS_DIR) $(GO_STD_OUT)/build $(GO_STD_BATCH) $(GO_STD_ARCH)
	mkdir -p $(@D) && cp $(GO_STD_OUT)/build/go-std $@
