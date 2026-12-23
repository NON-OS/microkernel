# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# wasm: the WebAssembly runtime (userland/nonos_wasm), wasm3 interpreter
# with this tree WASI preview 1 on the NONOS C library. The build is
# userland/nonos_wasm/build.sh. A development tool: a development seal signs
# it with the rest of the dev set; a release ships it only once the release
# the ceremony of the signer makes its publisher keys (userland/nonos_wasm/README.md, "Signing").
# The spec tests drive it from the store (userland/capsule_wasm_spec).

CAPSULE_SLUG               := wasm
CAPSULE_HANDLE             := wasm
CAPSULE_DIR                := userland/capsule_wasm
CAPSULE_BIN_NAME           := wasm
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.wasm
CAPSULE_SERVICE_ENDPOINT   := service:5218:tool.wasm
CAPSULE_REPLY_ENDPOINT     := reply:5219:endpoint.tool.wasm.reply
# CoreExec | IPC | Memory | FileSystem: a module reads and writes the
# directories it is given.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console. A module starts no program and has no
# network: WASI preview 1 has neither.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
# Built for the machine the user target names, the C library and wasm each
# into a directory of their own. A machine the C library has no port for
# stops its build, so this capsule is never built for one target as another.
WASM_ARCH                  := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
WASM_SUFFIX                := $(if $(filter x86_64,$(WASM_ARCH)),,-$(WASM_ARCH))
WASM_OUT                   := target/upstream-wasm$(WASM_SUFFIX)
WASM_MUSL                  := target/nonos_musl$(WASM_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(WASM_OUT)/bin/wasm
CAPSULE_METADATA           := wasm, wasm3 with WASI preview 1 on the NONOS C library
# A development tool until the release signer seals it: a development image
# with nonos-capsule-wasm embeds it (src/userspace/tool_capsules/dev_tools.rs).
CAPSULE_FEATURE            := nonos-capsule-wasm
CAPSULE_DEV_ONLY           := 1

# What the NONOS C library sends to (files, names, sockets for WASI sock_*),
# as CPython on the same library.
CAPSULE_IPC_PEERS          := net.dns net.sockets vfs_pool
CAPSULE_LABEL            := WebAssembly
CAPSULE_SUMMARY          := Runs WebAssembly programs.
CAPSULE_KIND             := runtime
include nonos-mk/capsule.mk

# The C library comes from its one rule in mk/24-nonos-musl.mk.
$(WASM_OUT)/bin/wasm: $(WASM_MUSL)/nonos-cc userland/nonos_wasm/build.sh userland/nonos_wasm/sources.sha256 \
		$(wildcard userland/nonos_wasm/patches/* userland/nonos_wasm/wasi/*)
	NONOS_CC=$(WASM_MUSL)/nonos-cc userland/nonos_wasm/build.sh $(WASM_OUT) $(WASM_ARCH)
