# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# go-test: the go tool of the pinned Go, built for NONOS by
# userland/nonos_go/build-tools.sh, beside the compile, asm and link images
# a development kernel carries for it by name (ADR 0006, the go page and
# its go run page). The program is the go tool with the runner of patch
# 0024: `go-test ARGS` runs as `go ARGS` once the runner admits them
# (README.md). A development tool alone: only a development seal
# signs it, with the throwaway keys of that image, and no release image
# carries it. It may hold Debug so its records reach the serial console,
# where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := go-test
CAPSULE_HANDLE             := go-test
CAPSULE_DIR                := userland/capsule_go_test
CAPSULE_BIN_NAME           := go-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.go-test
CAPSULE_SERVICE_ENDPOINT   := service:5270:tool.go-test
CAPSULE_REPLY_ENDPOINT     := reply:5271:endpoint.tool.go-test.reply
# CoreExec | IPC | Memory | FileSystem: the standard library sources, the
# build cache and what is built from them are written under /tmp/go; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
# LocalSign and ProcessSpawn, for a development seal alone (ADR 0006,
# condition C7 of the go run page): the kernel asks them at the registry
# entry under nonos-dev-attest (tool_capsules/start_caps.rs), never in a
# release catalogue (scripts/check_tool_start_caps.py).
CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000
CAPSULE_FEATURE            := nonos-capsule-go-test
GO_TEST_ARCH               := $(if $(filter aarch64,$(NONOS_UPSTREAM_ARCH)),arm64,amd64)
GO_TEST_OUT                := target/upstream-go-test$(NONOS_UPSTREAM_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(GO_TEST_OUT)/bin/go-test
CAPSULE_METADATA           := the go tool on NONOS, with compile, asm and link started by name

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Go programs
CAPSULE_SUMMARY          := Builds and runs Go programs with the go tool.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in go-test.nix: the
# toolchain of the port ($(GO_NONOS), mk/20-build.mk), then the go tool,
# compile, asm and link of its machine by build-tools.sh, each kept only
# once tools/nonos_go_probe/check.py holds it. The kernel carries the three
# tool images of pack/ by name (src/arch/go_tool_images.rs).
$(GO_TEST_OUT)/bin/go-test: $(GO_NONOS) userland/nonos_go/build-tools.sh $(wildcard tools/nonos_go_probe/*.py)
	bash userland/nonos_go/build-tools.sh $(GO_NONOS_DIR) $(GO_TEST_OUT)/tools
	mkdir -p $(@D) $(GO_TEST_OUT)/pack
	for t in compile asm link; do \
		cp $(GO_TEST_OUT)/tools/nonos_$(GO_TEST_ARCH)/go/pkg/tool/nonos_$(GO_TEST_ARCH)/$$t.elf $(GO_TEST_OUT)/pack/$$t.elf; done
	cp $(GO_TEST_OUT)/tools/nonos_$(GO_TEST_ARCH)/go/bin/go.elf $@
