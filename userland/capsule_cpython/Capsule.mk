# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# CPython 3.14 on the NONOS C library (userland/nonos_cpython), one static
# interpreter with every extension module linked in. The capsule declaration
# only: the build is userland/nonos_cpython/build.sh, the Nix one
# tools/nix/capsules.nix (upstream.cpython).

CAPSULE_SLUG               := cpython
CAPSULE_HANDLE             := cpython
CAPSULE_DIR                := userland/capsule_cpython
CAPSULE_BIN_NAME           := cpython
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.cpython
CAPSULE_SERVICE_ENDPOINT   := service:5212:tool.cpython
CAPSULE_REPLY_ENDPOINT     := reply:5213:endpoint.tool.cpython.reply
CAPSULE_REQUIRED_CAPS      := 0x5D
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x15D
CAPSULE_PREBUILT_BIN       := target/upstream-cpython/bin/cpython
CAPSULE_METADATA           := CPython 3.14, NONOS C library

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
include nonos-mk/capsule.mk

# Outside Nix: the C library, then CPython against it. The standard library
# lands beside the interpreter, in target/upstream-cpython/lib.
# The C library comes from its one rule in mk/24-nonos-musl.mk.
target/upstream-cpython/bin/cpython: target/nonos_musl/nonos-cc userland/nonos_cpython/build.sh $(wildcard userland/nonos_cpython/patches/*)
	NONOS_CC=target/nonos_musl/nonos-cc userland/nonos_cpython/build.sh target/upstream-cpython
