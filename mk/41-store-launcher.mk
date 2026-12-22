# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# The store of the launcher of the development suites.
#
# The files spawn_proof reads of itself (userland/capsule_spawn_proof): it
# waits for its own image before any check, and each copy of itself it starts
# is read from the store, as the std suite and the wasm spec tests it starts
# are. The seal of a development image packs them wherever the kernel starts
# it (nonos-capsule-spawn-proof, tools/nonos_seal/store.py).
NONOS_STORE_SPAWN_PROOF_ENTRIES := \
		--entry /capsules/spawn_proof.elf=$(spawn-proof_BIN) \
		--entry /capsules/spawn_proof.nonos_id_cert.bin=$(spawn-proof_CERT) \
		--entry /capsules/spawn_proof.manifest.bin=$(spawn-proof_MANIFEST) \
		--entry /capsules/spawn_proof.zk_trailer.bin=$(spawn-proof_ATTESTATION)

# The QEMU disk and the stick (mk/40-boot-disk.mk) carry them with either suite,
# NONOS_STD_TESTS=1 or NONOS_WASM_SPEC=1, and are then built after them.
NONOS_STORE_LAUNCHER_ON := $(strip $(NONOS_STD_TESTS)$(NONOS_WASM_SPEC))
NONOS_STORE_ENTRIES += $(if $(NONOS_STORE_LAUNCHER_ON),$(NONOS_STORE_SPAWN_PROOF_ENTRIES))
NONOS_STORE_LAUNCHER_DEPS := $(if $(NONOS_STORE_LAUNCHER_ON),$(spawn-proof_ARTIFACTS))
$(QEMU_BLK_STORE_STAMP) nonos-mk-usb-img: $(NONOS_STORE_LAUNCHER_DEPS)
