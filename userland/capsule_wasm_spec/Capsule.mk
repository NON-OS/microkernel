# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# wasm_spec: the WebAssembly core spec tests (release row O-R7) driven
# against `wasm --repl` (userland/capsule_wasm) as wasm3 run-spec-test.py
# drives them. spawn_proof starts it when the store carries it ([store]
# wasm_spec, a development image alone); run.sh builds and boots that image.

CAPSULE_BUILD_STD          := std,panic_abort

CAPSULE_SLUG               := wasm-spec
CAPSULE_HANDLE             := wasm_spec
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_wasm_spec
CAPSULE_BIN_NAME           := wasm_spec
CAPSULE_FEATURE            := nonos-capsule-wasm-spec
CAPSULE_NAMESPACE          := systems.nonos.wasm_spec
CAPSULE_SERVICE_ENDPOINT   := service:5232:wasm_spec
CAPSULE_REPLY_ENDPOINT     := reply:5233:endpoint.wasm_spec.reply
# CoreExec | IPC | Memory | FileSystem, for the suite in the store, and
# ProcessSpawn (1 << 44), to start wasm: what std_tests holds.
CAPSULE_REQUIRED_CAPS      := 0x100000000059
# Debug, for the serial lines when it is started on its own.
CAPSULE_OPTIONAL_CAPS      := 0x100
# A development test: only a development seal enrolls it, and its files reach
# only a development image store that asks for them.
CAPSULE_DEV_ONLY           := 1

CAPSULE_IPC_PEERS          := net.dns net.sockets vfs_pool
CAPSULE_SUMMARY          := Runs the WebAssembly conformance tests.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The suite as one file (tools/nonos_wasm_spec bundle), from the checkout
# run.sh fetches and holds to its pins; the flake makes the same file from the
# suite fetched by its hash (tools/nix/capsules.nix).
WASM_SPEC_BUNDLE := target/upstream-wasm/share/wasm-spec/core.bundle
$(WASM_SPEC_BUNDLE): userland/nonos_wasm/spec/run.sh tools/nonos_wasm_spec/bundle.py
	WASM_SPEC_FETCH_ONLY=1 userland/nonos_wasm/spec/run.sh /dev/null target/wasm-spec/fetch
	@mkdir -p $(dir $@)
	cd tools && $(NONOS_PYTHON) -m nonos_wasm_spec bundle ../target/wasm-spec/fetch/dl/suite/core ../$@
