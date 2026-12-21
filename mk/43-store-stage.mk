# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# The store of the stage lane (ADR 0004): the two images the booted stage
# tests of capsule_attack and capsule_spawn_proof ask the installer to load,
# stage_pad of 16 MiB (userland/capsule_stage_pad) and stage_page of one
# page (userland/capsule_stage_page). Without them each test prints a note
# or a SKIP line and tries nothing, so only this lane carries them: the QEMU
# disk and the stick take them with NONOS_STAGE_TESTS=1, beside a kernel
# built with nonos-staged-load. The two capsules are registered here, not in
# 20-build.mk, so that file stays as it is; 60-nix.mk, read after this one,
# lists them in the catalogue.
include userland/capsule_stage_pad/Capsule.mk
include userland/capsule_stage_page/Capsule.mk
# The broker kill of the lane (userland/capsule_stage_reaper), the one test
# capsule with ProcessControl: no store carries it, the kernel built with
# nonos-capsule-stage-reaper starts it, so its artifacts come before that
# kernel.
include userland/capsule_stage_reaper/Capsule.mk

NONOS_STORE_STAGE_ENTRIES := \
		--entry /capsules/stage_pad.elf=$(stage-pad_BIN) \
		--entry /capsules/stage_pad.nonos_id_cert.bin=$(stage-pad_CERT) \
		--entry /capsules/stage_pad.manifest.bin=$(stage-pad_MANIFEST) \
		--entry /capsules/stage_pad.zk_trailer.bin=$(stage-pad_ATTESTATION) \
		--entry /capsules/stage_page.elf=$(stage-page_BIN) \
		--entry /capsules/stage_page.nonos_id_cert.bin=$(stage-page_CERT) \
		--entry /capsules/stage_page.manifest.bin=$(stage-page_MANIFEST) \
		--entry /capsules/stage_page.zk_trailer.bin=$(stage-page_ATTESTATION)

NONOS_STORE_ENTRIES += $(if $(NONOS_STAGE_TESTS),$(NONOS_STORE_STAGE_ENTRIES))
$(QEMU_BLK_STORE_STAMP) nonos-mk-usb-img: $(if $(NONOS_STAGE_TESTS),$(stage-pad_ARTIFACTS) $(stage-page_ARTIFACTS))

# No kernel feature reaches a capsule, so the installer of the lane is built
# with its own nonos-staged-load, the read of a launcher image into a mapping
# and the record caps (ADR 0004, books page); every other build reads as
# main did. Both are part of the flip of the feature. A prebuilt installer
# from NONOS_CAPSULE_BINS would drop that feature, so the lane refuses one.
ifneq ($(NONOS_STAGE_TESTS),)
$(if $(NONOS_CAPSULE_BINS),$(error NONOS_STAGE_TESTS builds its own installer; unset NONOS_CAPSULE_BINS))
installer_CARGO_FEATURES := $(strip $(installer_CARGO_FEATURES) nonos-staged-load)
nonos-mk-from-config: $(stage-reaper_ARTIFACTS)
endif
