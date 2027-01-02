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
# ProcessSpawn, for a development seal alone: subprocess starting a signed
# program of the store, not a second interpreter, which is past the program
# file a caller may hand the kernel (README.md). A development kernel grants it
# (tool_capsules/dev_tools.rs, configure_embedded). A release seal never
# reads this, and a release kernel strips the bit from every tool namespace
# (release_strip.rs, security/local_build/sign_mask.rs).
CAPSULE_DEV_OPTIONAL_CAPS  := 0x100000000000
# Built for the machine the user target names: the C library and CPython
# both, each into a directory of its own. A machine the C library has no
# port for stops its build, so this capsule is never built for one target
# as another.
CPYTHON_ARCH               := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
CPYTHON_SUFFIX             := $(if $(filter x86_64,$(CPYTHON_ARCH)),,-$(CPYTHON_ARCH))
CPYTHON_OUT                := target/upstream-cpython$(CPYTHON_SUFFIX)
CPYTHON_MUSL               := target/nonos_musl$(CPYTHON_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(CPYTHON_OUT)/bin/cpython
CAPSULE_METADATA           := CPython 3.14, NONOS C library

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
CAPSULE_LABEL            := Python
CAPSULE_SUMMARY          := Runs Python programs.
CAPSULE_KIND             := runtime
include nonos-mk/capsule.mk

# Outside Nix: the C library, then CPython against it. The standard library
# lands beside the interpreter, in $(CPYTHON_OUT)/lib. The C library comes
# from its one rule in mk/24-nonos-musl.mk, for the machine CPYTHON_ARCH names.
$(CPYTHON_OUT)/bin/cpython: $(CPYTHON_MUSL)/nonos-cc $(wildcard userland/nonos_cpython/*.sh userland/nonos_cpython/*.patch userland/nonos_cpython/patches/*)
	NONOS_CC=$(CPYTHON_MUSL)/nonos-cc userland/nonos_cpython/build.sh $(CPYTHON_OUT) $(CPYTHON_ARCH)
