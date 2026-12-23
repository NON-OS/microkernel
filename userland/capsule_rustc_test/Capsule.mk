# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# rustc-test: rustc of the pinned nightly, built for NONOS by
# userland/nonos_rustc, run in this one program as a library: it compiles,
# links and runs hello world, then builds ripgrep from its sources and the
# vendored crates its Cargo.lock pins with cargo, offline, and runs it, one
# record a step (userland/nonos_rustc/drive). Run from the Terminal:
# `rustc-test`, or `rustc-test N` from step N, each start one fresh run
# with no resume. A development tool alone: only a
# development seal signs it, with the throwaway keys of that image, and no
# release image carries it. It may hold Debug so its records reach the
# serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := rustc-test
CAPSULE_HANDLE             := rustc-test
CAPSULE_DIR                := userland/capsule_rustc_test
CAPSULE_BIN_NAME           := rustc-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.rustc-test
CAPSULE_SERVICE_ENDPOINT   := service:5264:tool.rustc-test
CAPSULE_REPLY_ENDPOINT     := reply:5265:endpoint.tool.rustc-test.reply
# CoreExec | IPC | Memory | FileSystem: the carried toolchain, the sources
# and what is built from them are written under /tmp/rustc; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
# LocalSign and ProcessSpawn, for a development seal alone (ADR 0006,
# the entry page of the plan): the kernel asks them at the registry entry
# under nonos-dev-attest (tool_capsules/start_caps.rs), never in a release
# catalogue (scripts/check_tool_start_caps.py).
CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000
CAPSULE_FEATURE            := nonos-capsule-rustc-test
# x86_64 alone: rustc runs as x86_64-unknown-linux-musl on the C library.
RUSTC_TEST_OUT             := target/upstream-rustc-test
RUSTC_TEST_MUSL            := target/nonos_musl
CAPSULE_PREBUILT_BIN       := $(RUSTC_TEST_OUT)/bin/rustc-test
CAPSULE_METADATA           := rustc and cargo on NONOS, hello world and ripgrep built and run

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Rust compiler test
CAPSULE_SUMMARY          := Builds and runs Rust programs with rustc and cargo.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, libc++ on it, then rustc, cargo, rust-lld and rustc-test
# (userland/nonos_rustc/build.sh fetches and checks the pinned Rust source
# and ripgrep, vendors its crates to their pin, runs the Rust bootstrap and
# keeps each program only once nonos-native-check holds it).
$(RUSTC_TEST_OUT)/bin/rustc-test: $(RUSTC_TEST_MUSL)/nonos-cc userland/nonos_libcxx/build.sh \
		$(wildcard userland/nonos_rustc/* userland/nonos_rustc/drive/* userland/nonos_rustc/test/*) \
		$(wildcard userland/nonos_rustc/patches/* tools/nonos_rustc/*.py) toolchain/nonos-std/apply.sh
	NONOS_SYSROOT=$(RUSTC_TEST_MUSL)/sysroot userland/nonos_libcxx/build.sh $(RUSTC_TEST_OUT)/libcxx x86_64
	NONOS_MUSL=$(RUSTC_TEST_MUSL) NONOS_LIBCXX=$(RUSTC_TEST_OUT)/libcxx bash userland/nonos_rustc/build.sh $(RUSTC_TEST_OUT)/rust
	mkdir -p $(@D) && cp $(RUSTC_TEST_OUT)/rust/bin/rustc-test $@
