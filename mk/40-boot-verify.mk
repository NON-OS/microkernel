# The gates over a built kernel and the wider boots: capability parity, the
# assumption register, the TCB budget and symbol scan, the SMP, install and
# DMA-protection lanes, and the machine matrix.

# Verify

# Capability parity runs first and on its own. A capsule that declares a bit
# the kernel means differently is granted the wrong permission with every layer
# below agreeing, so this fails before anything is built or signed. The
# attestation parameters are the same class of invariant: a prover and a
# verifier reading different round or query counts agree on nothing, and the
# only symptom is a kernel that refuses its own boot, so the guard that pins
# those constants to one file runs in the same lane.
nonos-mk-check-caps:
	@$(NONOS_PYTHON) scripts/check_cap_parity.py
	@$(NONOS_PYTHON) scripts/check_attest_params.py

# Every assumption the security rests on is named in one register, and a new
# one that is not fails here, before a build.
.PHONY: nonos-mk-check-assumptions
nonos-mk-check-assumptions:
	@$(NONOS_PYTHON) tools/nonos-assumptions

nonos-mk-static: nonos-mk-check-caps nonos-mk-check-assumptions
	@./nonos-ci/run-static-checks.sh
	@$(NONOS_PYTHON) nonos-ci/check-capsule-targets.py

# The size of Ring 0 against its budget, from the kernel the last build produced.
# Run after `nonos-mk-capsules`; TCB_BUDGET picks the file of another profile.
TCB_BUDGET ?= nonos-ci/baselines/tcb-x86_64-capsules.txt
.PHONY: nonos-mk-tcb
nonos-mk-tcb:
	@$(NONOS_PYTHON) tools/nonos-tcb --by-module --baseline $(TCB_BUDGET)
	@$(NONOS_PYTHON) tools/nonos-proof-coverage --baseline scripts/baselines/proof-coverage.txt

MICROKERNEL_BIN := $(TARGET_DIR)/x86_64-nonos/release/nonos-kernel

# Patterns are matched against demangled `nm` output, so each entry is
# a qualified module-path fragment, not a raw substring. Raw substrings
# false-match the v0 mangling: `ext4` would hit `process::context::full`
# because the mangled name contains `7context4full`. The leading and
# trailing `::` anchors match the path separator emitted by --demangle.
MICROKERNEL_FORBIDDEN_SYMBOLS := \
  ::ext4:: ::fat32:: ::btrfs:: ::xfs:: ::f2fs:: ::squashfs:: ::overlayfs:: ::nfs:: \
  ::ahci:: ::nvme:: ::virtio_blk:: ::dm_crypt:: ::md_raid:: ::zswap:: ::hibernate:: \
  ::desktop:: ::graphics:: ::shell:: ::apps_service:: ::agents_service:: ::network_service::

nonos-mk-scan:
	@echo "Scanning microkernel image for legacy symbols..."
	@if [ ! -f "$(MICROKERNEL_BIN)" ]; then \
		echo "FAIL: microkernel binary not found at $(MICROKERNEL_BIN)"; \
		echo "      build first via 'make nonos-mk-capsules'"; \
		exit 1; \
	fi
	@dump=$$(mktemp); \
	if nm --demangle "$(MICROKERNEL_BIN)" >$$dump 2>/dev/null; then :; \
	else nm "$(MICROKERNEL_BIN)" 2>/dev/null >$$dump; fi; \
	fail=0; \
	for sym in $(MICROKERNEL_FORBIDDEN_SYMBOLS); do \
		hits=$$(grep -F "$$sym" $$dump \
			| grep -v 'syscall::contract::cap_table::graphics' \
			| grep -v 'syscall::dispatch::router::graphics' \
			| head -3); \
		if [ -n "$$hits" ]; then \
			echo "FAIL: image contains symbol matching '$$sym':"; \
			echo "$$hits"; \
			fail=1; \
		fi; \
	done; \
	rm -f $$dump; \
	if [ $$fail -ne 0 ]; then exit 1; fi
	@bash nonos-ci/scan-microkernel-symbols.sh "$(MICROKERNEL_BIN)"
	@echo "PASS: no legacy-tree symbols"

# Fast lane: static gates only, no kernel build.
nonos-mk-verify-fast: nonos-mk-static

# Full lane: static gates, then production desktop trust gates, then scan.
nonos-mk-verify: nonos-mk-static
	@$(MAKE) nonos-mk-verify-trust
	@$(MAKE) nonos-mk-scan

# Full test: verify + required QEMU boot harnesses.
nonos-mk-test: nonos-mk-verify nonos-mk-boot-ramfs nonos-mk-boot-keyring nonos-mk-boot-desktop-gui

# The multiprocessor boot. Identical to nonos-mk-run-serial-log except that
# QEMU is given more than one CPU and the kernel is built with nonos-smp, so
# the [SMP-PROOF] line in the log is the AP bring-up reporting itself.
nonos-mk-run-smp-serial-log: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP)
	$(call nonos_kernel_and_esp,nonos-mk-smp-prod)
	@mkdir -p $(dir $(QEMU_SMP_SERIAL_LOG))
	@echo "Booting NONOS on $(QEMU_SMP) CPUs in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  Serial log: $(QEMU_SMP_SERIAL_LOG)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) \
		-serial "file:$(QEMU_SMP_SERIAL_LOG)" -display none -no-reboot
# The install lane. Boots the desktop with a blank NVMe disk attached beside
# the virtio-blk store, so "Install NONOS" in the launcher has a target that
# is not the disk the system is running from. The target image is sparse and
# eight GiB: big enough to look like a real drive to the layout code, cheap
# until something is written to it. A second target boots what the installer
# wrote as the only disk, which is the proof that the disk it produced boots.
INSTALL_TARGET_IMG := $(TARGET_DIR)/install-target.img

$(INSTALL_TARGET_IMG):
	@mkdir -p $(dir $@)
	@truncate -s 8G $@

.PHONY: nonos-mk-run-install nonos-mk-run-installed nonos-mk-install-target-reset
nonos-mk-install-target-reset:
	@rm -f $(INSTALL_TARGET_IMG)

# The kernel build and the ESP packing are sequenced in the recipe, not
# listed as prerequisites. Prerequisites run in parallel under -j, and the
# ESP rule re-drives the signing chain against whatever ELF is on disk at
# that moment: with the featured kernel still linking, that was the previous
# build, and the ESP shipped a kernel without the NVMe driver or the
# installer while the log said both were in.
nonos-mk-run-install: nonos-mk-swtpm-start $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW) $(INSTALL_TARGET_IMG)
	@$(MAKE) --no-print-directory nonos-mk-install-prod
	@$(MAKE) --no-print-directory nonos-mk-esp
	@echo "Booting NONOS with a blank NVMe install target..."
	@echo "  Target: $(INSTALL_TARGET_IMG) (nvme, serial NONOS-TARGET)"
	@echo "  Quit: Ctrl+A then X"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_BLK) \
		-drive "file=$(INSTALL_TARGET_IMG),if=none,id=tgt,format=raw" \
		-device nvme,drive=tgt,serial=NONOS-TARGET \
		$(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_TPM) \
		-serial mon:stdio -vga none -display $(QEMU_DISPLAY) -no-reboot

nonos-mk-run-installed: nonos-mk-swtpm-start $(QEMU_OVMF_VARS_RW)
	@test -f $(INSTALL_TARGET_IMG) || { echo "no install target yet: run make qemu-install and install first"; exit 1; }
	@echo "Booting the disk the installer wrote, as the only disk..."
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		-drive "file=$(INSTALL_TARGET_IMG),if=none,id=tgt,format=raw" \
		-device nvme,drive=tgt,serial=NONOS-TARGET \
		$(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_TPM) \
		-serial mon:stdio -vga none -display $(QEMU_DISPLAY) -no-reboot

# The DMA-protection boot. Every other lane starts QEMU with no remapping
# hardware, so the kernel finds neither a DMAR unit nor an IVRS table and,
# in an image that carries nonos-dma-unconfined-posture, boots with its
# devices unconfined and says so on its own line:
#
#     [IOMMU] posture=dma-unconfined reason=no-remapping-hardware-described profile=Standard built=1; ...
#
# A hardened image refuses every bus-master claim there instead. Either way
# the VT-d bring-up compiled into every image does not run on those lanes.
# This lane presents an intel-iommu so it does, and every device is confined. TCG rather than hvf: the hypervisor
# framework does not emulate VT-d, so this boots slowly on purpose. It is a
# proof lane, not an iteration lane.
nonos-mk-run-iommu-serial-log: nonos-mk-desktop-gui-prod $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW)
	@$(MAKE) --no-print-directory nonos-mk-esp
	@mkdir -p $(dir $(QEMU_IOMMU_SERIAL_LOG))
	@echo "Booting NONOS with an IOMMU in QEMU (TCG, slow)..."
	@echo "  Serial log: $(QEMU_IOMMU_SERIAL_LOG)"
	@$(QEMU) -m $(QEMU_MEM) -cpu max -smp $(QEMU_SMP) \
		-machine q35,kernel-irqchip=split \
		-device intel-iommu,$(QEMU_IOMMU_OPTS) \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(call iommu_virtio_args,$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_RNG)) $(QEMU_USB) \
		-serial "file:$(QEMU_IOMMU_SERIAL_LOG)" -display none -no-reboot

# The machine matrix. The shipping images (single CPU, and the same tree with
# nonos-smp) are packed into their own ESP copies on demand, one per profile
# the requested cells ask for, so a single-CPU cell never pays for the
# multiprocessor build. scripts/boot_matrix.py then boots each cell of
# scripts/bootmatrix/cells.py BOOT_MATRIX_REPEAT times: q35
# and i440fx, one to eight CPUs, with no IOMMU, an intel-iommu or an
# amd-iommu, a kill during store traffic followed by a reboot of the same
# disk, and the store on a USB stick with 512 and with 4096-byte blocks. A cell fails on any boot that misses readiness, reports a fault, brings
# up fewer CPUs than it was given, prints an [IOMMU] posture line other than
# the one its IOMMU calls for, says DMA is unrestricted or takes the no-IOMMU
# posture with an intel-iommu present, or runs without a unit in service and
# does not say posture=dma-unconfined (scripts/bootmatrix/iommu.py).
BOOT_MATRIX_DIR ?= $(TARGET_DIR)/boot-matrix
BOOT_MATRIX_REPEAT ?= 5
BOOT_MATRIX_TIMEOUT ?= 300
BOOT_MATRIX_CELLS ?=
# Each matrix ESP is packed with the loader policy its profile names
# (scripts/bootmatrix/loader.py), stamped with that policy and the digest of
# its loader, and the loader build output is deleted after it, so no other
# ESP packs a loader built for another policy; boot_matrix.py refuses an ESP
# whose stamp does not match. $(1) is the profile, $(2) the kernel build.
matrix_policy = $(shell $(NONOS_PYTHON) scripts/boot_matrix.py --policy $(1))
define nonos_matrix_esp
	@$(MAKE) --no-print-directory $(2)
	@$(MAKE) --no-print-directory BOOTLOADER_POLICY=$(call matrix_policy,$(1)) nonos-mk-esp
	@rm -rf $(BOOT_MATRIX_DIR)/esp-$(1) && mkdir -p $(BOOT_MATRIX_DIR) && cp -R $(ESP_DIR) $(BOOT_MATRIX_DIR)/esp-$(1)
	@$(NONOS_PYTHON) scripts/boot_matrix.py --stamp $(1)=$(BOOT_MATRIX_DIR)/esp-$(1)
	@rm -f $(NONOS_BOOT_EFI)
endef

nonos-mk-boot-matrix-esp-up:
	$(call nonos_matrix_esp,up,nonos-mk-desktop-gui-prod)

nonos-mk-boot-matrix-esp-smp:
	$(call nonos_matrix_esp,smp,nonos-mk-smp-prod)

# The device cells with a NIC (scripts/bootmatrix/devices.py): the desktop with
# the wired drivers QEMU models, so each card must take a lease through itself.
# Its loader is dev-qemu, which turns the network on for an emulator before
# setup has been through; the up and smp loaders keep it off.
nonos-mk-boot-matrix-esp-eth:
	$(call nonos_matrix_esp,eth,nonos-mk-ethernet-prod)

# The USB stick cells: the multiprocessor desktop with the boot-matrix disk
# probe, which reads one store sector from the disk the block layer chose,
# the stick, since a boot served from the loader's copy never asks the disk
# (src/hardware/block_device/probe.rs). Programs write to the serial console,
# so a stick request that waits is told by its drivers. The one rule that
# names the probe (scripts/check_proof_features.py); the kernel refuses it in
# a release, and make image by name.
nonos-mk-boot-matrix-kernel-usb: $(DESKTOP_GUI_CAPSULE_ARTIFACTS) \
		nonos-mk-verify-desktop-gui-capsules \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,microkernel-desktop-gui + nonos-smp + disk probe,microkernel-desktop-gui$(_boot_comma)nonos-smp$(_boot_comma)capsule-serial-debug$(_boot_comma)nonos-matrix-usb-probe)

nonos-mk-boot-matrix-esp-usb:
	$(call nonos_matrix_esp,usb,nonos-mk-boot-matrix-kernel-usb)

nonos-mk-boot-matrix: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW)
	@profiles="$$($(NONOS_PYTHON) scripts/boot_matrix.py --profiles $(BOOT_MATRIX_CELLS))"; \
	esps=""; \
	for p in $$profiles; do \
		$(MAKE) --no-print-directory nonos-mk-boot-matrix-esp-$$p; \
		esps="$$esps --esp $$p=$(BOOT_MATRIX_DIR)/esp-$$p"; \
	done; \
	$(NONOS_PYTHON) scripts/boot_matrix.py $$esps \
		--qemu "$(QEMU)" --ovmf "$(OVMF)" --ovmf-vars "$(QEMU_OVMF_VARS_RW)" --blk-img "$(QEMU_BLK_IMG)" \
		--extra "$(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG)" \
		--repeat $(BOOT_MATRIX_REPEAT) --timeout $(BOOT_MATRIX_TIMEOUT) --out $(BOOT_MATRIX_DIR) $(BOOT_MATRIX_CELLS)
