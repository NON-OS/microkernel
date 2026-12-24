# The build pipeline. Userland capsules (via userland/*/Capsule.mk), the kernel
# itself, dual Ed25519 + ML-DSA-65 signing, and the transparent post-quantum
# STARK attestation for the kernel and every capsule. This is where make,
# make qemu, and make from-config all resolve their real work.

.PHONY: nonos-mk-check-driver-ahci-keys nonos-mk-check-driver-e1000-keys nonos-mk-check-driver-hda-keys nonos-mk-check-driver-i2c-hid-keys nonos-mk-check-driver-i2c-pci-keys nonos-mk-check-driver-iwlwifi-keys nonos-mk-check-driver-nvme-keys nonos-mk-check-driver-rtl8139-keys nonos-mk-check-driver-rtl8169-keys nonos-mk-check-driver-rtl8821ce-keys nonos-mk-check-driver-usb-msc-keys nonos-mk-check-driver-virtio-gpu-keys nonos-mk-check-ps2-input-keys nonos-mk-check-ramfs-keys nonos-mk-check-virtio-blk-keys nonos-mk-check-virtio-net-keys nonos-mk-check-virtio-rng-keys nonos-mk-check-xhci-keys nonos-mk-crypto nonos-mk-driver-ahci nonos-mk-driver-ahci-sign nonos-mk-driver-e1000 nonos-mk-driver-e1000-sign nonos-mk-driver-hda nonos-mk-driver-hda-sign nonos-mk-driver-i2c-hid nonos-mk-driver-i2c-hid-sign nonos-mk-driver-i2c-pci nonos-mk-driver-i2c-pci-sign nonos-mk-driver-iwlwifi nonos-mk-driver-iwlwifi-sign nonos-mk-driver-nvme nonos-mk-driver-nvme-sign nonos-mk-driver-rtl8139 nonos-mk-driver-rtl8139-sign nonos-mk-driver-rtl8169 nonos-mk-driver-rtl8169-sign nonos-mk-driver-rtl8821ce nonos-mk-driver-rtl8821ce-sign nonos-mk-driver-usb-msc nonos-mk-driver-usb-msc-sign nonos-mk-driver-virtio-gpu nonos-mk-driver-virtio-gpu-sign nonos-mk-entropy nonos-mk-keyring nonos-mk-market nonos-mk-proof-io nonos-mk-proof-io-sign nonos-mk-ps2-input nonos-mk-ps2-input-sign nonos-mk-ramfs nonos-mk-ramfs-sign nonos-mk-vfs nonos-mk-virtio-blk nonos-mk-virtio-blk-sign nonos-mk-virtio-net nonos-mk-virtio-net-sign nonos-mk-virtio-rng nonos-mk-virtio-rng-sign nonos-mk-wallpaper nonos-mk-xhci nonos-mk-xhci-sign nonos-mk-all-capsules-attested nonos-mk-attest nonos-mk-attestation nonos-mk-attestation-receipt nonos-mk-bootloader nonos-mk-capsules nonos-mk-check nonos-mk-check-trust-keys nonos-mk-check-trust-manifest nonos-mk-core nonos-mk-core-attested nonos-mk-desktop-gui-prod nonos-mk-smp-prod nonos-mk-ethernet-prod nonos-mk-esp nonos-mk-from-config nonos-mk-host-trust-verify nonos-mk-libc nonos-mk-marketplace-abi nonos-mk-marketplace-index-tool nonos-mk-menuconfig nonos-mk-sign nonos-mk-terminal-test nonos-mk-trust-policy nonos-mk-usb-img nonos-mk-userland-clean nonos-mk-verify-capsule-attest nonos-mk-verify-trust nonos-mk-zerostate nonos-mk-attest-report

# Transparent STARK enrollment tool, the production capsule attestation prover.
# Its boot aggregate reads the kernel's own check (#[path]) and proves with
# stark-core, so a change to either builds it, and so proves it, again.
STARK_ENROLL_SRCS := $(shell find nonos-stark-enroll/src src/security/boot_aggregate \
                       stark-attest/crates/stark-core/src -type f -name '*.rs' 2>/dev/null) \
                     stark-attest/crates/stark-core/Cargo.toml \
                     tools/nonos-apple-boot-object/src/stage_measure.rs \
                     tools/nonos-apple-boot-object/src/elf_symbol.rs \
                     nonos-stark-enroll/Cargo.toml
$(NONOS_STARK_ENROLL): nonos-mk-check-deps $(STARK_ENROLL_SRCS)
	@echo "Building transparent STARK enrollment tool..."
	@cd nonos-stark-enroll && RUSTFLAGS="" RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --target $(HOST_TARGET)

nonos-mk-verify-capsule-attest: nonos-mk-all-capsules-attested
	@printf "\n  transparent capsule attestation is kernel-verified at spawn\n\n"

# Self-verification of the shipped image. Five independent checks, each with a
# different source of truth, so no single compromised input passes quietly:
#   A  the trust artifact ledger, against the baked SHA-256 list
#   B  every manifest signature, Ed25519 + ML-DSA-65 against the trust anchor
#   C  the .nonos.caps section of every binary, against the manifest it shipped with
#   D  every STARK membership trailer, re-verified with the same nonos-stark
#      gate the kernel runs at spawn and the bootloader runs before the jump
#   E  the policy root proven in D, byte-embedded in the kernel that boots
# Fail-closed: the first failure stops the build claiming to be verified.
.PHONY: nonos-mk-verify-image
nonos-mk-verify-image: $(NONOS_STARK_ENROLL) $(CAPSULE_SIGN_BIN)
	@echo "Self-verifying the image..."
	@echo "  [A] trust artifact ledger"
	@$(MAKE) --no-print-directory nonos-mk-check-trust-manifest >/dev/null
	@echo "        ok    baked SHA-256 ledger matches the tree"
	@echo "  [B] manifest signatures (Ed25519 + ML-DSA-65, trust anchor policy)"
	@t0=$$(date +%s); $(foreach s,$(NONOS_ENROLLED_CAPSULES),\
		$(CAPSULE_SIGN_BIN) verify-manifest \
			--manifest $($(s)_MANIFEST) --cert $($(s)_CERT) \
			--policy $(NONOS_TRUST_ANCHOR_POLICY_BIN) >/dev/null || exit 1;) \
	echo "        ok    $(words $(NONOS_ENROLLED_CAPSULES)) manifests verify ($$(($$(date +%s)-t0))s)"
	@echo "  [C] declared capabilities (.nonos.caps vs the signed manifest)"
	@t0=$$(date +%s); $(foreach s,$(NONOS_ENROLLED_CAPSULES),\
		$(NONOS_CAPS_CHECK) $($(s)_BIN) \
			--manifest-caps $($(s)_REQUIRED_CAPS) --allow-missing >/dev/null || exit 1;) \
	echo "        ok    $(words $(NONOS_ENROLLED_CAPSULES)) binaries declare what their manifests grant ($$(($$(date +%s)-t0))s)"
	@echo "  [D] STARK membership proofs (the gate the kernel runs at spawn)"
	@# No output piping here: a pipe would let the pipeline's last command mask
	@# the verifier's exit code, and a verifier that cannot fail the build is
	@# decoration. The tool's own per-capsule lines are the evidence.
	@$(NONOS_STARK_ENROLL) verify $(ZK_CAPSULE_ROOT) \
		$(foreach s,$(NONOS_ENROLLED_CAPSULES),$($(s)_REQUIRED_CAPS):$($(s)_BIN):$($(s)_ATTESTATION))
	@if [ -f "$(KERNEL_ATTEST_ROOT_BIN)" ] && [ -f "$(KERNEL_ATTEST_TRAILER)" ] && [ -f "$(dir $(KERNEL_ATTEST_TRAILER))kernel.enrolled.elf" ]; then \
		$(NONOS_STARK_ENROLL) verify-kernel "$(KERNEL_ATTEST_ROOT_BIN)" \
			"$(dir $(KERNEL_ATTEST_TRAILER))kernel.enrolled.elf" "$(KERNEL_ATTEST_TRAILER)" || exit 1; \
	else \
		echo "        --    kernel self-attestation artifacts not present in this profile"; \
	fi
	@if [ -f "$(BOOTLOADER_ATTEST_ROOT_BIN)" ] && [ -f "$(BOOTLOADER_ATTEST_TRAILER)" ]; then \
		$(NONOS_STARK_ENROLL) verify-bootloader "$(BOOTLOADER_ATTEST_ROOT_BIN)" \
			"$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi" "$(BOOTLOADER_ATTEST_TRAILER)" || exit 1; \
	else \
		echo "        --    bootloader attestation artifacts not present in this profile"; \
	fi
	@echo "  [E] root embedding + build receipt"
	@$(NONOS_PYTHON) scripts/build_receipt.py \
		--policy-root "$(ZK_CAPSULE_ROOT)" \
		--kernel-attest-root "$(KERNEL_ATTEST_ROOT_BIN)" \
		--bootloader "$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi" \
		--enrolled-elf "$(dir $(KERNEL_ATTEST_TRAILER))kernel.enrolled.elf" \
		--kernel "$(TARGET_DIR)/kernel_attested.bin" \
		--artifact "$(TARGET_DIR)/nonos.iso" \
		--artifact "$(ESP_DIR)/EFI/nonos/kernel.bin" \
		--out "$(TARGET_DIR)/attestation/build-receipt.json"

nonos-mk-attest-report:
	@printf "\n  kernel attestation root   %s\n\n" "$(NONOS_KERNEL_ROOT_FPR)"

nonos-mk-attestation: $(TARGET_DIR)/kernel_attested.bin

NONOS_RECEIPT ?= target/attestation-receipt.txt
nonos-mk-attestation-receipt: $(TARGET_DIR)/kernel_attested.bin
	@mkdir -p $(dir $(NONOS_RECEIPT))
	@printf "# NONOS attestation\nkernel root %s\nkernel %s\n" \
		"$(NONOS_KERNEL_ROOT_FPR)" "$(TARGET_DIR)/kernel_attested.bin" > $(NONOS_RECEIPT)
	@cat $(NONOS_RECEIPT)

EMBED_TOOL_SRCS := $(shell find $(BOOTLOADER_DIR)/tools/embed-trailer/src -type f -name '*.rs' 2>/dev/null) \
                   $(BOOTLOADER_DIR)/tools/embed-trailer/Cargo.toml
$(EMBED_TOOL): nonos-mk-check-deps $(EMBED_TOOL_SRCS)
	@echo "Building the trailer embed tool..."
	@cd $(BOOTLOADER_DIR)/tools/embed-trailer && RUSTFLAGS="" RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --target $(HOST_TARGET)

SIGN_TOOL_SRCS := $(shell find $(BOOTLOADER_DIR)/tools/sign-kernel/src -type f -name '*.rs' 2>/dev/null) \
                  $(BOOTLOADER_DIR)/tools/sign-kernel/Cargo.toml
$(SIGN_TOOL): nonos-mk-check-deps $(SIGN_TOOL_SRCS)
	@echo "Building kernel signing tool..."
	@cd $(BOOTLOADER_DIR)/tools/sign-kernel && RUSTFLAGS="" RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --target $(HOST_TARGET)

# Bootloader
#
# The .efi target is a real file; it must depend only on real
# input files so make mtime check can short-circuit re-entry.
# Phony prerequisites would force `cargo build` on every smoke
# run even when no source has changed. Toolchain and key bootstrap
# are tracked via real stamp/key files instead.

BOOTLOADER_SRCS := $(shell find $(BOOTLOADER_DIR)/src -type f -name '*.rs' 2>/dev/null) \
                   $(BOOTLOADER_DIR)/Cargo.toml \
                   $(BOOTLOADER_DIR)/Cargo.lock \
                   $(BOOTLOADER_DIR)/build.rs

# The toolchain is the flake shell, rust-src included, so this only checks
# that one is on PATH; nothing is installed from here.
$(TARGET_DIR)/.nonos-toolchain.stamp:
	@mkdir -p $(TARGET_DIR)
	@test -d "$$(rustc --print sysroot)/lib/rustlib/src/rust/library" || { \
		echo "no rust-src on PATH: run make from the flake's shell (nix develop)"; exit 1; }
	@touch $@

# Bootloader security policy, selected at compile time. The loader refuses to
# build without an explicit policy (no silent default), so this is never
# ambiguous. `standard-qemu` boots under emulation while still enforcing the
# kernel signature and ZK attestation; a real production image MUST be built
# with BOOTLOADER_POLICY=production (Hardened: Secure Boot + TPM measured boot
# are mandatory and a missing one halts the boot).
BOOTLOADER_POLICY ?= standard-qemu

# When NONOS_TRUST_ANCHOR_PUBKEY points at a 32-byte public key, the bootloader
# bakes the trust anchor from it directly and the private signing seed is never
# read at build time. Production build/CI machines set this and hold no secret;
# the machine of only the offline signer holds the seed for the sign step.
NONOS_TRUST_ANCHOR_PUBKEY ?=

$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi: \
		$(BOOTLOADER_SRCS) \
		$(if $(NONOS_TRUST_ANCHOR_PUBKEY),$(NONOS_TRUST_ANCHOR_PUBKEY),$(SIGNING_KEY)) \
		$(KERNEL_MLDSA65_PUB) \
		$(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building UEFI bootloader (policy: $(BOOTLOADER_POLICY))..."
	$(eval SIGNING_KEY_ABS := $(if $(filter /%,$(SIGNING_KEY)),$(SIGNING_KEY),$(shell pwd)/$(SIGNING_KEY)))
	@cd $(BOOTLOADER_DIR) && \
		$(if $(NONOS_TRUST_ANCHOR_PUBKEY),NONOS_TRUST_ANCHOR_PUBKEY=$(abspath $(NONOS_TRUST_ANCHOR_PUBKEY)),NONOS_SIGNING_KEY=$(SIGNING_KEY_ABS)) \
		NONOS_MLDSA65_PUBKEY=$(abspath $(KERNEL_MLDSA65_PUB)) \
		NONOS_KERNEL_ATTEST_ROOT=$(abspath $(KERNEL_ATTEST_ROOT_BIN)) \
		$(if $(wildcard $(NONOS_TRUST_DIR)/policy/device_policy_p256.pub),NONOS_DEVICE_POLICY_PUBKEY=$(abspath $(NONOS_TRUST_DIR)/policy/device_policy_p256.pub)) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		RUSTFLAGS='-C panic=abort -C target-feature=+crt-static --cfg curve25519_dalek_backend="serial" --remap-path-prefix=$(abspath .)=/nonos -Zlocation-detail=none -C link-arg=/DEBUG:NONE' \
		$(CARGO) build --target x86_64-unknown-uefi --release \
			--features $(BOOTLOADER_POLICY)
# The RUSTFLAGS line above is authoritative and mirrors the target
# flags in nonos-bootloader/.cargo/config.toml, which cargo ignores
# whenever the env var is set. The two additions make the loader
# byte-reproducible: checkout paths would otherwise reach the binary
# through panic locations, and the debug directory of the linker carries a
# PDB record no UEFI release has any use for. -Zlocation-detail=none then
# drops the relative src/...rs path the remap leaves in each panic location
#.

nonos-mk-bootloader: $(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi

# The same loader for aarch64-unknown-uefi, which leaves UEFI by the arm64
# boot protocol (nonos-bootloader/src/arch/aarch64). It is the loader that
# U-Boot UEFI would start on a board, and under m1n1 on Apple silicon.
#
# The loader checks the kernel self-attestation against the root baked in
# here before it jumps, and refuses every kernel when that root is zero, in
# every policy. So ARM_KERNEL_ATTEST_ROOT_BIN names an aarch64 kernel
# enrolled root (nonos-stark-enroll kernel <elf> <root> <trailer>). The
# x86_64 root is never passed: it vouches for a different image. Without a
# root a standard or production build stops in build.rs and says so.
ARM_BOOTLOADER_POLICY ?= $(BOOTLOADER_POLICY)
ARM_KERNEL_ATTEST_ROOT_BIN ?=
ARM_BOOT_EFI := $(BOOTLOADER_DIR)/target/aarch64-unknown-uefi/release/nonos_boot.efi

$(ARM_BOOT_EFI): \
		$(BOOTLOADER_SRCS) \
		$(if $(NONOS_TRUST_ANCHOR_PUBKEY),$(NONOS_TRUST_ANCHOR_PUBKEY),$(SIGNING_KEY)) \
		$(KERNEL_MLDSA65_PUB) \
		$(ARM_KERNEL_ATTEST_ROOT_BIN) \
		$(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building UEFI bootloader for aarch64 (policy: $(ARM_BOOTLOADER_POLICY))..."
	$(eval SIGNING_KEY_ABS := $(if $(filter /%,$(SIGNING_KEY)),$(SIGNING_KEY),$(shell pwd)/$(SIGNING_KEY)))
	@cd $(BOOTLOADER_DIR) && \
		$(if $(NONOS_TRUST_ANCHOR_PUBKEY),NONOS_TRUST_ANCHOR_PUBKEY=$(abspath $(NONOS_TRUST_ANCHOR_PUBKEY)),NONOS_SIGNING_KEY=$(SIGNING_KEY_ABS)) \
		NONOS_MLDSA65_PUBKEY=$(abspath $(KERNEL_MLDSA65_PUB)) \
		NONOS_KERNEL_ATTEST_ROOT=$(if $(ARM_KERNEL_ATTEST_ROOT_BIN),$(abspath $(ARM_KERNEL_ATTEST_ROOT_BIN))) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		RUSTFLAGS='-C panic=abort -C target-feature=+crt-static --cfg curve25519_dalek_backend="serial" --remap-path-prefix=$(abspath .)=/nonos -Zlocation-detail=none -C link-arg=/DEBUG:NONE' \
		$(CARGO) build --target aarch64-unknown-uefi --release \
			--features $(ARM_BOOTLOADER_POLICY)

.PHONY: nonos-mk-arm-bootloader
nonos-mk-arm-bootloader: $(ARM_BOOT_EFI)

# An aarch64 ESP the loader above boots from: the kernel enrolled, signed and
# carrying its self-attestation trailer, and a loader built against that
# the root of the kernel. The steps are the x86_64 chain (kernel_signed.bin,
# KERNEL_ATTEST_STAMP, kernel_attested.bin), with the same tools, which read
# an ELF of either architecture.
#
# Enrollment runs on a snapshot of the ELF, and the snapshot is what gets
# signed, so the bytes the root measures are the bytes the loader is handed
# even if a later build relinks the loose ELF. The recipe runs every step each
# time: enrollment takes about a minute, and a root left over from another
# build of the kernel would only make the loader refuse it.
ARM_KERNEL_ELF := $(TARGET_DIR)/aarch64-nonos/release/nonos-kernel
ARM_ATTEST_DIR := $(TARGET_DIR)/aarch64-attest
ARM_ATTEST_ROOT := $(ARM_ATTEST_DIR)/kernel_attest_root.bin
ARM_ATTEST_TRAILER := $(ARM_ATTEST_DIR)/kernel.zk_trailer.bin
ARM_ESP_DIR := $(TARGET_DIR)/esp-aarch64

# The evidence the kernel checks the aarch64 loader against, as nonos-mk-esp
# lays it out for x86_64: the STARK trailer of the loader under a root of its own,
# and the boot-root record a device policy key signs for that root. The root
# is that of the arm loader, never the x86_64 one in the trust tree, so it lives
# beside the build. A signed record for it, when a maintainer has made one,
# is ARM_BOOT_ROOT_APPROVAL; without one the scratch policy key signs, and
# without that key the ESP carries neither file and the kernel stops at its
# check of the loader, as it did before.
ARM_BOOT_ATTEST_DIR := $(TARGET_DIR)/aarch64-boot-attest
ARM_BOOT_ATTEST_ROOT := $(ARM_BOOT_ATTEST_DIR)/bootloader_attest_root.bin
ARM_BOOT_ATTEST_TRAILER := $(ARM_BOOT_ATTEST_DIR)/bootloader.zk_trailer.bin
ARM_BOOT_ROOT_RECORD := $(ARM_BOOT_ATTEST_DIR)/boot_root.approval
ARM_BOOT_ROOT_APPROVAL ?= $(NONOS_TRUST_DIR)/policy/boot_root_aarch64.approval

.PHONY: nonos-mk-arm-esp nonos-mk-arm-esp-run
nonos-mk-arm-esp: nonos-mk-ensure-signing-key $(SIGN_TOOL) $(EMBED_TOOL) $(NONOS_STARK_ENROLL)
	@$(MAKE) --no-print-directory nonos-mk-arm
	@echo "Enrolling the aarch64 kernel self-attestation..."
	@rm -rf $(ARM_ATTEST_DIR) && mkdir -p $(ARM_ATTEST_DIR)
	@cp $(ARM_KERNEL_ELF) $(ARM_ATTEST_DIR)/kernel.enrolled.elf
	@$(NONOS_STARK_ENROLL) kernel $(ARM_ATTEST_DIR)/kernel.enrolled.elf \
		$(ARM_ATTEST_ROOT) $(ARM_ATTEST_TRAILER)
	@echo "Signing the aarch64 kernel (Ed25519 + ML-DSA-65, rollback index $(NONOS_ROLLBACK_INDEX))..."
	@$(SIGN_TOOL) --key $(KERNEL_SIGNING_KEY) --input $(ARM_ATTEST_DIR)/kernel.enrolled.elf \
		--output $(ARM_ATTEST_DIR)/kernel_signed.bin \
		--mldsa65-key $(KERNEL_MLDSA65_KEY) \
		--mldsa65-pub $(KERNEL_MLDSA65_PUB) \
		--rollback-index $(NONOS_ROLLBACK_INDEX) \
		--verify
	@$(EMBED_TOOL) --input $(ARM_ATTEST_DIR)/kernel_signed.bin \
		--output $(ARM_ATTEST_DIR)/kernel_attested.bin --proof-file $(ARM_ATTEST_TRAILER)
	@$(MAKE) --no-print-directory nonos-mk-arm-bootloader \
		ARM_KERNEL_ATTEST_ROOT_BIN=$(abspath $(ARM_ATTEST_ROOT))
	@rm -rf $(ARM_ESP_DIR)
	@mkdir -p $(ARM_ESP_DIR)/EFI/Boot $(ARM_ESP_DIR)/EFI/nonos
	@cp $(ARM_BOOT_EFI) $(ARM_ESP_DIR)/EFI/Boot/BOOTAA64.EFI
	@cp $(ARM_ATTEST_DIR)/kernel_attested.bin $(ARM_ESP_DIR)/EFI/nonos/kernel.bin
	@$(MAKE) --no-print-directory nonos-mk-arm-boot-evidence
	@if [ -f $(ARM_BOOT_ROOT_RECORD) ]; then \
		cp $(ARM_BOOT_ATTEST_TRAILER) $(ARM_ESP_DIR)/EFI/nonos/bootloader.trailer; \
		cp $(ARM_BOOT_ROOT_RECORD) $(ARM_ESP_DIR)/EFI/nonos/boot_root.approval; \
	fi
	@echo "aarch64 ESP: $(ARM_ESP_DIR)"

# Enroll the aarch64 loader as built and write the record for its root. Kept
# when the root and trailer on disk already prove these exact bytes, as
# nonos-mk-bootloader-attest keeps the x86_64 one: a proof is not
# deterministic, and enrolling takes over a minute. Skipped, with a line
# saying so, when there is no record to pair the trailer with.
.PHONY: nonos-mk-arm-boot-evidence
nonos-mk-arm-boot-evidence: $(NONOS_STARK_ENROLL)
	@rm -f $(ARM_BOOT_ROOT_RECORD)
	@if [ ! -f "$(ARM_BOOT_ROOT_APPROVAL)" ] && [ ! -f "$(DEVICE_POLICY_KEY)" ]; then \
		echo "aarch64 boot evidence: none, no record at $(ARM_BOOT_ROOT_APPROVAL) and no policy key at $(DEVICE_POLICY_KEY);"; \
		echo "  the kernel will stop at its check of the loader"; \
		exit 0; \
	fi; \
	mkdir -p $(ARM_BOOT_ATTEST_DIR); \
	if [ -f $(ARM_BOOT_ATTEST_ROOT) ] && [ -f $(ARM_BOOT_ATTEST_TRAILER) ] && \
		$(NONOS_STARK_ENROLL) verify-bootloader $(ARM_BOOT_ATTEST_ROOT) $(ARM_BOOT_EFI) \
		$(ARM_BOOT_ATTEST_TRAILER) >/dev/null 2>&1; then \
		echo "Kept the aarch64 loader's enrollment: its trailer proves these bytes"; \
	else \
		echo "Enrolling the aarch64 loader..."; \
		$(NONOS_STARK_ENROLL) bootloader $(ARM_BOOT_EFI) \
			$(ARM_BOOT_ATTEST_ROOT) $(ARM_BOOT_ATTEST_TRAILER) || exit 1; \
	fi; \
	$(NONOS_STARK_ENROLL) verify-bootloader $(ARM_BOOT_ATTEST_ROOT) $(ARM_BOOT_EFI) \
		$(ARM_BOOT_ATTEST_TRAILER) || exit 1; \
	if [ -f "$(ARM_BOOT_ROOT_APPROVAL)" ]; then \
		[ "$$(od -An -v -tx1 -N32 "$(ARM_BOOT_ROOT_APPROVAL)")" = \
		  "$$(od -An -v -tx1 -N32 $(ARM_BOOT_ATTEST_ROOT))" ] || { \
			echo "$(ARM_BOOT_ROOT_APPROVAL) names another aarch64 loader root; a maintainer signs one for this build"; \
			exit 1; }; \
		cp "$(ARM_BOOT_ROOT_APPROVAL)" $(ARM_BOOT_ROOT_RECORD); \
		echo "aarch64 boot-root record: the signed release record"; \
	else \
		$(NONOS_PYTHON) tools/nonos-policy-approve boot-root --root $(ARM_BOOT_ATTEST_ROOT) \
			--epoch $(NONOS_ROLLBACK_INDEX) --key "$(DEVICE_POLICY_KEY)" \
			--out $(ARM_BOOT_ROOT_RECORD) >/dev/null || exit 1; \
		echo "aarch64 boot-root record: SCRATCH, signed by $(DEVICE_POLICY_KEY), epoch $(NONOS_ROLLBACK_INDEX)"; \
	fi

# Boot that ESP under QEMU virt with the aarch64 firmware of edk2 (AAVMF, from the
# flake shell). acpi=off makes the firmware publish the device tree the
# loader refuses to boot without; the rest are ARM_QEMU_FLAGS' reasons. The
# variable store is a copy, so a run never writes the file of the firmware.
ARM_AAVMF_VARS_RW := $(TARGET_DIR)/qemu-AAVMF_VARS.fd
nonos-mk-arm-esp-run:
	@test -n "$(AAVMF)" -a -n "$(AAVMF_VARS)" || { \
		echo "AAVMF and AAVMF_VARS name edk2's aarch64 firmware; the flake's shell sets both"; exit 1; }
	@$(MAKE) --no-print-directory nonos-mk-arm-esp
	@cp $(AAVMF_VARS) $(ARM_AAVMF_VARS_RW) && chmod u+w $(ARM_AAVMF_VARS_RW)
	@echo "Booting the aarch64 ESP under QEMU and AAVMF (ctrl-a x to quit)..."
	@qemu-system-aarch64 -M virt,gic-version=3,acpi=off -cpu max -smp 4 -m 1024 -nographic \
		-serial mon:stdio -device virtio-rng-pci \
		-drive if=pflash,format=raw,readonly=on,file=$(AAVMF) \
		-drive if=pflash,format=raw,file=$(ARM_AAVMF_VARS_RW) \
		-drive format=raw,file=fat:rw:$(ARM_ESP_DIR)

# Builds the bootloader twice from identical inputs and proves the two outputs
# are byte-identical. Reproducibility is what lets anyone rebuild the loader
# from public source and confirm a published hash, so a single signing key
# cannot ship a hidden change. SOURCE_DATE_EPOCH is pinned by this Makefile.
nonos-mk-verify-reproducible-boot:
	@echo "Reproducible bootloader build check (policy: $(BOOTLOADER_POLICY))..."
	@touch $(BOOTLOADER_DIR)/build.rs
	@$(MAKE) --no-print-directory nonos-mk-bootloader
	@cp $(NONOS_BOOT_EFI) $(TARGET_DIR)/nonos_boot.repro-a.efi
	@touch $(BOOTLOADER_DIR)/build.rs
	@$(MAKE) --no-print-directory nonos-mk-bootloader
	@if cmp -s $(TARGET_DIR)/nonos_boot.repro-a.efi $(NONOS_BOOT_EFI); then \
		echo "  REPRODUCIBLE: byte-identical  sha256=$$($(SHA256) $(NONOS_BOOT_EFI) | cut -c1-32)"; \
	else \
		echo "  gap: bootloader build is NOT reproducible"; exit 1; \
	fi

# Userland capsules

USERLAND_DIR  := userland
# Which user target the capsules and their libc are built for, so the whole
# userland pipeline follows one setting and an artifact path cannot disagree
# with what was compiled. Deliberately not named CAPSULE_TARGET: capsule.mk
# clears that one after every capsule so a per-capsule override cannot leak
# into the next, which would wipe a global set here.
NONOS_USER_TARGET ?= x86_64-nonos-user
export NONOS_USER_TARGET
USERLAND_LIBC := $(USERLAND_DIR)/libc/target/$(NONOS_USER_TARGET)/release/libnonos_libc.a
# The std startup object lives in the build tree, not /tmp. It must be an
# absolute path because capsules build from their own subdirectories and pass
# it to the linker as -Clink-arg. cargo clean removes it; the rule below
# rebuilds it. Override NONOS_RT_OBJ only if you have a reason to.
# One per user target: an x86_64 object linked into an aarch64 capsule would
# fail at link at best. x86_64 keeps the path it always had.
NONOS_RT_OBJ  ?= $(abspath $(TARGET_DIR))/$(if $(filter x86_64-nonos-user,$(NONOS_USER_TARGET)),,$(NONOS_USER_TARGET)/)nonos_rt.o
USERLAND_LIBC_SRCS := $(shell find $(USERLAND_DIR)/libc/src -name '*.rs') \
                      $(USERLAND_DIR)/libc/Cargo.toml \
                      $(USERLAND_DIR)/$(NONOS_USER_TARGET).json
NONOS_RT_SRCS := $(shell find toolchain/nonos-rt/src -name '*.rs' 2>/dev/null) \
                 toolchain/nonos-rt/Cargo.toml \
                 toolchain/nonos-rt/Cargo.lock \
                 $(USERLAND_DIR)/$(NONOS_USER_TARGET).json

# Trust-anchor inputs, global to all signed capsules. The two
# pubkeys (Ed25519 + ML-DSA-65) are sealed into a policy blob and
# baked into the kernel via `BAKED_TRUST_ANCHOR_POLICY`. Capsule
# certs and manifests are signed under this policy.
#
# Layout split:
#   .keys/                   gitignored; holds *.seed only
#   nonos-data/trust/keys/   committed; holds *.pub
#   nonos-data/trust/policy/ committed; holds the sealed policy
NONOS_TA_ED25519_SEED   := $(NONOS_KEYS_DIR)/nonos_trust_anchor_ed25519.seed
NONOS_TA_ED25519_PUB    := $(NONOS_TRUST_DIR)/keys/nonos_trust_anchor_ed25519.pub
NONOS_TA_MLDSA65_SEED   := $(NONOS_KEYS_DIR)/nonos_trust_anchor_mldsa65.seed
NONOS_TA_MLDSA65_PUB    := $(NONOS_TRUST_DIR)/keys/nonos_trust_anchor_mldsa65.pub
NONOS_TRUST_ANCHOR_POLICY_BIN := $(NONOS_TRUST_DIR)/policy/nonos_trust_anchor.policy.bin

# Trust-anchor epoch and the validity window every capsule cert
# inherits. Capsule.mk may override the cert serial / validity per
# capsule, but the policy window is one shared source of truth.
NONOS_TRUST_ANCHOR_EPOCH  := 1
NONOS_CERT_VALID_FROM_MS  := 1767225600000
NONOS_CERT_VALID_UNTIL_MS := 1893456000000

# Order-only dependency on the toolchain stamp: -Zbuild-std needs the
# rust-src component, and a make-level RUSTUP_TOOLCHAIN override skips the
# component list in rust-toolchain.toml, so the stamp must install it
# before the first userland build a fresh checkout ever runs.
$(USERLAND_LIBC): $(USERLAND_LIBC_SRCS) | $(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building userland libc..."
	@cd $(USERLAND_DIR)/libc && \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) rustc --release --target ../$(NONOS_USER_TARGET).json \
		-Zbuild-std=core --crate-type staticlib
	@touch $@

nonos-mk-libc: $(USERLAND_LIBC)

$(NONOS_RT_OBJ): $(NONOS_RT_SRCS) | $(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building NONOS std startup object..."
	@mkdir -p $(dir $(NONOS_RT_OBJ))
	@cd toolchain/nonos-rt && \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) rustc --release --target ../../userland/$(NONOS_USER_TARGET).json \
		-Zbuild-std=core -- --emit obj=$(NONOS_RT_OBJ)
	@# `--emit obj=` only writes when cargo actually runs rustc. This crate keeps
	@# its own target directory, which `distclean` does not remove, so cargo can
	@# call it fresh, skip rustc and leave nothing behind while still exiting 0.
	@# Every std capsule then fails to link against an object that is not there.
	@test -f $(NONOS_RT_OBJ) || { \
		cd toolchain/nonos-rt && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) $(CARGO) clean && cd ../.. && \
		cd toolchain/nonos-rt && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) $(CARGO) rustc --release \
			--target ../../userland/$(NONOS_USER_TARGET).json \
			-Zbuild-std=core -- --emit obj=$(NONOS_RT_OBJ); }
	@test -f $(NONOS_RT_OBJ) || { echo "nonos_rt.o was not produced"; exit 1; }

# std platform layer: the shell of the flake carries a copy of the pinned rust-src
# with toolchain/nonos-std applied (tools/nix/capsules.nix, rustStd), so
# -Zbuild-std=std turns unmodified `use std::...` crates into NONOS binaries.
# This stamp only checks that the sysroot on PATH carries the current layer;
# after an edit to toolchain/nonos-std, re-enter the shell to rebuild it.
NONOS_STD_PAL_SRCS  := $(shell find toolchain/nonos-std -type f 2>/dev/null)
NONOS_STD_PAL_STAMP := $(TARGET_DIR)/.nonos-std-pal.stamp
$(NONOS_STD_PAL_STAMP): $(NONOS_STD_PAL_SRCS) | $(TARGET_DIR)/.nonos-toolchain.stamp
	@cmp -s toolchain/nonos-std/sys/pal/nonos/mod.rs \
		"$$(rustc --print sysroot)/lib/rustlib/src/rust/library/std/src/sys/pal/nonos/mod.rs" || { \
		echo "the sysroot on PATH lacks the current std platform layer: re-enter nix develop"; exit 1; }
	@# -Zbuild-std fingerprints the sysroot crates by version, not by their
	@# sources, so a target dir that built std before the layer changed keeps
	@# linking the old std. The layer just changed, so drop every such cache.
	@rm -rf userland/upstream-src/*/target userland/capsule_std_proof/target
	@mkdir -p $(TARGET_DIR)
	@touch $@

.PHONY: nonos-mk-apply-std
nonos-mk-apply-std: $(NONOS_STD_PAL_STAMP)

# Every upstream tool links with one codegen unit, whatever its own profile
# asks. sd and huniq set fat LTO and leave the default sixteen units, and fat
# LTO merges those modules in the order the codegen threads finish, so two
# builds on one busy host came out different. The workspace pins one unit for
# the same reason (Cargo.toml [profile.release]); tools/nix/capsules.nix sets
# the same for its build.
UPSTREAM_CARGO_ENV := CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1

# Unmodified crates.io binaries, built for the NONOS target through the std
# PAL + nonos-rt start object. This is the reproducible source of the
# ripgrep ELF the kernel mirror and the VFS bootstrap store embed; it
# replaces a hand-built prebuilt that had no rule (so `cargo clean` bricked
# the tree). The pinned crate is fetched from crates.io and checked against
# the sha256 tools/nix/capsules.nix pins, and its lock is replaced by
# tools/nix/locks/ripgrep-$(UPSTREAM_RIPGREP_VERSION).Cargo.lock (the
# published lock with advisory fixes), as the flake builds it; the program
# runs its own upstream main and no source is patched.
UPSTREAM_RIPGREP_VERSION := 14.1.1
UPSTREAM_RIPGREP_SHA256  := f77b8032dc584527975f34aa5a897d0ef5a785573fda778771a614ff9da501d9
UPSTREAM_RIPGREP_LOCK    := tools/nix/locks/ripgrep-$(UPSTREAM_RIPGREP_VERSION).Cargo.lock
UPSTREAM_RIPGREP_SRC     := $(TARGET_DIR)/upstream-ripgrep/src
UPSTREAM_RIPGREP_BIN     := $(TARGET_DIR)/upstream-ripgrep/rg
$(UPSTREAM_RIPGREP_BIN): $(NONOS_RT_OBJ) $(NONOS_STD_PAL_STAMP) $(UPSTREAM_RIPGREP_LOCK) \
		userland/$(NONOS_USER_TARGET).json | $(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building upstream ripgrep $(UPSTREAM_RIPGREP_VERSION) for NONOS (unmodified crates.io source)..."
	@rm -rf $(UPSTREAM_RIPGREP_SRC) && mkdir -p $(UPSTREAM_RIPGREP_SRC)
	@curl -fsSL --retry 3 --connect-timeout 30 --max-time 600 \
		-o $(UPSTREAM_RIPGREP_SRC).crate \
		https://static.crates.io/crates/ripgrep/ripgrep-$(UPSTREAM_RIPGREP_VERSION).crate
	@echo "$(UPSTREAM_RIPGREP_SHA256)  $(UPSTREAM_RIPGREP_SRC).crate" | $(SHA256) -c --quiet
	@tar -xzf $(UPSTREAM_RIPGREP_SRC).crate -C $(UPSTREAM_RIPGREP_SRC) --strip-components=1
	@cp $(UPSTREAM_RIPGREP_LOCK) $(UPSTREAM_RIPGREP_SRC)/Cargo.lock
	@cd $(UPSTREAM_RIPGREP_SRC) && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) $(UPSTREAM_CARGO_ENV) \
		RUSTFLAGS="-Zlocation-detail=none -Clink-arg=$(abspath $(NONOS_RT_OBJ))" \
		$(CARGO) install --path . \
		--target $(abspath userland/$(NONOS_USER_TARGET).json) \
		-Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem \
		--root $(abspath $(TARGET_DIR)/upstream-ripgrep) --locked --no-track --force --bin rg
	@cp $(TARGET_DIR)/upstream-ripgrep/bin/rg $@

.PHONY: nonos-mk-upstream-ripgrep
nonos-mk-upstream-ripgrep: $(UPSTREAM_RIPGREP_BIN)

# sd needs the is-terminal cfg-gap override in .cargo/config.toml, and cargo
# only honors [patch] for path builds (published manifests strip it), so the
# pinned crates.io source is vendored byte-identical under upstream-src and
# built with --path. The program source itself is unmodified.
UPSTREAM_SD_VERSION := 1.0.0
UPSTREAM_SD_SRC     := userland/upstream-src/sd-$(UPSTREAM_SD_VERSION)
UPSTREAM_SD_BIN     := $(TARGET_DIR)/upstream-sd/sd
$(UPSTREAM_SD_BIN): $(NONOS_RT_OBJ) $(NONOS_STD_PAL_STAMP) \
		userland/$(NONOS_USER_TARGET).json | $(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building upstream sd $(UPSTREAM_SD_VERSION) for NONOS (unmodified crates.io source)..."
	@cd $(UPSTREAM_SD_SRC) && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) $(UPSTREAM_CARGO_ENV) \
		RUSTFLAGS="-Zlocation-detail=none -Clink-arg=$(abspath $(NONOS_RT_OBJ))" \
		$(CARGO) install --path . \
		--target $(abspath userland/$(NONOS_USER_TARGET).json) \
		-Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem \
		--root $(abspath $(TARGET_DIR)/upstream-sd) --locked --no-track --force --bin sd
	@cp $(TARGET_DIR)/upstream-sd/bin/sd $@

.PHONY: nonos-mk-upstream-sd
nonos-mk-upstream-sd: $(UPSTREAM_SD_BIN)

# tokio-smoke: the mio-backend + socket2-shim runtime gate. Built like sd from
# vendored source with the per-program mio/socket2/tokio patches; runs an async
# runtime that opens a real TCP connection, proving the reactor and Waker.
UPSTREAM_TOKIO_SMOKE_SRC := userland/upstream-src/tokio-smoke
UPSTREAM_TOKIO_SMOKE_BIN := $(TARGET_DIR)/upstream-tokio-smoke/tokio-smoke
$(UPSTREAM_TOKIO_SMOKE_BIN): $(NONOS_RT_OBJ) $(NONOS_STD_PAL_STAMP) \
		userland/$(NONOS_USER_TARGET).json | $(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building tokio-smoke runtime gate for NONOS (tokio via mio backend + socket2 shim)..."
	@cd $(UPSTREAM_TOKIO_SMOKE_SRC) && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) $(UPSTREAM_CARGO_ENV) \
		RUSTFLAGS="-Zlocation-detail=none -Clink-arg=$(abspath $(NONOS_RT_OBJ))" \
		$(CARGO) install --path . \
		--target $(abspath userland/$(NONOS_USER_TARGET).json) \
		-Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem \
		--root $(abspath $(TARGET_DIR)/upstream-tokio-smoke) --locked --no-track --force --bin tokio-smoke
	@cp $(TARGET_DIR)/upstream-tokio-smoke/bin/tokio-smoke $@

.PHONY: nonos-mk-upstream-tokio-smoke
nonos-mk-upstream-tokio-smoke: $(UPSTREAM_TOKIO_SMOKE_BIN)

# The Go toolchain with the NONOS port (GOOS=nonos, GOARCH=amd64 and arm64): the
# go1.27.4 release source with userland/nonos_go/patches applied, built by
# the Go on PATH or GOROOT_BOOTSTRAP. Programs for NONOS build with
# GOOS=nonos GOARCH=amd64 (or arm64) $(GO_NONOS) build.
GO_NONOS_DIR := $(TARGET_DIR)/nonos_go
GO_NONOS     := $(GO_NONOS_DIR)/go/bin/go
$(GO_NONOS): userland/nonos_go/build.sh $(wildcard userland/nonos_go/patches/*.patch)
	@echo "Building Go 1.27.4 with the NONOS port..."
	@bash userland/nonos_go/build.sh $(abspath $(GO_NONOS_DIR))

.PHONY: nonos-mk-go
nonos-mk-go: $(GO_NONOS)

# The test runner of the Go standard library (userland/capsule_go_tests), built
# by the toolchain of the port from its source in the tree.
#
# Both Go capsules build for the machine the user target names, each into
# a directory of its own past amd64. A machine the port has no GOARCH for
# stops the go command (no nonos/<arch> pair), so neither is ever built for
# one target as another.
GO_NONOS_ARCH   := $(patsubst x86_64,amd64,$(patsubst aarch64,arm64,$(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))))
GO_NONOS_SUFFIX := $(if $(filter amd64,$(GO_NONOS_ARCH)),,-$(GO_NONOS_ARCH))
GO_TESTS_BIN := $(TARGET_DIR)/upstream-go-tests$(GO_NONOS_SUFFIX)/bin/go_tests
$(GO_TESTS_BIN): $(GO_NONOS) $(wildcard userland/capsule_go_tests/src/*.go) userland/capsule_go_tests/src/go.mod
	@echo "Building the Go test runner capsule for NONOS..."
	@mkdir -p $(dir $@)
	@cd userland/capsule_go_tests/src && GOOS=nonos GOARCH=$(GO_NONOS_ARCH) CGO_ENABLED=0 GOTOOLCHAIN=local GOFLAGS= \
		GOCACHE=$(abspath $(GO_NONOS_DIR))/cache $(abspath $(GO_NONOS)) build -trimpath -buildvcs=false -o $(abspath $@) .

# The Go port bring-up proof (userland/capsule_go_proof), built by that
# toolchain from its source in the tree.
GO_PROOF_BIN := $(TARGET_DIR)/upstream-go-proof$(GO_NONOS_SUFFIX)/bin/go_proof
$(GO_PROOF_BIN): $(GO_NONOS) $(wildcard userland/capsule_go_proof/src/*.go) userland/capsule_go_proof/src/go.mod userland/capsule_go_proof/build.sh
	@echo "Building the Go proof capsule for NONOS..."
	@GOCACHE=$(abspath $(GO_NONOS_DIR))/cache bash userland/capsule_go_proof/build.sh $(GO_NONOS) $@ \
		$(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))

# Installed crates.io command-line tools, cross-compiled unmodified for
# x86_64-nonos from the byte-identical source vendored under upstream-src (cargo
# only honors [patch] for path builds, so shimmed crates must build with --path).
# Each tool Capsule.mk consumes target/upstream-<bin>/bin/<bin>; this template
# is the one rule that builds it, so adding a tool is a name in NONOS_TOOL_BINS
# plus its `nonos-app add`, not a new recipe. On x86_64, getrandom-backed tools
# take the RDRAND backend, which nonos x86_64 always has; elsewhere getrandom
# takes its NONOS backend over the random call of the kernel (upstream-src
# getrandom-0.2.17 and getrandom-0.3.1, src/nonos.rs and backends/nonos.rs).
NONOS_TOOL_BINS := grex dotenv-linter pastel jsonxf tokei huniq csview

# Default is to strip default features (they pull unix-only or update-check
# extras nonos does not want). grex and tokei gate their binary behind a `cli`
# feature, so those two re-enable it. Per-tool overrides live in <bin>_CARGO_FEATURES.
NONOS_TOOL_FEATURES_DEFAULT := --no-default-features
grex_CARGO_FEATURES  := --no-default-features --features cli
tokei_CARGO_FEATURES := --no-default-features --features cli

define nonos_upstream_tool_rule
$(TARGET_DIR)/upstream-$(1)/bin/$(1): $(NONOS_RT_OBJ) $(NONOS_STD_PAL_STAMP) \
		userland/$(NONOS_USER_TARGET).json | $(TARGET_DIR)/.nonos-toolchain.stamp
	@echo "Building upstream $(1) for NONOS (unmodified crates.io source)..."
	@cd userland/upstream-src/$(1) && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) $(UPSTREAM_CARGO_ENV) \
		RUSTFLAGS="-Zlocation-detail=none -Clink-arg=$(abspath $(NONOS_RT_OBJ))$(if $(filter x86_64-nonos-user,$(NONOS_USER_TARGET)), --cfg getrandom_backend=\"rdrand\",)" \
		$(CARGO) install --path . $(or $($(1)_CARGO_FEATURES),$(NONOS_TOOL_FEATURES_DEFAULT)) \
		--target $(abspath userland/$(NONOS_USER_TARGET).json) \
		-Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem \
		--root $(abspath $(TARGET_DIR)/upstream-$(1)) --locked --no-track --force --bin $(1)
endef
$(foreach t,$(NONOS_TOOL_BINS),$(eval $(call nonos_upstream_tool_rule,$(t))))

.PHONY: nonos-mk-upstream-tools
nonos-mk-upstream-tools: $(foreach t,$(NONOS_TOOL_BINS),$(TARGET_DIR)/upstream-$(t)/bin/$(t))

# Real source prerequisites, same shape as BOOTLOADER_SRCS: a restored
# cache can hand back a stale binary, and a bare file target would then
# never consult cargo again, so a submodule bump never reached the tool.
CAPSULE_SIGN_SRCS := $(shell find nonos-sign/src -type f -name '*.rs' 2>/dev/null) \
                     nonos-sign/Cargo.toml nonos-sign/Cargo.lock
$(CAPSULE_SIGN_BIN): $(CAPSULE_SIGN_SRCS)
	@echo "Building capsule-sign host tool..."
	@cd nonos-sign && cargo build --release --bin capsule-sign

NONOS_PACK_BIN := tools/nonos-pack/target/release/nonos-pack
$(NONOS_PACK_BIN):
	@echo "Building nonos-pack host tool..."
	@cd tools/nonos-pack && cargo build --release --bin nonos-pack

.PHONY: nonos-mk-host-trust-elfs
nonos-mk-host-trust-elfs: $(USERLAND_LIBC) $(MARKETPLACE_ABI_LIB) \
		$(proof-io_BIN) $(ramfs_BIN) $(keyring_BIN) $(entropy_BIN) \
		$(crypto_BIN) $(vfs_BIN) $(market_BIN) $(driver-virtio-rng_BIN) \
		$(driver-virtio-gpu_BIN) $(driver-ps2-input_BIN) $(driver-virtio-blk_BIN) \
		$(driver-virtio-net_BIN) $(driver-xhci_BIN) $(driver-usb-hid_BIN) \
		$(driver-e1000_BIN) \
		$(net-l2_BIN) $(net-ip_BIN) $(net-udp_BIN) $(net-dhcp_BIN) \
		$(input-router_BIN) $(compositor_BIN) $(wm_BIN) $(desktop-shell_BIN) \
		$(image-codec_BIN) $(clipboard_BIN) $(user-files_BIN) $(login_BIN) $(wallpaper_BIN) \
		$(toolkit_BIN) $(about_BIN) $(install_BIN) $(calculator_BIN) $(clock_BIN) $(simplex-ui_BIN) $(terminal_BIN) \
		$(file-manager_BIN) $(text-editor_BIN) $(settings_BIN) $(process-manager_BIN)
	@echo "Capsule ELFs built for the host-trust artifact proof."

nonos-mk-host-trust-verify: nonos-mk-host-trust-elfs nonos-mk-check-trust-manifest
	@echo "Capsule trust artifacts are present and match the baked SHA-256 ledger."

nonos-mk-check-trust-manifest:
	@echo "Verifying baked trust artifact SHA-256 ledger..."
	@cd $(NONOS_TRUST_DIR) && $(SHA256) -c MANIFEST.sha256

# Re-stamp the ledger over the current trust tree. A local rebuild legitimately
# regenerates trailers and signatures (STARK grinding is randomized), so the
# build refreshes the ledger it will then verify against; publishing commits
# the refreshed ledger, and from that point the check pins the shipped set.
# Deterministic order, so two stamps of one tree are byte-identical.
.PHONY: nonos-mk-trust-ledger
nonos-mk-trust-ledger:
	@cd $(NONOS_TRUST_DIR) && \
		find capsules keys policy -type f ! -name MANIFEST.sha256 2>/dev/null \
		| LC_ALL=C sort | xargs $(SHA256) > MANIFEST.sha256
	@echo "Trust ledger re-stamped over $$(wc -l < $(NONOS_TRUST_DIR)/MANIFEST.sha256 | tr -d ' ') artifacts."

nonos-mk-verify-trust: nonos-mk-desktop-gui-prod
	@$(MAKE) nonos-mk-host-trust-verify
	@$(MAKE) nonos-mk-check-trust-manifest

# Nothing signs in a reuse build, so no seed is required to exist.
ifeq ($(NONOS_TRUST_REUSE),1)
# The about and settings capsules bake a commit id at compile time. The
# enrolled binaries carry the commit the enrollment builder ran on, so a
# verifying rebuild at any later commit must pin the same value or drift
# by exactly that embedded string. The keystore records it at enrollment.
NONOS_ENROLLED_COMMIT := $(strip $(shell cat nonos-data/trust/COMMIT 2>/dev/null))
ifneq ($(NONOS_ENROLLED_COMMIT),)
export NONOS_BUILD_SHA := $(NONOS_ENROLLED_COMMIT)
endif

nonos-mk-check-trust-keys:
	@true

$(NONOS_TRUST_ANCHOR_POLICY_BIN):
	@test -f $@ || { echo "::error::$@ is not committed; a reuse build cannot seal it"; exit 1; }
else
nonos-mk-check-trust-keys:
	@for f in $(NONOS_TA_ED25519_SEED) $(NONOS_TA_ED25519_PUB) \
	          $(NONOS_TA_MLDSA65_SEED) $(NONOS_TA_MLDSA65_PUB); do \
	    [ -f "$$f" ] || { \
	        echo "::error::missing $$f; generate via: $(CAPSULE_SIGN_BIN) keygen --alg <ed25519|mldsa65> --out <prefix>"; \
	        exit 1; \
	    }; \
	done

$(NONOS_TRUST_ANCHOR_POLICY_BIN): $(NONOS_TA_ED25519_PUB) $(NONOS_TA_MLDSA65_PUB) $(CAPSULE_SIGN_BIN) | nonos-mk-check-trust-keys
	@echo "Sealing NØNOS trust-anchor policy (Ed25519 + ML-DSA-65)..."
	@$(CAPSULE_SIGN_BIN) mk-trust-policy \
		--epoch $(NONOS_TRUST_ANCHOR_EPOCH) \
		--ta-pub ed25519=$(NONOS_TA_ED25519_PUB) \
		--ta-pub mldsa65=$(NONOS_TA_MLDSA65_PUB) \
		--valid-from-ms  $(NONOS_CERT_VALID_FROM_MS) \
		--valid-until-ms $(NONOS_CERT_VALID_UNTIL_MS) \
		--out $@
endif

nonos-mk-trust-policy: $(NONOS_TRUST_ANCHOR_POLICY_BIN)

# Per-capsule build, cert, and manifest rules live in each `userland/<capsule>/Capsule.mk`.
# Including the file pulls the metadata of the capsule into scope and fires `nonos-mk/capsule.mk`
# which materialises the standard target set:
#   nonos-mk-<slug>           build the userland ELF
#   nonos-mk-<slug>-sign      sign cert + manifest
#   nonos-mk-check-<slug>-keys assert publisher seeds + pubs exist
include userland/capsule_proof_io/Capsule.mk
include userland/capsule_spawn_proof/Capsule.mk
include userland/capsule_std_proof/Capsule.mk
include userland/capsule_std_tests/Capsule.mk
include userland/capsule_go_proof/Capsule.mk
include userland/capsule_go_tests/Capsule.mk
include userland/capsule_wasm/Capsule.mk
include userland/capsule_test262/Capsule.mk
include userland/capsule_libcxx_test/Capsule.mk
include userland/capsule_zig_test/Capsule.mk
include userland/capsule_zig_std/Capsule.mk
include userland/capsule_lua_test/Capsule.mk
include userland/capsule_ruby_test/Capsule.mk
include userland/capsule_perl_test/Capsule.mk
include userland/capsule_php_test/Capsule.mk
include userland/capsule_ocaml_test/Capsule.mk
include userland/capsule_java_test/Capsule.mk
include userland/capsule_erlang_test/Capsule.mk
include userland/capsule_cc_test/Capsule.mk
include userland/capsule_rustc_test/Capsule.mk
include userland/capsule_go_std/Capsule.mk
include userland/capsule_go_test/Capsule.mk
include userland/capsule_haskell_test/Capsule.mk
include userland/capsule_r_test/Capsule.mk
include userland/capsule_swift_embedded_test/Capsule.mk
include userland/capsule_elixir_test/Capsule.mk
include userland/capsule_wasm_spec/Capsule.mk
include userland/capsule_echo/Capsule.mk
include userland/capsule_sh/Capsule.mk
include userland/capsule_ripgrep/Capsule.mk
include userland/capsule_recon_probe/Capsule.mk
include userland/capsule_sd/Capsule.mk
include userland/capsule_csview/Capsule.mk
include userland/capsule_huniq/Capsule.mk
include userland/capsule_tokei/Capsule.mk
include userland/capsule_jsonxf/Capsule.mk
include userland/capsule_pastel/Capsule.mk
include userland/capsule_dotenv-linter/Capsule.mk
include userland/capsule_grex/Capsule.mk
include userland/capsule_tokio_smoke/Capsule.mk
include userland/capsule_ramfs/Capsule.mk
include userland/capsule_keyring/Capsule.mk
include userland/capsule_entropy/Capsule.mk
include userland/capsule_crypto/Capsule.mk
include userland/compositor/Capsule.mk
include userland/capsule_input_router/Capsule.mk
include userland/capsule_input_proof/Capsule.mk
include userland/capsule_input_probe/Capsule.mk
include userland/capsule_setup_wizard/Capsule.mk
include userland/capsule_nonos_install/Capsule.mk
include userland/capsule_wm/Capsule.mk
include userland/capsule_desktop_shell/Capsule.mk
include userland/capsule_image_codec/Capsule.mk
include userland/capsule_image_viewer/Capsule.mk
include userland/capsule_video_player/Capsule.mk
include userland/capsule_clipboard/Capsule.mk
include userland/capsule_user_files/Capsule.mk
include userland/capsule_login/Capsule.mk
include userland/toolkit/Capsule.mk
include userland/capsule_about/Capsule.mk
include userland/capsule_install/Capsule.mk
include userland/capsule_prove/Capsule.mk
include userland/tool_install/Capsule.mk
include userland/capsule_model_fetch/Capsule.mk
include userland/capsule_tide/Capsule.mk
include userland/capsule_prove_fetch/Capsule.mk
include userland/capsule_app_store/Capsule.mk
include userland/capsule_linux/Capsule.mk
include userland/capsule_linux_box/Capsule.mk
include userland/capsule_hello/Capsule.mk
include userland/capsule_gui_demo/Capsule.mk
include userland/capsule_game_2048/Capsule.mk
include userland/capsule_egui_proof/Capsule.mk
include userland/capsule_mdview/Capsule.mk
include userland/capsule_qrgen/Capsule.mk
include userland/capsule_boot_splash/Capsule.mk
include userland/capsule_calculator/Capsule.mk
include userland/capsule_city/Capsule.mk
include userland/capsule_records/Capsule.mk
include userland/capsule_clock/Capsule.mk
include userland/capsule_browser/Capsule.mk
include userland/capsule_simplex_ui/Capsule.mk
include userland/capsule_wallet_nonos/Capsule.mk
include userland/capsule_shield/Capsule.mk
include userland/capsule_shield_vectors/Capsule.mk
include userland/capsule_attack/Capsule.mk
include userland/capsule_terminal/Capsule.mk
include userland/capsule_file_manager/Capsule.mk
include userland/capsule_text_editor/Capsule.mk
include userland/capsule_policy/Capsule.mk
include userland/capsule_wallpaper_catalog/Capsule.mk
include userland/capsule_settings/Capsule.mk
include userland/capsule_process_manager/Capsule.mk
include userland/capsule_vfs/Capsule.mk
include userland/capsule_market/Capsule.mk
include userland/capsule_payment/Capsule.mk
include userland/capsule_nox_settle/Capsule.mk
include userland/capsule_installer/Capsule.mk
include userland/capsule_driver_virtio_rng/Capsule.mk
include userland/capsule_driver_ps2_input/Capsule.mk
include userland/capsule_driver_virtio_blk/Capsule.mk
include userland/capsule_driver_virtio_gpu/Capsule.mk
include userland/capsule_driver_virtio_net/Capsule.mk
include userland/capsule_driver_iwlwifi/Capsule.mk
include userland/capsule_driver_rtl8821ce/Capsule.mk
include userland/capsule_driver_rtl8822ce/Capsule.mk
include userland/capsule_driver_mt7921/Capsule.mk
include userland/capsule_driver_rtl8852be/Capsule.mk
include userland/capsule_driver_i2c_pci/Capsule.mk
include userland/capsule_driver_i2c_hid/Capsule.mk
include userland/capsule_driver_xhci/Capsule.mk
include userland/capsule_driver_usb_hid/Capsule.mk
include userland/capsule_driver_usb_msc/Capsule.mk
include userland/capsule_driver_e1000/Capsule.mk
include userland/capsule_driver_e1000e/Capsule.mk
include userland/capsule_driver_igc/Capsule.mk
include userland/capsule_driver_igb/Capsule.mk
include userland/capsule_driver_ixgbe/Capsule.mk
include userland/capsule_driver_rtl8139/Capsule.mk
include userland/capsule_driver_rtl8169/Capsule.mk
include userland/capsule_driver_pcnet/Capsule.mk
include userland/capsule_driver_vmxnet3/Capsule.mk
include userland/capsule_driver_tulip/Capsule.mk
include userland/capsule_driver_virtio_input/Capsule.mk
include userland/capsule_driver_vmware_svga/Capsule.mk
include userland/capsule_driver_ahci/Capsule.mk
include userland/capsule_driver_hda/Capsule.mk
include userland/capsule_driver_ac97/Capsule.mk
include userland/capsule_driver_vmmdev/Capsule.mk
include userland/capsule_driver_vmmouse/Capsule.mk
include userland/capsule_driver_vmbus/Capsule.mk
include userland/capsule_driver_storvsc/Capsule.mk
include userland/capsule_driver_netvsc/Capsule.mk
include userland/capsule_driver_piix_ide/Capsule.mk
include userland/capsule_driver_virtio_scsi/Capsule.mk
include userland/capsule_driver_pvscsi/Capsule.mk
include userland/capsule_driver_buslogic/Capsule.mk
include userland/capsule_driver_mpt/Capsule.mk
include userland/capsule_audio/Capsule.mk
include userland/capsule_audio_player/Capsule.mk
include userland/capsule_driver_nvme/Capsule.mk
include userland/capsule_driver_sdhci/Capsule.mk
include userland/capsule_driver_ufs/Capsule.mk
include userland/capsule_driver_bga/Capsule.mk
include userland/capsule_driver_intel_display/Capsule.mk
include userland/capsule_driver_usb_audio/Capsule.mk
include userland/capsule_driver_usb_hub/Capsule.mk
include userland/capsule_driver_uvc/Capsule.mk
include userland/capsule_driver_cdc_acm/Capsule.mk
include userland/capsule_driver_ccid/Capsule.mk
include userland/capsule_driver_fido/Capsule.mk
include userland/capsule_driver_spi/Capsule.mk
include userland/capsule_driver_spi_hid/Capsule.mk
include userland/capsule_driver_usb_mic/Capsule.mk
include userland/capsule_driver_cdc_ecm/Capsule.mk
include userland/capsule_driver_cdc_ncm/Capsule.mk
include userland/capsule_driver_rndis/Capsule.mk
include userland/capsule_driver_ax88179/Capsule.mk
include userland/capsule_driver_rtl8153/Capsule.mk
include userland/capsule_driver_bt_usb/Capsule.mk
include userland/capsule_driver_smbus/Capsule.mk
include userland/capsule_driver_uhci/Capsule.mk
include userland/capsule_driver_ohci/Capsule.mk
include userland/capsule_driver_ehci/Capsule.mk
include userland/capsule_net_l2/Capsule.mk
include userland/capsule_net_core/Capsule.mk
include userland/capsule_net_ip/Capsule.mk
include userland/capsule_net_udp/Capsule.mk
include userland/capsule_net_dhcp/Capsule.mk
include userland/capsule_net_tcp/Capsule.mk
include userland/capsule_net_dns/Capsule.mk
include userland/capsule_lab_probe/Capsule.mk
include userland/capsule_nox_probe/Capsule.mk
include userland/capsule_net_raw/Capsule.mk
include userland/capsule_net_ntp/Capsule.mk
include userland/capsule_net_sockets/Capsule.mk
include userland/capsule_net_nym/Capsule.mk
include userland/capsule_net_anon/Capsule.mk
include userland/capsule_socks5/Capsule.mk
include userland/capsule_nsh_attest/Capsule.mk
include userland/capsule_nsh_front/Capsule.mk
include userland/capsule_wallpaper/Capsule.mk
include userland/capsule_attest/Capsule.mk
include userland/capsule_power/Capsule.mk
include userland/capsule_acpi/Capsule.mk
include userland/capsule_libc_test/Capsule.mk
include userland/capsule_cpython/Capsule.mk

# The Linux userland every image carries in its store. Before the enrollment
# below, which takes the capsule set as it stands when it is read.
include userland/linux_userland/Userland.mk

# Hostile Linux guests, enrolled beside the capsules, for test images only.
ifeq ($(NONOS_LINUX_GUESTS),1)
include userland/linux_guests/Guests.mk
endif

# Orchestration helper: union of every verified capsule artifact
# triple. Smoke and test targets that need proof_io plus another
# capsule depend on `$(proof-io_ARTIFACTS)` directly.
NONOS_VERIFIED_ARTIFACTS = $(foreach slug,$(NONOS_VERIFIED_CAPSULES),$($(slug)_ARTIFACTS))
NONOS_VERIFIED_CAPSULE_MKS = $(foreach slug,$(NONOS_VERIFIED_CAPSULES),$($(slug)_CAPSULE_MK))

# Capsule attestation policy, transparent post-quantum STARK. The enrollment
# produces the policy root over the actual capsule measurements and every
# the NZKSTRK2 trailer of the capsule together, each re-checked against the exact
# spawn-gate parse before it is written. The nonos-mk/capsule.mk companion
# depends each trailer on this rule, so building any capsule artifacts
# triggers the single enrollment. This replaces the curve enrolled-secret
# pipeline, which was not post-quantum.
# Which capsules go under the root. Every verified capsule that builds for
# NONOS_USER_TARGET by default: enrolling a capsule means measuring a binary
# that has to exist for that architecture, and nonos-ci/arch-reach/capsules.txt
# names, with the reason, each capsule that does not (on x86_64, none; on
# aarch64, capsule_nonos_install, written in x86_64 assembly). A lane that
# ships less narrows this to what it does ship.
NONOS_ARCH_EXCUSED := $(shell awk -v t="$(NONOS_USER_TARGET)" \
	'/^[^\#[:space:]]/ && index("," $$2 ",", "," t ",") { print $$1 }' nonos-ci/arch-reach/capsules.txt)
#
# A capsule of development (NONOS_DEV_CAPSULES) is enrolled where the choice of
# make menu names it, so that make image can sign and attest it like the rest;
# never beside nonos-release, and in the lanes of an own image alone, so that a
# saved choice changes no set of the release.
_NONOS_NAMED_DEV := $(if $(filter nonos-release microkernel-release,$(subst $(_boot_comma), ,$(NONOS_CUSTOM_FEATURES)) $(NONOS_PROFILE)),,$(filter $(NONOS_DEV_CAPSULES),$(NONOS_CUSTOM_SLUGS)))
NONOS_CHOSEN_DEV := $(if $(filter 1,$(NONOS_OWN_KEYS)),$(_NONOS_NAMED_DEV))
NONOS_ENROLLED_CAPSULES ?= $(foreach s,$(NONOS_VERIFIED_CAPSULES) $(NONOS_CHOSEN_DEV),$(if $(filter $($(s)_DIR),$(NONOS_ARCH_EXCUSED)),,$(s)))

# A reuse build never re-enrolls: the committed root and trailers are
# the enrolled truth, and the per-capsule manifest checks already pin
# every fresh ELF to its enrolled measurement. Re-running the grinder
# here would replace owner-enrolled artifacts with pipeline ones.
ifeq ($(NONOS_TRUST_REUSE),1)
$(ZK_CAPSULE_ROOT):
	@test -f $@ || { echo "::error::$@ is not committed; a reuse build cannot enroll"; exit 1; }
else
# The root and trailers prove each capsule bytes and capabilities, not who
# signed it, so the same binaries and caps give a root that verifies whoever
# proves it. tools/zk_root_cache keeps an enrollment already in place that
# verifies, else takes one proved before for the same inputs from
# NONOS_ZK_CACHE (keyed by the enroll tool and the caps of each capsule and
# binary) and keeps it only if it verifies, else proves and stores it.
# Proving all 170 slots of the x86_64 set cold took 100 s with three
# proofs at a time and 31 MiB at most, on a 4-core x86_64 host at format 8;
# a selftest lane shares the cache of the checkout, so it proves once per
# input set and then only verifies.
NONOS_ZK_CACHE ?= $(CURDIR)/target/zk-cache
$(ZK_CAPSULE_ROOT): $(NONOS_STARK_ENROLL) \
		$(foreach s,$(NONOS_ENROLLED_CAPSULES),$($(s)_BIN) $($(s)_MANIFEST))
	@mkdir -p $(dir $(ZK_CAPSULE_ROOT)) $(NONOS_BAKED_TRUST_DIR)/capsules
	@$(NONOS_PYTHON) -m tools.zk_root_cache $(NONOS_STARK_ENROLL) $(ZK_CAPSULE_ROOT) $(NONOS_ZK_CACHE) \
		$(foreach s,$(NONOS_ENROLLED_CAPSULES),$($(s)_REQUIRED_CAPS):$($(s)_BIN):$($(s)_ATTESTATION))
	@touch $(ZK_CAPSULE_ROOT) $(foreach s,$(NONOS_ENROLLED_CAPSULES),$($(s)_ATTESTATION))
endif

.PHONY: nonos-mk-stark-enroll-capsules
nonos-mk-stark-enroll-capsules: $(ZK_CAPSULE_ROOT)
	@echo "Enrolled the capsule set under the STARK policy root $(ZK_CAPSULE_ROOT)"

# Every verified capsule binary, the exact set the trust chain covers.
# The enrollment builder uses this so no capsule can be silently absent
# from what gets enrolled; the hand-listed host-trust subset is not it.
.PHONY: nonos-mk-verified-elfs
nonos-mk-verified-elfs: $(foreach s,$(NONOS_VERIFIED_CAPSULES),$($(s)_BIN))
	@echo "Built $(words $(NONOS_VERIFIED_CAPSULES)) verified capsule binaries."

# One capsule binary path per line, for tooling that mirrors the set:
# the enrollment builder packages exactly this list, nothing inferred.
.PHONY: nonos-mk-print-verified-bins
nonos-mk-print-verified-bins:
	@$(foreach s,$(NONOS_VERIFIED_CAPSULES),echo $($(s)_BIN);)

nonos-mk-all-capsules-attested: $(NONOS_VERIFIED_ARTIFACTS)
	@echo "Signed and attested $(words $(NONOS_VERIFIED_CAPSULES)) included capsules."

# Enroll the measurement of the kernel and emit its self-attestation root and
# trailer. The bootloader embeds the root (NONOS_KERNEL_ATTEST_ROOT) and verifies
# the trailer, carried in the kernel image footer, before jumping. The tool
# re-checks the trailer against the same verifier the bootloader runs.
# One rule, one run. A multi-target rule executes its recipe once per demanded
# target, so under -j the root and the trailer were enrolled by two concurrent
# processes writing the same files, and the interleaved trailer verified
# against nothing. The stamp makes the enrollment a single step that other
# rules can depend on and the ensure target below can invalidate.
KERNEL_ATTEST_STAMP := $(TARGET_DIR)/kernel-attest/.enrolled
$(KERNEL_ATTEST_STAMP): $(KERNEL_ATTEST_ELF) $(NONOS_STARK_ENROLL)
	@echo "Enrolling the kernel self-attestation..."
	@mkdir -p $(dir $(KERNEL_ATTEST_ROOT_BIN)) $(dir $(KERNEL_ATTEST_TRAILER))
	@# Snapshot first, enroll the snapshot: the loose ELF path is shared by
	@# several kernel profiles and can be relinked mid-build, so the proof is
	@# issued over frozen bytes, verify-kernel runs against the same frozen
	@# bytes, and the receipt ties them to kernel_attested.bin by byte prefix.
	@cp $(KERNEL_ATTEST_ELF) $(dir $(KERNEL_ATTEST_TRAILER))kernel.enrolled.elf
	@$(NONOS_STARK_ENROLL) kernel $(dir $(KERNEL_ATTEST_TRAILER))kernel.enrolled.elf \
		$(KERNEL_ATTEST_ROOT_BIN) $(KERNEL_ATTEST_TRAILER)
	@touch $@

# With the attest gate on, the loader bakes the root that enrollment
# produces, so a fresh tree must enroll before the loader compiles;
# under -j the two otherwise race and the loader build script
# refuses, correctly. Gate off, a standalone loader build stays free
# of any enrollment. Declared here because the stamp path is assigned
# just above; earlier in the file it would expand empty and bind
# nothing.
$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi: $(KERNEL_ATTEST_STAMP)

# The stamp says enrollment ran; the byproducts live in two directories with
# more than one historical cleaner. If either file is gone the stamp is stale
# by definition, so invalidate it and re-drive rather than trust it.
.PHONY: nonos-mk-kernel-attest-ensure
nonos-mk-kernel-attest-ensure:
	@if [ ! -f "$(KERNEL_ATTEST_ROOT_BIN)" ] || [ ! -f "$(KERNEL_ATTEST_TRAILER)" ]; then \
		rm -f $(KERNEL_ATTEST_STAMP); \
	fi
	@$(MAKE) --no-print-directory $(KERNEL_ATTEST_STAMP)

nonos-mk-kernel-attest: $(KERNEL_ATTEST_STAMP)
	@echo "Kernel self-attestation enrolled: root $(KERNEL_ATTEST_ROOT_BIN)"

# Enroll the bootloader as built, then check it with the bootloader leaf kind.
# Run after the last rebuild of the loader, since the root is over its exact bytes.
# Kept when the root and trailer on disk already prove these exact bytes: a
# proof is not deterministic, so re-proving an unchanged loader gave a new
# root on every nonos-mk-esp and the trust tree never settled.
.PHONY: nonos-mk-bootloader-attest
nonos-mk-bootloader-attest: $(NONOS_STARK_ENROLL)
	@mkdir -p $(dir $(BOOTLOADER_ATTEST_ROOT_BIN)) $(dir $(BOOTLOADER_ATTEST_TRAILER))
	@if [ -f $(BOOTLOADER_ATTEST_ROOT_BIN) ] && [ -f $(BOOTLOADER_ATTEST_TRAILER) ] && \
		$(NONOS_STARK_ENROLL) verify-bootloader $(BOOTLOADER_ATTEST_ROOT_BIN) \
		$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi $(BOOTLOADER_ATTEST_TRAILER) \
		>/dev/null 2>&1; then \
		echo "Kept the bootloader's enrollment: its trailer proves these bytes"; \
	else \
		echo "Enrolling the bootloader..."; \
		$(NONOS_STARK_ENROLL) bootloader $(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi \
			$(BOOTLOADER_ATTEST_ROOT_BIN) $(BOOTLOADER_ATTEST_TRAILER); \
	fi
	@$(NONOS_STARK_ENROLL) verify-bootloader $(BOOTLOADER_ATTEST_ROOT_BIN) \
		$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi $(BOOTLOADER_ATTEST_TRAILER)

NONOS_DESKTOP_GUI_CAPSULE_CHECKS = \
	$(proof-io_VERIFY) $(std-proof_VERIFY) $(ripgrep_VERIFY) $(sd_VERIFY) $(tokio-smoke_VERIFY) \
	$(ramfs_VERIFY) $(keyring_VERIFY) \
	$(entropy_VERIFY) $(crypto_VERIFY) $(vfs_VERIFY) \
	$(driver-virtio-rng_VERIFY) $(driver-virtio-blk_VERIFY) \
	$(driver-nvme_VERIFY) $(driver-ahci_VERIFY) \
	$(driver-virtio-gpu_VERIFY) $(driver-virtio-net_VERIFY) \
	$(driver-ps2-input_VERIFY) $(driver-xhci_VERIFY) \
	$(driver-usb-hid_VERIFY) $(driver-usb-msc_VERIFY) \
	$(net-core_VERIFY) $(net-sockets_VERIFY) $(net-nym_VERIFY) \
	$(policy_VERIFY) $(wallpaper_catalog_VERIFY) \
	$(installer_VERIFY) $(linux_VERIFY) \
	$(input-router_VERIFY) $(compositor_VERIFY) $(wm_VERIFY) \
	$(desktop-shell_VERIFY) $(image-codec_VERIFY) $(image-viewer_VERIFY) $(clipboard_VERIFY) \
	$(user-files_VERIFY) \
	$(login_VERIFY) $(wallpaper_VERIFY) $(toolkit_VERIFY) \
	$(boot-splash_VERIFY) $(about_VERIFY) $(install_VERIFY) $(calculator_VERIFY) $(clock_VERIFY) \
	$(browser_VERIFY) $(web_VERIFY) \
	$(simplex-ui_VERIFY) $(wallet-nonos_VERIFY) $(terminal_VERIFY) \
	$(file-manager_VERIFY) $(text-editor_VERIFY) $(settings_VERIFY) \
	$(process-manager_VERIFY) $(attest_VERIFY) $(power_VERIFY)

.PHONY: nonos-mk-verify-desktop-gui-capsules
nonos-mk-verify-desktop-gui-capsules: $(NONOS_DESKTOP_GUI_CAPSULE_CHECKS)

WALLPAPER_BIN := $(wallpaper_BIN)

MARKETPLACE_ABI_LIB := $(USERLAND_DIR)/marketplace_abi/target/$(NONOS_USER_TARGET)/release/libnonos_marketplace_abi.rlib

$(MARKETPLACE_ABI_LIB):
	@echo "Building marketplace ABI rlib..."
	@cd $(USERLAND_DIR)/marketplace_abi && \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --target ../$(NONOS_USER_TARGET).json \
		-Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem

nonos-mk-marketplace-abi: $(MARKETPLACE_ABI_LIB)

# capsule_market depends on marketplace_abi as a path crate; the
# macro-emitted build rule for $(market_BIN) covers the cargo
# build, this static prerequisite line keeps the lib honestly
# rebuilt before market when the ABI changes.
$(market_BIN): $(MARKETPLACE_ABI_LIB)

# Marketplace capsule built with the publicly-known smoketest
# trust pubkey baked in. The kernel-side market smoke loads
# fixtures signed by the matching seed; without this feature
# bootstrap-trust would refuse every fixture. Production builds
# must NOT enable this feature.
nonos-mk-market-smoke: $(USERLAND_LIBC) $(MARKETPLACE_ABI_LIB)
	@echo "Building marketplace capsule (smoketest-trust)..."
	@cd $(USERLAND_DIR)/capsule_market && \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --target ../$(NONOS_USER_TARGET).json \
		--features smoketest-trust \
		-Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem

# Host-side marketplace-index CLI. This is the bridge an operator
# runs offline: read JSON, encode canonical binary, sign with the
# Ed25519 operator key, verify. The tool is host-native (no kernel
# target), pinned to the same toolchain as the rest of the tree so
# CI gets a deterministic build.
MARKETPLACE_INDEX_TOOL := nonos-mk/target/$(HOST_TARGET)/release/marketplace-index

$(MARKETPLACE_INDEX_TOOL):
	@echo "Building host marketplace-index CLI..."
	@cd nonos-mk && RUSTFLAGS="" RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --bin marketplace-index --target $(HOST_TARGET)

nonos-mk-marketplace-index-tool: $(MARKETPLACE_INDEX_TOOL)

# Generate the four signed fixtures the kernel-side market smoke
# embeds. Depends on the host marketplace-index CLI. The trusted
# seed is `0x42`-repeated-32 (publicly known); the matching
# pubkey is gated into capsule_market via the `smoketest-trust`
# feature. The untrusted blob is signed by `0xAA`-repeated-32 so
# the runtime can prove the trust list refuses unknown operators.
TEST_MARKET_DIR := target/test-market
TEST_MARKET_FIXTURES := \
	$(TEST_MARKET_DIR)/empty.bin \
	$(TEST_MARKET_DIR)/preview.bin \
	$(TEST_MARKET_DIR)/mutated.bin \
	$(TEST_MARKET_DIR)/untrusted.bin

$(TEST_MARKET_FIXTURES): $(MARKETPLACE_INDEX_TOOL) nonos-ci/build-market-fixtures.sh
	@bash nonos-ci/build-market-fixtures.sh $(TEST_MARKET_DIR) $(MARKETPLACE_INDEX_TOOL)

nonos-mk-market-fixtures: $(TEST_MARKET_FIXTURES)

nonos-mk-userland-clean:
	@echo "Removing userland build state..."
	@rm -rf $(USERLAND_DIR)/libc/target \
		$(USERLAND_DIR)/capsule_proof_io/target \
		$(USERLAND_DIR)/capsule_ramfs/target \
		$(USERLAND_DIR)/capsule_keyring/target \
		$(USERLAND_DIR)/capsule_entropy/target \
		$(USERLAND_DIR)/capsule_crypto/target \
		$(USERLAND_DIR)/capsule_vfs/target \
		$(USERLAND_DIR)/capsule_driver_virtio_rng/target \
		$(USERLAND_DIR)/capsule_driver_virtio_blk/target \
		$(USERLAND_DIR)/capsule_driver_virtio_net/target \
		$(USERLAND_DIR)/capsule_driver_ahci/target \
		$(USERLAND_DIR)/capsule_driver_hda/target \
		$(USERLAND_DIR)/capsule_driver_nvme/target \
		$(USERLAND_DIR)/capsule_wallpaper/target \
		$(USERLAND_DIR)/marketplace_abi/target \
		$(USERLAND_DIR)/capsule_market/target

# Kernel. Every target spells the profile out explicitly.

KERNEL_BUILD_FLAGS := --release --target x86_64-nonos.json \
		-Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem

ARM_KERNEL_BUILD_FLAGS := --release --target aarch64-nonos.json \
		-Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem

KERNEL_SIGNING_KEY = $(if $(filter /%,$(SIGNING_KEY)),$(SIGNING_KEY),$(shell pwd)/$(SIGNING_KEY))

# nonos_kernel_build: compile the kernel with one cargo feature set. Every
# profile target is one call to this, so the build command lives in exactly one
# place; only the feature string differs. $(1) is the human label for the log,
# $(2) is the comma-separated feature list; nonos-smp is added (05-smp.mk).
# What the kernel ELF on disk was built as: its profile, then its features.
# nonos-mk-esp names it, and warns when it is the bare default (B-02).
KERNEL_PROFILE_RECORD := $(TARGET_DIR)/kernel.profile

# The boot aggregate a development twin checks before init: every capsule
# manifest of the trust set in one format 7 STARK (nonos-stark-enroll
# aggregate), made again only when a manifest or the prover changed. A kernel
# built with the feature does not build without a well-formed aggregate here.
BOOT_AGGREGATE_DIR := $(TARGET_DIR)/boot_aggregate
nonos_boot_aggregate = $(if $(filter nonos-dev-twin nonos-boot-aggregate,$(subst $(_boot_comma), ,$(1))),$(MAKE) --no-print-directory $(NONOS_STARK_ENROLL) && $(NONOS_STARK_ENROLL) aggregate $(or $(NONOS_BAKED_TRUST_DIR),nonos-data/trust) $(BOOT_AGGREGATE_DIR),true)

# Under NONOS_CAPSULE_BINS, the binary of each upstream tool copied from the
# flake set to the path the include_bytes of the kernel reads (capsule.mk). One
# the set does not carry is skipped: a tool the kernel embeds then fails its
# include_bytes by name, as before.
nonos_embed_copy = { [ ! -e $(lastword $(subst =, ,$(1))) ] || install -D -m 0644 $(lastword $(subst =, ,$(1))) $(firstword $(subst =, ,$(1))); } &&

# The capability ceiling of what is built: what its capsules declare, as nix
# writes one per profile. The sealed one belongs to the sealed set, and a kernel
# of other capsules under it refuses to start those it does not cover.
IMAGE_CEILING := $(TARGET_DIR)/image_capability_ceiling.bin

# Written for the features given by a recipe line of its own, then named to the
# cargo that follows; no file, no name, and the sealed one is read.
nonos_make_ceiling = $(NONOS_PYTHON) tools/nonos-own-image ceiling --features $(1) --out $(IMAGE_CEILING)
nonos_with_ceiling = env $$([ ! -f $(IMAGE_CEILING) ] || echo NONOS_IMAGE_CEILING=$(abspath $(IMAGE_CEILING)))
# An image of your own names it always: without the file the kernel does not build.
ifeq ($(NONOS_OWN_KEYS),1)
nonos_with_ceiling = env NONOS_IMAGE_CEILING=$(abspath $(IMAGE_CEILING))
endif

define nonos_kernel_build
	@echo "Building kernel ($(1))..."
	@$(foreach e,$(NONOS_PREBUILT_EMBEDS),$(call nonos_embed_copy,$(e))) true
	@$(call nonos_boot_aggregate,$(2))
	@$(call nonos_make_ceiling,$(2))
	@NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		NONOS_BOOT_AGGREGATE_DIR=$(abspath $(BOOT_AGGREGATE_DIR)) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(nonos_with_ceiling) $(CARGO) build $(KERNEL_BUILD_FLAGS) \
		--no-default-features --features $(2)$(NONOS_SMP_FEATURE)
	@printf '%s\n' '$(1)' '$(2)$(NONOS_SMP_FEATURE)' > $(KERNEL_PROFILE_RECORD)
	@$(NONOS_PYTHON) scripts/check_unenforced.py --list
endef

# Kernel ELF artefact rule, no-features default (resolves to
# microkernel-core via Cargo.toml). Phony deps stay off this rule so a
# chain walk does not invalidate kernels built with a feature variant.
#
# The signing key is an order-only prerequisite for the same reason. A rotated
# key is newer than the kernel ELF, and as a normal prerequisite that rebuilt
# this featureless kernel over the same output path a feature variant writes.
# The signer then dual-signed and attested a microkernel-core image while the
# log still said microkernel-full-gui. The key has to exist; its age says
# nothing about whether this ELF is current.
#
# make runs with -j (mk/00-config.mk), so a pack named beside a profile build
# (make nonos-mk-desktop-gui-prod nonos-mk-esp, the documented desktop path)
# reached this rule through kernel_signed.bin while the profile build wrote
# the same ELF: in a fresh tree both built at once and the bare core kernel
# could land last and be packed (B-02). A kernel-building goal on the command
# line now runs first, and this rule keeps the ELF it finds.
KERNEL_BUILD_GOALS := nonos-mk-attest-refusal-test nonos-mk-audio-player-smoketest-test \
	nonos-mk-bench-micro nonos-mk-capsules nonos-mk-core-attested nonos-mk-core \
	nonos-mk-desktop-gui-prod nonos-mk-driver-hda-smoketest-test nonos-mk-ethernet-prod \
	nonos-mk-from-config nonos-mk-image-viewer-test nonos-mk-input-probe-inject-prod \
	nonos-mk-install-prod nonos-mk-smp-prod nonos-mk-terminal-test \
	nonos-mk-video-player-test nonos-mk-zerostate
$(TARGET_DIR)/x86_64-nonos/release/nonos-kernel: | $(SIGNING_KEY) $(filter $(KERNEL_BUILD_GOALS),$(MAKECMDGOALS))
	@# One shell: an exit in a line of its own would end only that line.
	@if [ -e $@ ]; then \
		echo "Kernel already built as: $$(head -n1 $(KERNEL_PROFILE_RECORD) 2>/dev/null); kept"; \
	else $(MAKE) --no-print-directory nonos-mk-kernel-default; fi

# The default kernel itself, reached only through the rule above.
.PHONY: nonos-mk-kernel-default
nonos-mk-kernel-default: | $(SIGNING_KEY)
	@echo "Building kernel (default = microkernel-core)..."
	@NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build $(KERNEL_BUILD_FLAGS)
	@printf '%s\n' 'microkernel-core (default)' 'microkernel-core' > $(KERNEL_PROFILE_RECORD)

nonos-mk-check: nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "cargo check (microkernel-core)..."
	@NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) check $(KERNEL_BUILD_FLAGS) \
		--no-default-features --features microkernel-core

# A note on aarch64-nonos.json, which cannot carry comments of its own: the cpu
# stays "generic" so codegen targets ARMv8.0, and the feature bits only let the
# assembler accept the mnemonics the kernel writes by hand: the speculation
# barriers, memory tagging (gcr_el1) and the v8.5 RNG (rndr). Named one by one
# rather than as an architecture version, because +v8.5a would also let LLVM
# emit v8.5 instructions into ordinary code and those fault on a Cortex-A72.
# +pauth is left out for that reason: with it, pac-ret returns through RETAA,
# which a Cortex-A72 does not have, instead of AUTIASP and RET, which it runs
# as hints. The key registers are written by encoding, and the one function
# that signs by hand turns the extension on for its own block. Branch
# protection itself is a rustflag (.cargo/config.toml), and the ELF check
# fails an image without it or with a combined PAuth instruction. Every
# feature is reached through a runtime ID register check, so one binary runs
# on a Pi and still signs return addresses on an Apple M-series.
# The relocation model is "pie" and the link a static PIE: the image carries
# .rela.dyn and _start applies it (src/arch/aarch64/boot/relocate), so it runs
# at any 2 MiB aligned base a loader picks, not only at the 0x4008_0000 it is
# linked at. The ELF is therefore ET_DYN; the Image made from it is unchanged
# in form.
#
# Build the aarch64 kernel.
#
# The compile reads only the Ed25519 seed, which build.rs uses to sign the
# embedded manifest. Nothing here signs with ML-DSA, so the target asks for the
# seed alone rather than minting an ML-DSA keypair it never reads. CI
# build-aarch64 lane runs this target, so the lane builds what a developer does.
#
# Each aarch64 recipe names the aarch64 user target. This makefile exports
# x86_64-nonos-user for the whole userland pipeline, and build.rs refuses to
# embed capsules built for another architecture than those of the kernel.
.PHONY: nonos-mk-arm nonos-mk-arm-image nonos-mk-arm-run-image nonos-mk-arm-trap-sp0 nonos-mk-arm-trap-kernel-abort nonos-mk-arm-trap-stack-overflow nonos-mk-arm-trap-thread-stack nonos-mk-arm-proof-timer-fiq nonos-mk-arm-proof-sme nonos-mk-arm-bench nonos-mk-bench-micro nonos-mk-arm-run nonos-mk-arm-gui nonos-mk-arm-gui-capsules nonos-mk-arm-gui-run
#
# ARM_CAPSULES names capsules, by slug, for the kernel to carry. Each is built
# for aarch64-nonos-user, signed and enrolled under the capsule policy root
# first, and the kernel is built with its nonos-capsule-<slug> feature under
# the production posture, the verified spawn path. Empty, the default, builds
# the core kernel, which carries none and whose init reports each capsule it
# would start as not built in. ARM_KERNEL_EXTRA_FEATURES, comma-separated,
# is added to the list; ARM_KERNEL_FEATURES overrides the whole of it.
ARM_CAPSULES ?=
ARM_KERNEL_EXTRA_FEATURES ?=
_arm_space := $(subst ,, )
ARM_KERNEL_FEATURES ?= microkernel-core$(_boot_comma)nonos-arch-preview$(if $(strip $(ARM_CAPSULES)),$(_boot_comma)nonos-production$(subst $(_arm_space),,$(foreach s,$(ARM_CAPSULES),$(_boot_comma)nonos-capsule-$(subst _,-,$(s)))))$(if $(strip $(ARM_KERNEL_EXTRA_FEATURES)),$(_boot_comma)$(strip $(ARM_KERNEL_EXTRA_FEATURES)))
ARM_CAPSULE_ARTIFACTS = $(foreach s,$(ARM_CAPSULES),$($(s)_BIN) $($(s)_CERT) $($(s)_MANIFEST))

.PHONY: nonos-mk-arm-capsules
nonos-mk-arm-capsules: $(ARM_CAPSULE_ARTIFACTS) $(ZK_POLICY_ROOT)

nonos-mk-arm: | $(SIGNING_KEY)
	@$(if $(strip $(ARM_CAPSULES)),$(MAKE) --no-print-directory NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_ENROLLED_CAPSULES="$(ARM_CAPSULES)" nonos-mk-arm-capsules,true)
	@echo "Building kernel (aarch64, $(ARM_KERNEL_FEATURES))..."
	@$(call nonos_make_ceiling,$(ARM_KERNEL_FEATURES))
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(nonos_with_ceiling) $(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features --features $(ARM_KERNEL_FEATURES)

# The same kernel as an arm64 Image, for loaders that hand over a device tree.
# The -kernel of QEMU passes one in x0 for an Image and none for an ELF, and the
# header start.S puts first is what tells the two apart. objcopy keeps it: the
# Image is the load segments from the link address on, BSS left to the kernel.
LLVM_OBJCOPY ?= llvm-objcopy
ARM_IMAGE := $(TARGET_DIR)/aarch64-nonos/release/nonos-kernel.img

nonos-mk-arm-image: nonos-mk-arm
	@$(LLVM_OBJCOPY) -O binary $(TARGET_DIR)/aarch64-nonos/release/nonos-kernel $(ARM_IMAGE)
	@echo "Image: $(ARM_IMAGE)"

# The same image with one deliberate exception compiled in, for the aarch64 boot
# lane. Each stops at its exception by design, and scripts/check_aarch64_boot.py
# holds the line the kernel prints for it to what the architecture defines.
nonos-mk-arm-trap-sp0: | $(SIGNING_KEY)
	@echo "Building kernel (aarch64, microkernel-core + nonos-trap-proof-sp0)..."
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features \
		--features microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-trap-proof-sp0

nonos-mk-arm-trap-kernel-abort: | $(SIGNING_KEY)
	@echo "Building kernel (aarch64, microkernel-core + nonos-trap-proof-kernel-abort)..."
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features \
		--features microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-trap-proof-kernel-abort

nonos-mk-arm-trap-stack-overflow: | $(SIGNING_KEY)
	@echo "Building kernel (aarch64, microkernel-core + nonos-trap-proof-stack-overflow)..."
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features \
		--features microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-trap-proof-stack-overflow

nonos-mk-arm-trap-thread-stack: | $(SIGNING_KEY)
	@echo "Building kernel (aarch64, microkernel-core + nonos-trap-proof-thread-stack)..."
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features \
		--features microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-trap-proof-thread-stack

# The FIQ proof is the core kernel with nonos-proof-timer-fiq added, so
# nonos-mk-arm builds it, given that list and no capsules.
nonos-mk-arm-proof-timer-fiq:
	@$(MAKE) --no-print-directory ARM_CAPSULES= \
		ARM_KERNEL_FEATURES=microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-proof-timer-fiq \
		nonos-mk-arm

# The SME proof is the core kernel with nonos-proof-sme added, built the same way.
nonos-mk-arm-proof-sme:
	@$(MAKE) --no-print-directory ARM_CAPSULES= \
		ARM_KERNEL_FEATURES=microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-proof-sme \
		nonos-mk-arm

# Boot the aarch64 kernel under QEMU. Every flag here is load bearing.
#
#   gic-version=3   virt defaults to a GICv2. The kernel drives either, chosen
#                   from the device tree or, booted as an ELF without one, from
#                   the ID registers of the CPU; v3 is what this lane checks.
#   -cpu max        advertises the optional features, so the paths guarded by an
#                   ID register check are the ones that actually run. It is the
#                   closer proxy for a Neoverse or an M series part than a72 is,
#                   and it is what caught the MTE and SVE gaps.
#   virtio-rng-pci  the RNG refuses to seed from nothing, so without an entropy
#                   source the boot stops at init_rng and says so.
#
# Every run boots the arm64 Image, as real loaders do, with QEMU device tree
# in x0. The kernel is a static PIE that relocates itself, so its ELF is ET_DYN,
# which not the ELF loader of every QEMU takes; the Image is the boot protocol
# form and the one a Pi firmware and U-Boot load.
ARM_QEMU_FLAGS := -M virt,gic-version=3 -cpu max -m 512 -nographic \
		-serial mon:stdio -device virtio-rng-pci

# Build with the in-kernel microbenchmarks compiled in and boot far enough to
# print them. The numbers are cycle counts from the paths of the kernel, so they
# belong to this image and this machine, not to a marketing table.
nonos-mk-arm-bench: nonos-mk-ensure-signing-key
	@echo "Building kernel (aarch64, microkernel-core + nonos-bench-micro)..."
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features \
		--features microkernel-core$(_boot_comma)nonos-arch-preview$(_boot_comma)nonos-bench-micro

# The same measurement image for x86_64. The kernel paths under test are the
# shared ones, so the two runs are comparable and the difference between them
# is the architecture rather than the build.
nonos-mk-bench-micro: nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-core + nonos-bench-micro,microkernel-core$(_boot_comma)nonos-bench-micro)

nonos-mk-arm-run: nonos-mk-arm-image
	@echo "Booting aarch64 Image under QEMU with its device tree (ctrl-a x to quit)..."
	@qemu-system-aarch64 $(ARM_QEMU_FLAGS) -kernel $(ARM_IMAGE)

# The name earlier lanes used for the Image boot, which is now every boot.
nonos-mk-arm-run-image: nonos-mk-arm-run

# The desktop needs a framebuffer, so this swaps -nographic for a virtio-gpu and
# keeps the serial log on the terminal. virt has no VGA to fall back on: without
# a display device the compositor has nothing to draw into.
ARM_GUI_QEMU_FLAGS := -M virt,gic-version=3 -cpu max -m 2048 \
		-device virtio-gpu-pci -device virtio-keyboard-pci \
		-device virtio-tablet-pci -device virtio-rng-pci \
		-serial mon:stdio

nonos-mk-arm-gui-run: nonos-mk-arm-gui
	@$(LLVM_OBJCOPY) -O binary $(TARGET_DIR)/aarch64-nonos/release/nonos-kernel $(ARM_IMAGE)
	@echo "Booting aarch64 desktop under QEMU..."
	@qemu-system-aarch64 $(ARM_GUI_QEMU_FLAGS) -kernel $(ARM_IMAGE)

# The Linux lane on aarch64, as nonos-mk-run-serial-log is on x86_64: the
# desktop kernel, which carries the Linux personality, booted on virt with
# the store on a virtio-blk disk. With NONOS_LINUX_GUESTS=1 the store holds
# the test guests, built for aarch64 (userland/linux_guests/Guests.mk). The
# disk is aarch64, so the x86_64 lanes' store is never repacked under
# it. The serial console goes to QEMU_SERIAL_LOG, and QEMU stops at power
# off.
ARM_BLK_IMG := $(TARGET_DIR)/qemu-virtio-blk-aarch64.img
ARM_LINUX_QEMU_FLAGS := -M virt,gic-version=3 -cpu max -m 2048 \
		-device virtio-gpu-pci -device virtio-keyboard-pci \
		-device virtio-tablet-pci -device virtio-rng-pci \
		-drive "file=$(ARM_BLK_IMG),if=none,id=vd0,format=raw" -device virtio-blk-pci,drive=vd0 \
		-display none -no-reboot

.PHONY: nonos-mk-arm-serial-log
nonos-mk-arm-serial-log:
	@$(MAKE) --no-print-directory NONOS_USER_TARGET=aarch64-nonos-user \
		QEMU_BLK_IMG=$(ARM_BLK_IMG) $(ARM_BLK_IMG).store.stamp
	@$(MAKE) --no-print-directory nonos-mk-arm-gui
	@$(LLVM_OBJCOPY) -O binary $(TARGET_DIR)/aarch64-nonos/release/nonos-kernel $(ARM_IMAGE)
	@mkdir -p $(dir $(QEMU_SERIAL_LOG))
	@echo "Booting the aarch64 desktop under QEMU, serial to $(QEMU_SERIAL_LOG)..."
	@qemu-system-aarch64 $(ARM_LINUX_QEMU_FLAGS) -serial "file:$(QEMU_SERIAL_LOG)" -kernel $(ARM_IMAGE)

nonos-mk-core: nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-core,microkernel-core)

# Core kernel with the transparent STARK attestation backend selected. The
# spawn gate verifies a money-grade membership proof instead of the pairing
# check, and the kernel self-attestation module is compiled in. The ship
# profiles carry the same feature with the full capsule set enrolled; this
# lane compiles the gate without any capsules, for gate work and CI checks.
nonos-mk-core-attested: nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-core,microkernel-core)

# -----------------------------------------------------------------------------
# Configurable build. Choose components with the menuconfig-style tool and build
# exactly that set. This is the front door for assembling your own kernel; the
# curated images are `make` (the full production system) and `make qemu`.
# -----------------------------------------------------------------------------

# The feature set and prerequisites for the configured build. A component
# selection (NONOS_PROFILE := custom) carries its own explicit feature list and
# the slugs it needs built; a hand-written profile resolves the standard way.
# Either way the capsule set is enrolled under one policy root so the kernel it
# embeds can attest every capsule it spawns.
ifeq ($(NONOS_PROFILE),custom)
FROM_CONFIG_FEATURES := $(NONOS_CUSTOM_FEATURES)
FROM_CONFIG_DEPS := nonos-mk-all-capsules-attested \
	$(foreach s,$(NONOS_CUSTOM_SLUGS),$($(s)_ARTIFACTS))
else
FROM_CONFIG_FEATURES = $(NONOS_PROFILE)
FROM_CONFIG_DEPS := nonos-mk-all-capsules-attested
endif

# Open the interactive configurator and write .nonos-config.
nonos-mk-menuconfig:
	@./tools/nonos-config

# Build the exact system described by .nonos-config and package it into a
# bootable image: enrol the capsules under the policy root, build the kernel
# with just the chosen features, then sign, attest, and package the ESP. Fails
# clearly if no config has been written yet.
nonos-mk-from-config: $(FROM_CONFIG_DEPS) nonos-mk-check-deps nonos-mk-ensure-signing-key
	@test -f "$(NONOS_CONFIG_FILE)" || { echo "no $(NONOS_CONFIG_FILE); run make menu first"; exit 1; }
	@echo "Building from $(NONOS_CONFIG_FILE) ($(NONOS_PROFILE), rollback index $(NONOS_ROLLBACK_INDEX))..."
	$(call nonos_kernel_build,$(NONOS_PROFILE) from $(NONOS_CONFIG_FILE),$(FROM_CONFIG_FEATURES))
	@$(MAKE) --no-print-directory nonos-mk-esp
	@echo
	@echo "Bootable image ready: $(ESP_DIR)"
	@echo "Boot it with:  make boot-image"

# The same three for an image of your own, signed with the development keys of
# this checkout. The keys are made first and by a make of their own, because
# the rules of the certificates are read with the names of the keys there are.
OWN_KEY_NAMES = $(sort $(foreach s,$(NONOS_VERIFIED_CAPSULES) $(_NONOS_NAMED_DEV),\
	$(foreach k,$($(s)_KEY_ED_SEED) $($(s)_KEY_MLDSA_SEED),$(notdir $(basename $(k))))))
.PHONY: nonos-mk-own-keys nonos-mk-own-image nonos-mk-run-own-image nonos-mk-own-usb-img
nonos-mk-own-keys: $(CAPSULE_SIGN_BIN)
	@$(NONOS_PYTHON) tools/nonos-own-keys --signer $(CAPSULE_SIGN_BIN) --trust $(TARGET_DIR)/own-trust $(OWN_KEY_NAMES)
nonos-mk-own-image: nonos-mk-own-keys
	@$(MAKE) --no-print-directory NONOS_OWN_KEYS=1 nonos-mk-from-config
nonos-mk-run-own-image: nonos-mk-own-keys
	@$(MAKE) --no-print-directory NONOS_OWN_KEYS=1 nonos-mk-run-from-config
nonos-mk-own-usb-img: nonos-mk-own-keys
	@$(MAKE) --no-print-directory NONOS_OWN_KEYS=1 nonos-mk-usb-img

# Boot the image from-config just packaged, without rebuilding a different one:
# with its serial log in a file and no screen, or WINDOW=1 in a window. The
# machine is the one of every other boot (BOOT_HW in the Makefile), with a TPM
# and a folder of its own: a higher rollback index here refuses no other image.
OWN_MACHINE := $(TARGET_DIR)/own-machine
nonos-mk-run-from-config: $(QEMU_BLK_IMG)
	@test -f $(ESP_DIR)/EFI/nonos/kernel.bin || { echo "no image; run make image first"; exit 1; }
	@mkdir -p $(dir $(QEMU_SERIAL_LOG))
	@echo "Booting the from-config image in QEMU ($(if $(WINDOW),quit: Ctrl+A then X,serial log: $(QEMU_SERIAL_LOG)))..."
	@$(NONOS_PYTHON) tools/nonos-qemu --esp $(ESP_DIR) --data-disk $(QEMU_BLK_IMG) --state $(OWN_MACHINE) $(BOOT_TPM) $(strip $(BOOT_HW)) \
		$(if $(WINDOW),,--headless --serial $(QEMU_SERIAL_LOG)) $(QEMU_ARGS)

.PHONY: nonos-mk-run-from-config

nonos-mk-capsules: $(proof-io_ARTIFACTS) $(ramfs_BIN) $(keyring_BIN) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-capsules,microkernel-capsules)

# Input stack end-to-end proof. Dedicated build + ESP
# packaging that bypasses nonos-mk-esp (which always rebuilds the
# desktop-gui kernel); these targets sign+attest the just-built
# feature kernel into a lane-specific ESP. The trimmed fleet embeds the
# whole desktop input chain plus capsule_input_proof.
NONOS_INPUT_E2E_ARTIFACTS := $(proof-io_ARTIFACTS) $(ramfs_ARTIFACTS) \
	$(keyring_ARTIFACTS) $(entropy_ARTIFACTS) $(crypto_ARTIFACTS) \
	$(vfs_ARTIFACTS) $(driver-virtio-rng_ARTIFACTS) \
	$(driver-virtio-blk_ARTIFACTS) $(driver-virtio-gpu_ARTIFACTS) \
	$(driver-virtio-net_ARTIFACTS) $(net-l2_ARTIFACTS) $(net-ip_ARTIFACTS) \
	$(net-udp_ARTIFACTS) $(net-dhcp_ARTIFACTS) $(net-tcp_ARTIFACTS) \
	$(net-dns_ARTIFACTS) $(net-sockets_ARTIFACTS) $(net-nym_ARTIFACTS) \
	$(input-router_ARTIFACTS) $(compositor_ARTIFACTS) $(wm_ARTIFACTS) \
	$(image-codec_ARTIFACTS) $(clipboard_ARTIFACTS) $(attest_ARTIFACTS) \
	$(toolkit_ARTIFACTS) $(power_ARTIFACTS) $(input-proof_ARTIFACTS)

NONOS_BOOT_EFI := $(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi
NONOS_INPUT_PROBE_INJECT_ESP := $(TARGET_DIR)/esp-input-probe-inject

nonos-mk-ntp-sign: $(net-ntp_ARTIFACTS)

nonos-mk-ntp-test: $(proof-io_ARTIFACTS) $(driver-virtio-net_ARTIFACTS) \
		$(net-l2_ARTIFACTS) $(net-ip_ARTIFACTS) $(net-udp_ARTIFACTS) \
		$(net-dhcp_ARTIFACTS) $(net-ntp_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building kernel (nonos-ntp-smoketest)..."
	@$(call nonos_make_ceiling,nonos-ntp-smoketest)
	@NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(nonos_with_ceiling) $(CARGO) build $(KERNEL_BUILD_FLAGS) \
		--no-default-features --features nonos-ntp-smoketest

nonos-mk-image-viewer-test: $(proof-io_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building image_viewer capsule (nonos-image-viewer-smoketest)..."
	@$(MAKE) -B image-viewer_CARGO_FEATURES=nonos-image-viewer-smoketest nonos-mk-image-viewer-sign
	$(call nonos_kernel_build,microkernel-image-viewer-smoketest,microkernel-image-viewer-smoketest)

nonos-mk-video-player-test: $(proof-io_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building video_player capsule (nonos-video-player-smoketest)..."
	@$(MAKE) -B video-player_CARGO_FEATURES=nonos-video-player-smoketest nonos-mk-video-player-sign
	$(call nonos_kernel_build,microkernel-video-player-smoketest,microkernel-video-player-smoketest)

nonos-mk-driver-hda-smoketest-test: $(proof-io_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building kernel (microkernel-driver-hda-smoketest)..."
	@$(MAKE) -B driver-hda_CARGO_FEATURES=nonos-driver-hda-smoketest nonos-mk-driver-hda-sign
	@$(MAKE) -B audio_CARGO_FEATURES=nonos-audio-smoketest nonos-mk-audio-sign
	@$(MAKE) nonos-mk-stark-enroll-capsules
	$(call nonos_kernel_build,microkernel-driver-hda-smoketest,microkernel-driver-hda-smoketest)

nonos-mk-audio-player-smoketest-test: $(proof-io_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building capsules (audio-player smoketest)..."
	@$(MAKE) -B audio_player_CARGO_FEATURES=nonos-audio-player-smoketest vfs_CARGO_FEATURES=seed-audio-store \
		nonos-mk-audio_player-sign nonos-mk-vfs-sign
	@$(MAKE) nonos-mk-driver-hda-sign
	@$(MAKE) nonos-mk-audio-sign
	@$(MAKE) nonos-mk-stark-enroll-capsules
	$(call nonos_kernel_build,microkernel-audio-player-smoketest,microkernel-audio-player-smoketest)

# nonos-mk-desktop-gui-prod: the QEMU-bootable profile. This is NOT just a lighter
# cut of zerostate; it deliberately excludes the real-hardware driver capsules
# (iwlwifi, rtl8821ce, rtl8822ce, rtl8852be, rtl8169, e1000, rtl8139, ahci, hda, nvme, usb-msc, i2c)
# that have no counterpart under QEMU and block on spawn when their hardware is
# absent. The runtime, debug, and benchmark boot targets use this so a QEMU boot
# reaches the ready marker. The full hardware image is nonos-mk-zerostate, which
# is what ships and what the ISO carries; do not fold this into it.
# The capsules that link against the std platform layer, kept separate from
# the base set. The layer reaches the kernel through its pal trap, with each
# the registers of the architecture (toolchain/nonos-std/sys/pal/nonos/trap.rs), so they
# build for every user target; the arm desktop does not carry them yet.
# tokio-smoke is deliberately absent. It is the async runtime gate: a timer
# raced against an idle accept, forever, to prove the mio waker self-wakes.
# That is a test, and in the desktop image it held a steady share of a core for
# the life of the session while the services a desktop needs went hungry. The
# `microkernel-desktop-gui-async-gate` profile builds it.
DESKTOP_STD_TOOL_ARTIFACTS := $(std-proof_ARTIFACTS) $(ripgrep_ARTIFACTS) \
		$(install-cli_ARTIFACTS) \
		$(sd_ARTIFACTS) \
		$(csview_ARTIFACTS) \
		$(huniq_ARTIFACTS) \
		$(tokei_ARTIFACTS) \
		$(jsonxf_ARTIFACTS) \
		$(pastel_ARTIFACTS) \
		$(dotenv-linter_ARTIFACTS) \
		$(grex_ARTIFACTS) \
		$(libc-test_ARTIFACTS) \
		$(cpython_ARTIFACTS)

# Named by slug so the two flavours below stay in step. A capsule
# `_ARTIFACTS` includes its STARK attestation trailer, and generating one
# enrols every capsule in the policy root, tool capsules included.
DESKTOP_BASE_SLUGS := proof-io ramfs keyring entropy crypto vfs \
		driver-virtio-rng driver-virtio-blk driver-nvme driver-ahci driver-sdhci \
		driver-virtio-gpu \
		driver-virtio-net driver-ps2-input driver-xhci driver-usb-hid driver-usb-msc \
		net-core net-sockets net-nym net-anon socks5 policy wallpaper_catalog \
		installer input-router compositor wm desktop-shell image-codec \
		clipboard user-files login wallpaper toolkit about install install-cli model-fetch linux boot-splash \
		calculator simplex-ui market app_store setup-wizard \
		browser wallet-nonos terminal file-manager text-editor \
		settings process-manager attest power prove \
		audio driver-hda audio_player video-player shield

DESKTOP_BASE_CAPSULE_ARTIFACTS := \
		$(foreach s,$(DESKTOP_BASE_SLUGS),$($(s)_ARTIFACTS))

# The same capsules signed, without the attestation trailer. A profile built
# without the STARK spawn gate never reads one, and depending on it would drag
# the whole enrolment in.
DESKTOP_BASE_SIGNED_ARTIFACTS := \
		$(foreach s,$(DESKTOP_BASE_SLUGS),$($(s)_BIN) $($(s)_CERT) $($(s)_MANIFEST))

# The policy root enrols every capsule the STARK spawn gate will admit, tool
# capsules included, so it belongs with the profile that compiles that gate in.
DESKTOP_GUI_CAPSULE_ARTIFACTS := $(DESKTOP_BASE_CAPSULE_ARTIFACTS) \
		$(DESKTOP_STD_TOOL_ARTIFACTS) \
		$(ZK_POLICY_ROOT)

# A Linux-guest test image boots unattended, and first-boot setup waits for
# keys nobody presses. Under the setup profile the apps, the Linux personality
# among them, spawn only once setup exits, so that image would never start its
# guest. It builds the desktop profile without first-boot setup instead.
nonos-mk-desktop-gui-prod: $(DESKTOP_GUI_CAPSULE_ARTIFACTS) \
		nonos-mk-verify-desktop-gui-capsules \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
ifeq ($(NONOS_LINUX_GUESTS),1)
	$(call nonos_kernel_build,microkernel-desktop-gui (unattended guest test),microkernel-desktop-gui)
else
	$(call nonos_kernel_build,microkernel-setup-wizard,microkernel-desktop-gui$(_boot_comma)microkernel-setup-wizard)
endif

# nonos-mk-install-prod: the desktop profile for the install lane, which
# presents an NVMe target to QEMU so the installer has a disk that is not the
# store. The desktop profile carries the NVMe and AHCI drivers itself, since a
# machine may keep NONOS on either; init starts each only when its controller
# is present, so a driver without hardware no longer blocks on spawn.
nonos-mk-install-prod: $(DESKTOP_GUI_CAPSULE_ARTIFACTS) $(driver-nvme_ARTIFACTS) \
		nonos-mk-verify-desktop-gui-capsules \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-desktop-gui + nvme + install,microkernel-desktop-gui$(_boot_comma)nonos-capsule-driver-nvme)

# nonos-mk-ethernet-prod: the desktop profile with the wired NIC drivers in it.
# QEMU models the e1000 and the RTL8139, so each boots against its own device
# and has to take a lease through it; the RTL8169 has no QEMU model and is here
# to show a driver whose chip is absent exits and lets the boot go on.
ETHERNET_DRIVER_ARTIFACTS := $(driver-e1000_ARTIFACTS) $(driver-rtl8139_ARTIFACTS) \
		$(driver-rtl8169_ARTIFACTS)

nonos-mk-ethernet-prod: $(DESKTOP_GUI_CAPSULE_ARTIFACTS) $(ETHERNET_DRIVER_ARTIFACTS) \
		nonos-mk-verify-desktop-gui-capsules \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-desktop-gui + wired NICs,microkernel-desktop-gui$(_boot_comma)nonos-capsule-driver-e1000$(_boot_comma)nonos-capsule-driver-rtl8139$(_boot_comma)nonos-capsule-driver-rtl8169)

# nonos-mk-smp-prod: the desktop profile with the secondary CPUs turned on.
# Same capsule set and the same attestation, so a difference between this boot
# and the single-CPU one is the AP bring-up and nothing else.
nonos-mk-smp-prod: $(DESKTOP_GUI_CAPSULE_ARTIFACTS) \
		nonos-mk-verify-desktop-gui-capsules \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-desktop-gui + nonos-smp,microkernel-desktop-gui$(_boot_comma)nonos-smp)

# The desktop for aarch64. The capsule pass runs as a sub-make so
# NONOS_USER_TARGET reaches the artefact paths, which are expanded when the
# rules are read and so cannot be redirected by a target-specific variable.
# Signing runs over the aarch64 ELFs, and the certificates it writes land in
# the shared trust directory, so an x86_64 image built earlier needs its own
# capsule pass again before it will boot.
nonos-mk-arm-gui-capsules: $(DESKTOP_BASE_SIGNED_ARTIFACTS) $(ZK_POLICY_ROOT)

nonos-mk-arm-gui: nonos-mk-check-deps nonos-mk-ensure-signing-key
	@$(MAKE) NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_ENROLLED_CAPSULES="$(DESKTOP_BASE_SLUGS)" nonos-mk-arm-gui-capsules
	@echo "Building kernel (aarch64, microkernel-desktop-base)..."
	@$(call nonos_make_ceiling,microkernel-desktop-base$(_boot_comma)nonos-arch-preview)
	@NONOS_USER_TARGET=aarch64-nonos-user \
		NONOS_SIGNING_KEY=$(KERNEL_SIGNING_KEY) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(nonos_with_ceiling) $(CARGO) build $(ARM_KERNEL_BUILD_FLAGS) \
		--no-default-features \
		--features microkernel-desktop-base$(_boot_comma)nonos-arch-preview

# The image that ships runs every core it finds. Real machines have several,
# and a race only one core hides is still a race; the four-cpu QEMU lane
# (nonos-mk-run-smp-serial-log) is where it shows first.
# nonos-mk-zerostate: the canonical NONOS image. The whole ZeroState system in
# one build: every capsule and driver, the transparent STARK spawn gate
# enforced, dual Ed25519 + ML-DSA-65 signing, the anti-rollback index bound into
# the signature, and the TPM measured-boot path. This is what `make` builds and
# what ships; nonos-mk-desktop-gui-prod is the same recipe minus the
# real-hardware drivers, for booting under QEMU.
nonos-mk-zerostate: nonos-mk-all-capsules-attested \
		$(driver-iwlwifi_ARTIFACTS) $(driver-rtl8821ce_ARTIFACTS) \
		$(driver-rtl8822ce_ARTIFACTS) \
		$(driver-rtl8852be_ARTIFACTS) \
		nonos-mk-verify-desktop-gui-capsules \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,zerostate: microkernel-full-gui + nonos-smp,microkernel-full-gui$(_boot_comma)nonos-smp)

nonos-mk-input-probe-inject-prod: $(proof-io_ARTIFACTS) \
		$(driver-ps2-input_ARTIFACTS) $(driver-virtio-gpu_ARTIFACTS) \
		$(input-router_ARTIFACTS) $(compositor_ARTIFACTS) \
		$(input-probe_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-input-probe + input-probe-inject,microkernel-input-probe$(_boot_comma)input-probe-inject)

nonos-mk-input-probe-inject-esp: $(NONOS_BOOT_EFI)
	@$(MAKE) --no-print-directory nonos-mk-input-probe-inject-prod
	@$(MAKE) --no-print-directory $(TARGET_DIR)/kernel_attested.bin
	@mkdir -p $(NONOS_INPUT_PROBE_INJECT_ESP)/EFI/Boot $(NONOS_INPUT_PROBE_INJECT_ESP)/EFI/nonos
	@cp $(NONOS_BOOT_EFI) $(NONOS_INPUT_PROBE_INJECT_ESP)/EFI/Boot/BOOTX64.EFI
	@cp $(TARGET_DIR)/kernel_attested.bin $(NONOS_INPUT_PROBE_INJECT_ESP)/EFI/nonos/kernel.bin
	@printf "timeout=0\ndefault=nonos\n" > $(NONOS_INPUT_PROBE_INJECT_ESP)/EFI/nonos/boot.cfg
	@echo 'fs0:\EFI\Boot\BOOTX64.EFI' > $(NONOS_INPUT_PROBE_INJECT_ESP)/startup.nsh
	@# This target packs its own ESP instead of going through nonos-mk-esp, so
	@# it needs the same check: the staged kernel is the one just linked.
	@$(NONOS_PYTHON) scripts/check_staged_kernel.py --elf $(MICROKERNEL_BIN) \
		--staged $(NONOS_INPUT_PROBE_INJECT_ESP)/EFI/nonos/kernel.bin

nonos-mk-terminal-only-prod: $(proof-io_ARTIFACTS) $(ramfs_ARTIFACTS) $(keyring_ARTIFACTS) \
		$(entropy_ARTIFACTS) $(crypto_ARTIFACTS) $(vfs_ARTIFACTS) \
		$(driver-virtio-rng_ARTIFACTS) $(driver-virtio-gpu_ARTIFACTS) \
		$(driver-ps2-input_ARTIFACTS) $(input-router_ARTIFACTS) \
		$(compositor_ARTIFACTS) $(wm_ARTIFACTS) $(toolkit_ARTIFACTS) \
		$(terminal_ARTIFACTS) nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building kernel (microkernel-terminal-only)..."
	@$(call nonos_make_ceiling,microkernel-terminal-only)
	@RUSTUP_TOOLCHAIN=$(TOOLCHAIN) NONOS_SIGNING_KEY=$(NONOS_SIGNING_KEY) \
		$(nonos_with_ceiling) $(CARGO) build --release --target $(TARGET_TRIPLE) -Zbuild-std=core,alloc \
		-Zbuild-std-features=compiler-builtins-mem \
		--no-default-features --features microkernel-terminal-only

nonos-mk-terminal-test: $(proof-io_ARTIFACTS) $(ramfs_ARTIFACTS) $(keyring_ARTIFACTS) \
		$(entropy_ARTIFACTS) $(crypto_ARTIFACTS) $(vfs_ARTIFACTS) \
		$(driver-virtio-rng_ARTIFACTS) $(installer_ARTIFACTS) $(hello_ARTIFACTS) \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	@echo "Building terminal capsule (autorun-selftest)..."
	@$(MAKE) -B terminal_CARGO_FEATURES=nonos-autorun-selftest nonos-mk-terminal-sign
	@echo "Seeding vfs capsule store with the hello child..."
	@$(MAKE) -B vfs_CARGO_FEATURES=seed-terminal-store $(vfs_ARTIFACTS)
	$(call nonos_kernel_build,microkernel-terminal-smoketest,microkernel-terminal-smoketest)

# Sign + attest + ESP packaging

$(NONOS_ROLLBACK_STAMP):
	@mkdir -p $(TARGET_DIR)
	@rm -f $(TARGET_DIR)/.rollback-index.*
	@touch $@

$(TARGET_DIR)/kernel_signed.bin: $(TARGET_DIR)/x86_64-nonos/release/nonos-kernel \
		$(SIGNING_KEY) $(KERNEL_MLDSA65_KEY) $(KERNEL_MLDSA65_PUB) $(SIGN_TOOL) \
		$(NONOS_ROLLBACK_STAMP)
	@echo "Signing kernel (Ed25519 + ML-DSA-65, rollback index $(NONOS_ROLLBACK_INDEX))..."
	@mkdir -p $(TARGET_DIR)
	@$(SIGN_TOOL) --key $(KERNEL_SIGNING_KEY) --input $< --output $@ \
		--mldsa65-key $(KERNEL_MLDSA65_KEY) \
		--mldsa65-pub $(KERNEL_MLDSA65_PUB) \
		--rollback-index $(NONOS_ROLLBACK_INDEX) \
		--verify

nonos-mk-sign: $(TARGET_DIR)/kernel_signed.bin

# Kernel self-attestation: embed the path trailer the bootloader verifies
# against the enrolled kernel root before the jump. The trailer is bound to the
# kernel measurement by nonos-stark-enroll.
$(TARGET_DIR)/kernel_attested.bin: $(TARGET_DIR)/kernel_signed.bin $(EMBED_TOOL) $(KERNEL_ATTEST_STAMP)
	@echo "Embedding the kernel self-attestation trailer..."
	@$(EMBED_TOOL) --input $< --output $@ --proof-file $(KERNEL_ATTEST_TRAILER) --verbose

nonos-mk-attest: $(TARGET_DIR)/kernel_attested.bin

nonos-mk-esp: \
		$(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi \
		$(TARGET_DIR)/kernel_attested.bin
	@# Re-drive the whole attested-kernel chain at pack time. Recursive
	@# sub-makes relink the kernel after this target's prerequisites were
	@# resolved. If the ELF moved after its self-attestation was enrolled, the
	@# embedded trailer measures a kernel that no longer exists and the kernel
	@# refuses to boot. Deleting the enrollment forces it to bind the final
	@# ELF, then the sign and embed follow; re-statting here cannot be raced by
	@# an earlier resolution.
	@# Sequential re-drive. Recursive sub-makes may have relinked the kernel
	@# after this rule's prerequisites were resolved, so re-stat and re-run the
	@# chain in order: enrollment binds the final ELF, the bootloader bakes the
	@# root that enrollment produced, and the embed carries the trailer that
	@# matches both. One recipe, three ordered steps, no window in which a
	@# parallel job can observe a half-rebuilt chain; the old approach deleted
	@# the enrollment here, which shot any bootloader compile already in flight.
	@# Enrol, then rebuild the bootloader against the root that enrolment
	@# produced, then embed. Sequenced here rather than as a prerequisite of
	@# the bootloader: a bootloader built on its own, with the attest gate off
	@# or with no kernel to enrol, must not be made to demand an enrolment it
	@# has no way to perform.
	@$(MAKE) --no-print-directory nonos-mk-kernel-attest-ensure
	@rm -f $(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi
	@$(MAKE) --no-print-directory $(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi
	@$(MAKE) --no-print-directory nonos-mk-bootloader-attest
	@$(MAKE) --no-print-directory $(TARGET_DIR)/kernel_attested.bin
	@profile="$$(sed -n 1p $(KERNEL_PROFILE_RECORD) 2>/dev/null)"; \
	features="$$(sed -n 2p $(KERNEL_PROFILE_RECORD) 2>/dev/null)"; \
	echo "Packing the kernel built as: $${profile:-no record of its build}"; \
	if [ "$$features" = "microkernel-core" ]; then \
		echo "WARNING: this kernel starts no capsules; for a desktop: make nonos-mk-desktop-gui-prod nonos-mk-esp"; \
	fi
	@echo "Packaging EFI System Partition..."
	@mkdir -p $(ESP_DIR)/EFI/Boot $(ESP_DIR)/EFI/nonos
	@cp $(BOOTLOADER_DIR)/target/x86_64-unknown-uefi/release/nonos_boot.efi $(ESP_DIR)/EFI/Boot/BOOTX64.EFI
	@cp $(TARGET_DIR)/kernel_attested.bin $(ESP_DIR)/EFI/nonos/kernel.bin
	@cp $(BOOTLOADER_ATTEST_TRAILER) $(ESP_DIR)/EFI/nonos/bootloader.trailer
	@$(MAKE) --no-print-directory nonos-mk-boot-root-record
	@cp $(TARGET_DIR)/boot_root.approval $(ESP_DIR)/EFI/nonos/boot_root.approval
	@printf "timeout=0\ndefault=nonos\n" > $(ESP_DIR)/EFI/nonos/boot.cfg
	@echo 'fs0:\EFI\Boot\BOOTX64.EFI' > $(ESP_DIR)/startup.nsh
	@# The firmware package (MediaTek MT7921/MT7922): pinned files beside the
	@# image, never inside it; the loader reads them at boot. Without them the
	@# medium is still packed and mt7921e reports the package missing.
	@$(if $(filter 0,$(NONOS_FIRMWARE_PACKAGE)),true,$(NONOS_PYTHON) scripts/firmware_package.py \
		--esp $(ESP_DIR) $(NONOS_FIRMWARE_FROM) --optional)
	@# The ELF just linked is a byte prefix of what was staged, or the pack
	@# chain raced the link and this ESP boots an older kernel. Checked here
	@# rather than in each boot target, so nothing that consumes an ESP can
	@# skip it and no boot verdict can describe a kernel that is not in the
	@# tree.
	@$(NONOS_PYTHON) scripts/check_staged_kernel.py \
		--elf $(MICROKERNEL_BIN) --staged $(ESP_DIR)/EFI/nonos/kernel.bin
	@echo "ESP ready at $(ESP_DIR)"

# The record the kernel checks the loader against, for this build bootloader
# root. Without it every image halts at "The bootloader could not be checked".
# the signed record is used when it names this root, and refused when it
# names another; with no record, the scratch policy key signs one, at the
# rollback index the loader raises the TPM floor to.
.PHONY: nonos-mk-boot-root-record
nonos-mk-boot-root-record:
	@mkdir -p $(TARGET_DIR)
	@set -e; if [ -f "$(BOOT_ROOT_APPROVAL)" ]; then \
		[ "$$(od -An -v -tx1 -N32 "$(BOOT_ROOT_APPROVAL)")" = \
		  "$$(od -An -v -tx1 -N32 "$(BOOTLOADER_ATTEST_ROOT_BIN)")" ] || { \
			echo "$(BOOT_ROOT_APPROVAL) names another bootloader root; a maintainer signs one for this build"; \
			exit 1; }; \
		cp "$(BOOT_ROOT_APPROVAL)" $(TARGET_DIR)/boot_root.approval; \
		echo "boot-root record: the signed release record"; \
	elif [ -f "$(DEVICE_POLICY_KEY)" ]; then \
		$(NONOS_PYTHON) tools/nonos-policy-approve boot-root --root "$(BOOTLOADER_ATTEST_ROOT_BIN)" \
			--epoch $(NONOS_ROLLBACK_INDEX) --key "$(DEVICE_POLICY_KEY)" \
			--out $(TARGET_DIR)/boot_root.approval >/dev/null; \
		echo "boot-root record: development record signed at epoch $(NONOS_ROLLBACK_INDEX)"; \
	else \
		echo "no boot-root record: commit the signed $(BOOT_ROOT_APPROVAL), or make a scratch"; \
		echo "policy key at $(DEVICE_POLICY_KEY) (nonos-ci/scratch-trust-bootstrap.sh)"; \
		exit 1; \
	fi

# Where the firmware package comes from: a linux-firmware tree named by
# NONOS_FIRMWARE_SOURCE, or the pinned commit fetched once into target/.
# NONOS_FIRMWARE_PACKAGE=0 packs a medium without it.
NONOS_FIRMWARE_PACKAGE ?= 1
NONOS_FIRMWARE_FROM = $(if $(NONOS_FIRMWARE_SOURCE),--source $(NONOS_FIRMWARE_SOURCE),--fetch $(TARGET_DIR)/firmware/linux-firmware)

# The first stage between iBoot and the kernel on Apple silicon
# (nonos-apple-stage1). It checks the kernel self-attestation against an
# enrolled root the same way the aarch64 loader does, ARM_KERNEL_ATTEST_ROOT_BIN:
# without the root its build.rs stops and says so, so the stage has no
# development mode.
APPLE_STAGE1_DIR := nonos-apple-stage1
APPLE_STAGE1_OUT := target/apple-stage1
APPLE_STAGE1_ELF = $(APPLE_STAGE1_DIR)/target/aarch64-unknown-none-softfloat/release/nonos-apple-stage1
# The trust of the check, made fresh each run and used for nothing else.
APPLE_STAGE1_SCRATCH := $(APPLE_STAGE1_OUT)/scratch-trust
# The lowest signed kernel rollback index the stage admits
# (docs/apple/rollback.md). Every build names it; unset, the build stops.
# A release that must stop an older kernel raises it and ships a new stage.
APPLE_ROLLBACK_FLOOR ?=

# The stage and its boot object are built only from keys a person names on
# the command line or in the environment, and that exist: never from the
# defaults under KEYS_DIR, whose rules would make a key (mk/10-qemu.mk).
apple_named = case "$(origin $(1))" in "command line"|environment*) ;; \
	*) echo "$(1) is unset: name it; this target never makes a key"; exit 1;; esac; \
	test -f "$($(1))" || { echo "$(1): $($(1)) does not exist"; exit 1; }

.PHONY: nonos-mk-apple-stage1 nonos-mk-apple-stage1-check nonos-mk-apple-kernel-check
nonos-mk-apple-stage1:
	@$(call apple_named,$(if $(NONOS_TRUST_ANCHOR_PUBKEY),NONOS_TRUST_ANCHOR_PUBKEY,SIGNING_KEY))
	@$(call apple_named,KERNEL_MLDSA65_PUB)
	@echo "Building the Apple silicon first stage..."
	$(eval SIGNING_KEY_ABS := $(if $(filter /%,$(SIGNING_KEY)),$(SIGNING_KEY),$(shell pwd)/$(SIGNING_KEY)))
	@cd $(APPLE_STAGE1_DIR) && \
		$(if $(NONOS_TRUST_ANCHOR_PUBKEY),NONOS_TRUST_ANCHOR_PUBKEY=$(abspath $(NONOS_TRUST_ANCHOR_PUBKEY)),NONOS_SIGNING_KEY=$(SIGNING_KEY_ABS)) \
		NONOS_MLDSA65_PUBKEY=$(abspath $(KERNEL_MLDSA65_PUB)) \
		NONOS_KERNEL_ATTEST_ROOT=$(if $(ARM_KERNEL_ATTEST_ROOT_BIN),$(abspath $(ARM_KERNEL_ATTEST_ROOT_BIN))) \
		NONOS_APPLE_ROLLBACK_FLOOR=$(APPLE_ROLLBACK_FLOOR) \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) cargo build --release --locked
	@mkdir -p $(APPLE_STAGE1_OUT)
	@$(LLVM_OBJCOPY) -O binary $(APPLE_STAGE1_ELF) $(APPLE_STAGE1_OUT)/boot.bin
	@echo "  $(APPLE_STAGE1_OUT)/boot.bin, entry 0x800 (kmutil configure-boot --raw --entry-point 2048 --lowest-virtual-address 0)"

# The release boot object: the stage above with a signed, attested aarch64
# kernel appended where it looks for one (nonos-apple-stage1/src/carry.rs).
# tools/nonos-apple-boot-object checks the kernel with the code of the stage
# against the same public keys and floor before it appends it, and reads the
# result back. Public material only: APPLE_KERNEL is kernel_attested.bin,
# ARM_KERNEL_ATTEST_ROOT_BIN its enrolled root, NONOS_TRUST_ANCHOR_PUBKEY and
# KERNEL_MLDSA65_PUB the release public keys; each must be named.
APPLE_KERNEL ?=
APPLE_BOOT_OBJECT_DIR := tools/nonos-apple-boot-object
APPLE_BOOT_OBJECT_TOOL := $(APPLE_BOOT_OBJECT_DIR)/target/$(HOST_TARGET)/release/nonos-apple-boot-object
APPLE_BOOT_OBJECT_OUT := $(APPLE_STAGE1_OUT)/boot-object

$(APPLE_BOOT_OBJECT_TOOL): $(shell find $(APPLE_BOOT_OBJECT_DIR)/src -name '*.rs' 2>/dev/null) \
		$(APPLE_BOOT_OBJECT_DIR)/Cargo.toml $(APPLE_BOOT_OBJECT_DIR)/Cargo.lock \
		$(addprefix nonos-apple-stage1/src/,carry.rs carry_evidence.rs kernel_check.rs admitted.rs) \
		$(shell find $(BOOTLOADER_DIR)/src/image_format -name '*.rs' 2>/dev/null) \
		$(addprefix $(BOOTLOADER_DIR)/src/kernel_verify/,signature_message.rs self_attest_check.rs)
	@cd $(APPLE_BOOT_OBJECT_DIR) && RUSTFLAGS="" RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		$(CARGO) build --release --locked --target $(HOST_TARGET)

.PHONY: nonos-mk-apple-boot-object
nonos-mk-apple-boot-object: $(APPLE_BOOT_OBJECT_TOOL)
	@$(call apple_named,APPLE_KERNEL)
	@$(call apple_named,NONOS_TRUST_ANCHOR_PUBKEY)
	@$(call apple_named,KERNEL_MLDSA65_PUB)
	@$(call apple_named,ARM_KERNEL_ATTEST_ROOT_BIN)
	@$(MAKE) --no-print-directory nonos-mk-apple-stage1
	@$(MAKE) --no-print-directory nonos-mk-apple-stage-evidence
	@mkdir -p $(APPLE_BOOT_OBJECT_OUT)
	@# The record is looked for when this line runs, after the evidence step
	@# above wrote it; without one the tool refuses unless APPLE_NO_EVIDENCE=1.
	@if [ -f $(APPLE_STAGE_RECORD) ]; then \
		evidence="--stage-trailer $(APPLE_STAGE_TRAILER) --boot-record $(APPLE_STAGE_RECORD)"; \
	elif [ "$(APPLE_NO_EVIDENCE)" = 1 ]; then evidence=--no-evidence; fi; \
	$(APPLE_BOOT_OBJECT_TOOL) --stage-raw $(APPLE_STAGE1_OUT)/boot.bin \
		--stage-elf $(APPLE_STAGE1_ELF) --kernel $(APPLE_KERNEL) \
		--ed25519-pub $(NONOS_TRUST_ANCHOR_PUBKEY) --mldsa65-pub $(KERNEL_MLDSA65_PUB) \
		--attest-root $(ARM_KERNEL_ATTEST_ROOT_BIN) $$evidence \
		--floor $(APPLE_ROLLBACK_FLOOR) --output $(APPLE_BOOT_OBJECT_OUT)/boot.bin

# The evidence the kernel checks the stage against, as nonos-mk-arm-boot-evidence
# makes it for the aarch64 loader: the stage enrolled under the measurement it
# takes of itself (nonos-stark-enroll apple-stage1), in a tree of its own, and
# the boot-root record the device policy key signs for that root. The signed
# release record is APPLE_BOOT_ROOT_APPROVAL; without one the scratch policy
# key signs, and without that key the object carries neither and the kernel
# stops at its check of the stage. The record is never made here for a
# release: a maintainer signs it for the root this prints.
APPLE_STAGE_EVIDENCE := $(APPLE_STAGE1_OUT)/evidence
APPLE_STAGE_ROOT := $(APPLE_STAGE_EVIDENCE)/stage_attest_root.bin
APPLE_STAGE_TRAILER := $(APPLE_STAGE_EVIDENCE)/stage.zk_trailer.bin
APPLE_STAGE_RECORD := $(APPLE_STAGE_EVIDENCE)/boot_root.approval
APPLE_BOOT_ROOT_APPROVAL ?= $(NONOS_TRUST_DIR)/policy/boot_root_apple.approval

.PHONY: nonos-mk-apple-stage-evidence
nonos-mk-apple-stage-evidence: $(NONOS_STARK_ENROLL)
	@rm -rf $(APPLE_STAGE_EVIDENCE) && mkdir -p $(APPLE_STAGE_EVIDENCE)
	@echo "Enrolling the Apple first stage (about a minute)..."
	@$(NONOS_STARK_ENROLL) apple-stage1 $(APPLE_STAGE1_ELF) $(APPLE_STAGE1_OUT)/boot.bin \
		$(APPLE_STAGE_ROOT) $(APPLE_STAGE_TRAILER)
	@if [ -f "$(APPLE_BOOT_ROOT_APPROVAL)" ]; then \
		[ "$$(od -An -v -tx1 -N32 "$(APPLE_BOOT_ROOT_APPROVAL)")" = \
		  "$$(od -An -v -tx1 -N32 $(APPLE_STAGE_ROOT))" ] || { \
			echo "$(APPLE_BOOT_ROOT_APPROVAL) names another stage root; a maintainer signs one for this build"; \
			exit 1; }; \
		cp "$(APPLE_BOOT_ROOT_APPROVAL)" $(APPLE_STAGE_RECORD); \
		echo "Apple stage boot-root record: the signed release record"; \
	elif [ -f "$(DEVICE_POLICY_KEY)" ]; then \
		$(NONOS_PYTHON) tools/nonos-policy-approve boot-root --root $(APPLE_STAGE_ROOT) \
			--epoch $(NONOS_ROLLBACK_INDEX) --key "$(DEVICE_POLICY_KEY)" \
			--out $(APPLE_STAGE_RECORD) >/dev/null || exit 1; \
		echo "Apple stage boot-root record: SCRATCH, signed by $(DEVICE_POLICY_KEY)"; \
	else \
		echo "Apple stage boot evidence: no record at $(APPLE_BOOT_ROOT_APPROVAL) and no policy key;"; \
		echo "  the kernel will stop at its check of the stage"; \
	fi

# Throwaway keys and two test kernels (scripts/apple_stage1_test_kernel.py),
# each enrolled under a root of its own, signed at rollback index 7 and
# attested by the tools the aarch64 ESP uses. The stage is built to trust
# the kernel it enters (--entered), and boots carrying it and each of its
# mutants; a second build trusts an ET_EXEC kernel, which it must admit and
# then refuse to place. The carrying boots run on the boot object
# tools/nonos-apple-boot-object writes from public material, which must be
# the layout byte of the script for byte. The enroll key is made here with
# the other keys, for this run alone. Nothing under .keys or the trust
# tree is read or written.
APPLE_STAGE1_SIGN = $(SIGN_TOOL) --key $(APPLE_STAGE1_SCRATCH)/ed25519.seed \
	--mldsa65-key $(APPLE_STAGE1_SCRATCH)/mldsa65.seed --mldsa65-pub $(APPLE_STAGE1_SCRATCH)/mldsa65.pub \
	--rollback-index 7 --verify
APPLE_STAGE1_SEMIHOSTED = $(APPLE_STAGE1_DIR)/target/semihosting/aarch64-unknown-none-softfloat/release/nonos-apple-stage1
APPLE_STAGE1_EXEC_BUILT = $(APPLE_STAGE1_DIR)/target/semihosting-exec/aarch64-unknown-none-softfloat/release/nonos-apple-stage1
nonos-mk-apple-stage1-check: $(SIGN_TOOL) $(EMBED_TOOL) $(NONOS_STARK_ENROLL) $(CAPSULE_SIGN_BIN) \
		$(APPLE_BOOT_OBJECT_TOOL)
	@rm -rf $(APPLE_STAGE1_SCRATCH) && mkdir -p $(APPLE_STAGE1_SCRATCH)
	@head -c 32 /dev/urandom > $(APPLE_STAGE1_SCRATCH)/ed25519.seed
	@(umask 077 && head -c 32 /dev/urandom > $(APPLE_STAGE1_SCRATCH)/enroll_key.bin)
	@$(CAPSULE_SIGN_BIN) keygen --alg mldsa65 --out $(APPLE_STAGE1_SCRATCH)/mldsa65 >/dev/null
	@python3 scripts/apple_stage1_test_kernel.py --entered $(APPLE_STAGE1_SCRATCH)/kernel.elf
	@python3 scripts/apple_stage1_test_kernel.py $(APPLE_STAGE1_SCRATCH)/exec.elf
	@echo "Enrolling the two test kernels (about a minute each)..."
	@for k in kernel exec; do \
		NONOS_ENROLL_KEY=$(abspath $(APPLE_STAGE1_SCRATCH)/enroll_key.bin) \
		$(NONOS_STARK_ENROLL) kernel $(APPLE_STAGE1_SCRATCH)/$$k.elf \
			$(APPLE_STAGE1_SCRATCH)/$$k-root.bin $(APPLE_STAGE1_SCRATCH)/$$k-trailer.bin || exit 1; \
		$(APPLE_STAGE1_SIGN) --input $(APPLE_STAGE1_SCRATCH)/$$k.elf \
			--output $(APPLE_STAGE1_SCRATCH)/$$k-signed.bin >/dev/null || exit 1; \
		$(EMBED_TOOL) --input $(APPLE_STAGE1_SCRATCH)/$$k-signed.bin \
			--output $(APPLE_STAGE1_SCRATCH)/$$k-attested.bin \
			--proof-file $(APPLE_STAGE1_SCRATCH)/$$k-trailer.bin >/dev/null || exit 1; \
	done
	@for k in kernel exec; do \
		dir=semihosting; [ $$k = exec ] && dir=semihosting-exec; \
		(cd $(APPLE_STAGE1_DIR) && \
		NONOS_SIGNING_KEY=$(abspath $(APPLE_STAGE1_SCRATCH)/ed25519.seed) \
		NONOS_MLDSA65_PUBKEY=$(abspath $(APPLE_STAGE1_SCRATCH)/mldsa65.pub) \
		NONOS_KERNEL_ATTEST_ROOT=$(abspath $(APPLE_STAGE1_SCRATCH))/$$k-root.bin \
		NONOS_APPLE_ROLLBACK_FLOOR=0 \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) cargo build --release --locked \
		--features semihosting --target-dir target/$$dir) || exit 1; \
	done
	@# A stage with no floor named is never built.
	@out=$$(cd $(APPLE_STAGE1_DIR) && env -u NONOS_APPLE_ROLLBACK_FLOOR \
		NONOS_SIGNING_KEY=$(abspath $(APPLE_STAGE1_SCRATCH)/ed25519.seed) \
		NONOS_MLDSA65_PUBKEY=$(abspath $(APPLE_STAGE1_SCRATCH)/mldsa65.pub) \
		NONOS_KERNEL_ATTEST_ROOT=$(abspath $(APPLE_STAGE1_SCRATCH))/kernel-root.bin \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) cargo build --release --locked \
		--features semihosting --target-dir target/semihosting 2>&1); \
	if echo "$$out" | grep -q 'NONOS_APPLE_ROLLBACK_FLOOR is unset'; then \
		echo "  a stage with no rollback floor named: refused"; \
	else echo "a stage was built with no rollback floor named"; exit 1; fi
	@mkdir -p $(APPLE_STAGE1_OUT)
	@cp $(APPLE_STAGE1_SEMIHOSTED) $(APPLE_STAGE1_OUT)/stage1-semihosting.elf
	@$(LLVM_OBJCOPY) -O binary $(APPLE_STAGE1_OUT)/stage1-semihosting.elf $(APPLE_STAGE1_OUT)/stage1-semihosting.bin
	@cp $(APPLE_STAGE1_EXEC_BUILT) $(APPLE_STAGE1_OUT)/stage1-exec.elf
	@$(LLVM_OBJCOPY) -O binary $(APPLE_STAGE1_OUT)/stage1-exec.elf $(APPLE_STAGE1_OUT)/stage1-exec.bin
	@# The scratch Ed25519 public key, as sign-kernel reports it.
	@$(APPLE_STAGE1_SIGN) --input $(APPLE_STAGE1_SCRATCH)/kernel.elf --output /dev/null \
		| sed -n 's/^Public Key (hex): //p' \
		| python3 -c 'import sys; sys.stdout.buffer.write(bytes.fromhex(sys.stdin.read().strip()))' \
		> $(APPLE_STAGE1_SCRATCH)/ed25519.pub
	@$(APPLE_BOOT_OBJECT_TOOL) --stage-raw $(APPLE_STAGE1_OUT)/stage1-semihosting.bin \
		--stage-elf $(APPLE_STAGE1_OUT)/stage1-semihosting.elf \
		--kernel $(APPLE_STAGE1_SCRATCH)/kernel-attested.bin \
		--ed25519-pub $(APPLE_STAGE1_SCRATCH)/ed25519.pub --mldsa65-pub $(APPLE_STAGE1_SCRATCH)/mldsa65.pub \
		--attest-root $(APPLE_STAGE1_SCRATCH)/kernel-root.bin --floor 0 --no-evidence \
		--output $(APPLE_STAGE1_SCRATCH)/boot-object.bin
	@python3 scripts/check_apple_stage1.py --stage $(APPLE_STAGE1_OUT)/stage1-semihosting.bin \
		--elf $(APPLE_STAGE1_OUT)/stage1-semihosting.elf \
		--kernel $(APPLE_STAGE1_SCRATCH)/kernel-attested.bin --unattested $(APPLE_STAGE1_SCRATCH)/kernel-signed.bin \
		--object $(APPLE_STAGE1_SCRATCH)/boot-object.bin \
		--exec-stage $(APPLE_STAGE1_OUT)/stage1-exec.bin --exec-elf $(APPLE_STAGE1_OUT)/stage1-exec.elf \
		--exec-kernel $(APPLE_STAGE1_SCRATCH)/exec-attested.bin

# The real aarch64 kernel, built as the Mac bring-up stages it (its boot
# log on screen, NONOS_FBCONSOLE=1) and with its console kept in RAM
# (nonos-log-tail), signed and attested under throwaway keys made here,
# carried by a stage built to trust them and booted under QEMU as iBoot
# would (scripts/check_apple_kernel.py). First the kernel must pass
# tools/nonos-apple-premmu: nothing an Apple core refuses with the MMU off
# (an atomic, DC ZVA, an SMC or HVC) on any path before it is on. The
# stage must enter it, its log
# must reach the AIC3 brought up, and its console must be on the panel.
# Nothing under .keys or the trust tree is read or written; the kernel
# under target/aarch64-nonos is rebuilt with these features.
APPLE_KERNEL_CHECK := $(APPLE_STAGE1_OUT)/kernel-check
.PHONY: nonos-mk-apple-kernel-check
nonos-mk-apple-kernel-check: $(SIGN_TOOL) $(EMBED_TOOL) $(NONOS_STARK_ENROLL) $(CAPSULE_SIGN_BIN)
	@rm -rf $(APPLE_KERNEL_CHECK) && mkdir -p $(APPLE_KERNEL_CHECK)
	@head -c 32 /dev/urandom > $(APPLE_KERNEL_CHECK)/ed25519.seed
	@(umask 077 && head -c 32 /dev/urandom > $(APPLE_KERNEL_CHECK)/enroll_key.bin)
	@$(CAPSULE_SIGN_BIN) keygen --alg mldsa65 --out $(APPLE_KERNEL_CHECK)/mldsa65 >/dev/null
	@NONOS_FBCONSOLE=1 $(MAKE) --no-print-directory nonos-mk-arm ARM_KERNEL_EXTRA_FEATURES=nonos-log-tail \
		SIGNING_KEY=$(abspath $(APPLE_KERNEL_CHECK)/ed25519.seed)
	@cp $(ARM_KERNEL_ELF) $(APPLE_KERNEL_CHECK)/kernel.elf
	@# Nothing an Apple core refuses with the MMU off may run before it is on.
	@python3 -I tools/nonos-apple-premmu/nonos_apple_premmu.py $(APPLE_KERNEL_CHECK)/kernel.elf \
		--accept tools/nonos-apple-premmu/accept.txt
	@echo "Enrolling the kernel (about a minute)..."
	@NONOS_ENROLL_KEY=$(abspath $(APPLE_KERNEL_CHECK)/enroll_key.bin) \
		$(NONOS_STARK_ENROLL) kernel $(APPLE_KERNEL_CHECK)/kernel.elf \
		$(APPLE_KERNEL_CHECK)/root.bin $(APPLE_KERNEL_CHECK)/trailer.bin
	@$(SIGN_TOOL) --key $(APPLE_KERNEL_CHECK)/ed25519.seed \
		--mldsa65-key $(APPLE_KERNEL_CHECK)/mldsa65.seed --mldsa65-pub $(APPLE_KERNEL_CHECK)/mldsa65.pub \
		--rollback-index 0 --verify --input $(APPLE_KERNEL_CHECK)/kernel.elf \
		--output $(APPLE_KERNEL_CHECK)/signed.bin >/dev/null
	@$(EMBED_TOOL) --input $(APPLE_KERNEL_CHECK)/signed.bin --output $(APPLE_KERNEL_CHECK)/attested.bin \
		--proof-file $(APPLE_KERNEL_CHECK)/trailer.bin >/dev/null
	@# The stage is built from the public key alone, as a release stage is.
	@$(SIGN_TOOL) --key $(APPLE_KERNEL_CHECK)/ed25519.seed --input $(APPLE_KERNEL_CHECK)/kernel.elf \
		--output /dev/null | sed -n 's/^Public Key (hex): //p' \
		| python3 -c 'import sys; sys.stdout.buffer.write(bytes.fromhex(sys.stdin.read().strip()))' \
		> $(APPLE_KERNEL_CHECK)/ed25519.pub
	@(cd $(APPLE_STAGE1_DIR) && \
		NONOS_TRUST_ANCHOR_PUBKEY=$(abspath $(APPLE_KERNEL_CHECK)/ed25519.pub) \
		NONOS_MLDSA65_PUBKEY=$(abspath $(APPLE_KERNEL_CHECK)/mldsa65.pub) \
		NONOS_KERNEL_ATTEST_ROOT=$(abspath $(APPLE_KERNEL_CHECK)/root.bin) \
		NONOS_APPLE_ROLLBACK_FLOOR=0 \
		RUSTUP_TOOLCHAIN=$(TOOLCHAIN) cargo build --release --locked \
		--features semihosting --target-dir target/kernel-check)
	@cp $(APPLE_STAGE1_DIR)/target/kernel-check/aarch64-unknown-none-softfloat/release/nonos-apple-stage1 \
		$(APPLE_KERNEL_CHECK)/stage.elf
	@$(LLVM_OBJCOPY) -O binary $(APPLE_KERNEL_CHECK)/stage.elf $(APPLE_KERNEL_CHECK)/stage.bin
	@# The stage enrolled under the measurement it takes of itself. QEMU stops
	@# the kernel at its first IPI, before its check of the stage, so the
	@# record only has to be carried and handed over, never signed.
	@NONOS_ENROLL_KEY=$(abspath $(APPLE_KERNEL_CHECK)/enroll_key.bin) \
		$(NONOS_STARK_ENROLL) apple-stage1 $(APPLE_KERNEL_CHECK)/stage.elf $(APPLE_KERNEL_CHECK)/stage.bin \
		$(APPLE_KERNEL_CHECK)/stage-root.bin $(APPLE_KERNEL_CHECK)/stage-trailer.bin
	@printf 'a boot-root record the kernel never reaches under QEMU' > $(APPLE_KERNEL_CHECK)/record.bin
	@python3 scripts/check_apple_kernel.py --stage $(APPLE_KERNEL_CHECK)/stage.bin \
		--elf $(APPLE_KERNEL_CHECK)/stage.elf --kernel $(APPLE_KERNEL_CHECK)/attested.bin \
		--kernel-elf $(APPLE_KERNEL_CHECK)/kernel.elf \
		--trailer $(APPLE_KERNEL_CHECK)/stage-trailer.bin --record $(APPLE_KERNEL_CHECK)/record.bin

# The boot object on the Apple cores of this Mac, inside macOS, by QEMU over
# Hypervisor.framework (tools/nonos_apple_bench): kernel and stage patched
# where a guest may not touch a register of Apple, then enrolled and signed
# under keys made outside the repository for this run, and the panel read
# back as text. BENCH_ACCEL=tcg boots it with no Apple core, on any machine.
# The kernel under target/aarch64-nonos is rebuilt to trust those keys.
BENCH_ACCEL ?= hvf
BENCH_SECONDS ?= 45
BENCH_OUT ?=
.PHONY: nonos-mk-apple-bench
nonos-mk-apple-bench: $(SIGN_TOOL) $(EMBED_TOOL) $(NONOS_STARK_ENROLL) $(CAPSULE_SIGN_BIN) $(APPLE_BOOT_OBJECT_TOOL)
	@python3 tools/nonos-apple-bench run --enroll $(NONOS_STARK_ENROLL) --sign $(SIGN_TOOL) \
		--embed $(EMBED_TOOL) --object $(APPLE_BOOT_OBJECT_TOOL) --capsule-sign $(CAPSULE_SIGN_BIN) \
		--objcopy $(LLVM_OBJCOPY) --accel $(BENCH_ACCEL) --seconds $(BENCH_SECONDS) \
		$(if $(BENCH_OUT),--out "$(BENCH_OUT)")

# The number make menu counts the signatures of a build against.
ifneq ($(filter nonos-mk-from-config,$(MAKECMDGOALS)),)
$(info Parts to build: $(words $(sort $(NONOS_VERIFIED_CAPSULES) $(NONOS_CHOSEN_DEV))))
endif
