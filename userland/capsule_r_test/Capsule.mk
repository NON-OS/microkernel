# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# r-test: R 4.6.2 of userland/nonos_r, built for the NONOS C library with
# the base packages linked in, as one program, with the runner of
# userland/nonos_r/suite in place of the main of R. It places R_HOME and
# the chosen test files of the release from /toolchains/r-test/r-test.pack
# and runs one file a process, as `R --vanilla < FILE` runs it under
# make check. Run from the Terminal: `r-test`, `r-test resume` for each
# file after it, or `r-test N` from line N of the case list. A development
# tool alone: only a development seal signs it, with the throwaway keys of
# that image, and no release image carries it. It may hold Debug so its
# records reach the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := r-test
CAPSULE_HANDLE             := r-test
CAPSULE_DIR                := userland/capsule_r_test
CAPSULE_BIN_NAME           := r-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.r-test
CAPSULE_SERVICE_ENDPOINT   := service:5274:tool.r-test
CAPSULE_REPLY_ENDPOINT     := reply:5275:endpoint.tool.r-test.reply
# CoreExec | IPC | Memory | FileSystem: the pack read from the store, R_HOME,
# the test files, the output of each file and the place of the run written
# under /tmp; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-r-test
# x86_64 alone: the flang-rt and R of userland/nonos_r have no other port yet.
R_TEST_OUT                 := target/upstream-r-test
CAPSULE_PREBUILT_BIN       := $(R_TEST_OUT)/bin/r-test
CAPSULE_METADATA           := R regression tests, R on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := R tests
CAPSULE_SUMMARY          := Runs the regression tests of R.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of what the Nix build makes in tools/nix/r-test.nix: the C
# library and libc++, then R, flang-rt, the libraries, the host R, r-test
# and its pack (userland/nonos_r/build.sh, long: two jobs). The flang and
# the flang-rt source are those of the development shell (NONOS_FLANG,
# NONOS_FLANG_RT_SRC), never one found on PATH. The seal lays the pack in
# NONOS-TOOLS as /toolchains/r-test/r-test.pack (mk/42-store-r-test.mk).
$(R_TEST_OUT)/bin/r-test: target/nonos_musl/nonos-cc userland/nonos_r/build.sh \
		$(wildcard userland/nonos_r/*.sh userland/nonos_r/*.c userland/nonos_r/*.patch userland/nonos_r/configure.args) \
		$(wildcard userland/nonos_r/suite/* tools/nonos_r/*.py) userland/nonos_ruby/suite/unpack.h \
		userland/nonos_perl/suite/place.h tools/nonos_ruby/pack.py
	NONOS_SYSROOT=target/nonos_musl/sysroot userland/nonos_libcxx/build.sh target/nonos_libcxx x86_64
	bash userland/nonos_r/build.sh $(R_TEST_OUT)
