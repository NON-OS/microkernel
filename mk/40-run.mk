# Booting the image under QEMU (GUI, headless, serial, GDB, TPM), plus the
# static and verification gates that run over the built kernel.

.PHONY: nonos-mk-boot-matrix nonos-mk-boot-matrix-esp-eth nonos-mk-boot-matrix-esp-smp nonos-mk-boot-matrix-esp-up nonos-mk-check-caps nonos-mk-debug nonos-mk-plan-a-runtime nonos-mk-run nonos-mk-run-input-probe-inject-serial-log nonos-mk-run-iommu-serial-log nonos-mk-run-nat nonos-mk-run-net nonos-mk-run-serial nonos-mk-run-serial-log nonos-mk-run-serial-log-boot nonos-mk-run-serial-log-image nonos-mk-run-serial-nat nonos-mk-run-serial-net nonos-mk-run-smp-serial-log nonos-mk-scan nonos-mk-static nonos-mk-swtpm-start nonos-mk-swtpm-stop nonos-mk-verify nonos-mk-verify-fast

# Build a kernel profile, then pack the ESP from it.
#
# The two steps must never be sibling prerequisites of a boot target, and never
# two goals on one command line. MAKEFLAGS carries -j unconditionally
# (mk/00-config.mk), so in either shape make is free to start the pack chain
# while the kernel is still compiling, and the ESP ships the link before this
# one. The boot then reports the previous build behaviour and the reader
# attributes it to the tree in front of them, which is worse than a failure
# because it passes. Two sub-makes is the only construction that orders them,
# and nonos-mk-esp checks the result.
define nonos_kernel_and_esp
	@$(MAKE) --no-print-directory $(1)
	@$(MAKE) --no-print-directory nonos-mk-esp
endef

# QEMU

# Device lanes, opt-in, to boot one driver under QEMU: QEMU_LANES names them,
# as in `make QEMU_LANES="nic=e1000e emmc" nonos-mk-run-serial-log`, and
# nonos-mk-run, nonos-mk-run-serial and nonos-mk-run-serial-log add them.
# tools/nonos_qemu/lane_disks.py and lane_devices.py hold the lanes, so make and
# `nix run .#qemu -- --lane` boot the same machine. A nic= lane takes the
# virtio the place of NIC, vmware-svga the virtio those of GPU, and tpm-tis tpm-crb
# (nonos-mk-run TPM). A new lane is a line there, not here.
QEMU_LANES ?=
QEMU_LANE_DIR := $(TARGET_DIR)/lanes
nonos_lanes = $(NONOS_PYTHON) tools/nonos-qemu-lanes $(1) --dir "$(QEMU_LANE_DIR)" \
	--audio $(QEMU_AUDIODEV) $(QEMU_LANES)
ifneq ($(strip $(QEMU_LANES)),)
QEMU_LANE_ARGS := $(shell $(call nonos_lanes,args))
QEMU_LANE_NIC := $(shell $(call nonos_lanes,nic))
QEMU_LANE_TPM := $(shell $(call nonos_lanes,tpm))
QEMU_LANE_GPU := $(shell $(call nonos_lanes,gpu))
QEMU_LANE_IMAGES := nonos-mk-lane-images
ifneq ($(QEMU_LANE_NIC),)
QEMU_NET := $(subst virtio-net-pci,$(QEMU_LANE_NIC),$(QEMU_NET))
QEMU_NET_DESC := $(subst virtio-net,$(QEMU_LANE_NIC),$(QEMU_NET_DESC))
endif
ifneq ($(QEMU_LANE_TPM),)
QEMU_TPM := $(subst tpm-crb,$(QEMU_LANE_TPM),$(QEMU_TPM))
endif
ifneq ($(QEMU_LANE_GPU),)
QEMU_GPU := -device $(QEMU_LANE_GPU)
endif
endif

# A lane named wrong fails here, before a boot without it.
.PHONY: nonos-mk-lane-images
nonos-mk-lane-images:
	@$(call nonos_lanes,images)
	@echo "  Lanes: $(QEMU_LANES)"

$(QEMU_BLK_IMG):
	@mkdir -p $(dir $@)
	@truncate -s 128M $@

# The capsule package store lives at LBA 0 of the virtio-blk image instead of
# being baked into the kernel with include_bytes!. The image itself is an
# order-only prerequisite: its rule has no prerequisites, so a normal dep would
# re-pack on every mtime bump while still not ordering creation before packing.
QEMU_BLK_STORE_STAMP := $(QEMU_BLK_IMG).store.stamp

# The image carries no sample films: they were taken out of the tree. The
# the media group of the store stays, empty, so the seal and make declare the same
# store (tools/nix/store.json).
NONOS_STORE_MEDIA_ENTRIES :=

# LINUX_GUEST_STORE_* are empty unless NONOS_LINUX_GUESTS=1 (userland/linux_guests/Guests.mk).
# The demo capsules the desktop offers from the store. Grouped so the
# Linux-guest test image, which packs its own large signed set, can leave
# them out and stay inside the vfs load budget (Guests.mk empties this).
NONOS_STORE_DEMO_ENTRIES := \
		--entry /capsules/std_proof.elf=$(std-proof_BIN) \
		--entry /capsules/std_proof.nonos_id_cert.bin=$(std-proof_CERT) \
		--entry /capsules/std_proof.manifest.bin=$(std-proof_MANIFEST) \
		--entry /capsules/std_proof.zk_trailer.bin=$(std-proof_ATTESTATION) \
		--entry /capsules/gui_demo.elf=$(gui_demo_BIN) \
		--entry /capsules/gui_demo.nonos_id_cert.bin=$(gui_demo_CERT) \
		--entry /capsules/gui_demo.manifest.bin=$(gui_demo_MANIFEST) \
		--entry /capsules/gui_demo.zk_trailer.bin=$(gui_demo_ATTESTATION) \
		--entry /capsules/game_2048.elf=$(game_2048_BIN) \
		--entry /capsules/game_2048.nonos_id_cert.bin=$(game_2048_CERT) \
		--entry /capsules/game_2048.manifest.bin=$(game_2048_MANIFEST) \
		--entry /capsules/game_2048.zk_trailer.bin=$(game_2048_ATTESTATION) \
		--entry /capsules/egui_proof.elf=$(egui_proof_BIN) \
		--entry /capsules/egui_proof.nonos_id_cert.bin=$(egui_proof_CERT) \
		--entry /capsules/egui_proof.manifest.bin=$(egui_proof_MANIFEST) \
		--entry /capsules/egui_proof.zk_trailer.bin=$(egui_proof_ATTESTATION)

# The development tests' files (tools/nonos_seal/media.py takes this group for
# a development image alone): the wallet vectors, the attack suite, and echo
# and /bin/sh (which libc-test spawn and popen tests start), each as the
# ELF, certificate, manifest and trailer every capsule group ships.
NONOS_STORE_DEV_ENTRIES := \
		--entry /capsules/shield_vectors.elf=$(shield-vectors_BIN) \
		--entry /capsules/shield_vectors.nonos_id_cert.bin=$(shield-vectors_CERT) \
		--entry /capsules/shield_vectors.manifest.bin=$(shield-vectors_MANIFEST) \
		--entry /capsules/shield_vectors.zk_trailer.bin=$(shield-vectors_ATTESTATION) \
		--entry /capsules/attack.elf=$(attack_BIN) \
		--entry /capsules/attack.nonos_id_cert.bin=$(attack_CERT) \
		--entry /capsules/attack.manifest.bin=$(attack_MANIFEST) \
		--entry /capsules/attack.zk_trailer.bin=$(attack_ATTESTATION) \
		--entry /capsules/echo.elf=$(echo_BIN) \
		--entry /capsules/echo.nonos_id_cert.bin=$(echo_CERT) \
		--entry /capsules/echo.manifest.bin=$(echo_MANIFEST) \
		--entry /capsules/echo.zk_trailer.bin=$(echo_ATTESTATION) \
		--entry /bin/sh.elf=$(sh_BIN) \
		--entry /bin/sh.nonos_id_cert.bin=$(sh_CERT) \
		--entry /bin/sh.manifest.bin=$(sh_MANIFEST) \
		--entry /bin/sh.zk_trailer.bin=$(sh_ATTESTATION)

# CPython standard library and the files getpath looks for under its /usr
# prefix (userland/capsule_cpython), from the build beside the interpreter,
# and pip offline: the .pth putting the wheel of pip on the path from the packages
# drive (/pkg/python/wheels; the wheel is not in the store), the pip of nopkg,
# which says so when no drive is mounted, and the pip.conf keeping pip to
# that wheelhouse.
NONOS_STORE_DEMO_ENTRIES += \
		--entry /usr/lib/python314.zip=target/upstream-cpython/lib/python314.zip \
		--entry /usr/lib/python3.14/os.py=target/upstream-cpython/lib/python3.14/os.py \
		--entry /usr/lib/python3.14/lib-dynload/README=target/upstream-cpython/lib/python3.14/lib-dynload/README \
		--entry /usr/lib/python3.14/build-details.json=target/upstream-cpython/lib/python3.14/build-details.json \
		--entry /usr/lib/python3.14/nopkg/pip/__init__.py=target/upstream-cpython/lib/python3.14/nopkg/pip/__init__.py \
		--entry /usr/lib/python3.14/nopkg/pip/__main__.py=target/upstream-cpython/lib/python3.14/nopkg/pip/__main__.py \
		--entry /usr/lib/python3.14/site-packages/pip.pth=target/upstream-cpython/lib/python3.14/site-packages/pip.pth \
		--entry /usr/pip.conf=target/upstream-cpython/pip.conf

# The test suite of CPython, one zip, and nonos_regrtest.py, which unpacks it under
# /tmp and runs it a module at a time (userland/nonos_cpython). Some 10 MiB
# the desktop has no use for: the seal packs it only when nonos.toml [store]
# asks for cpython_tests, and the QEMU disk only with NONOS_CPYTHON_TESTS=1.
NONOS_STORE_CPYTHON_TEST_ENTRIES := \
		--entry /usr/lib/python314-tests.zip=target/upstream-cpython/lib/python314-tests.zip \
		--entry /usr/lib/nonos_regrtest.py=target/upstream-cpython/lib/nonos_regrtest.py \
		--entry /usr/lib/python3.14/site-packages/nonos-regrtest.pth=target/upstream-cpython/lib/nonos-regrtest.pth

# The upstream std test suite (userland/capsule_std_tests), which spawn_proof
# starts when the store carries it: the seal of a development image packs it only
# when nonos.toml [store] asks for std_tests, and the QEMU disk only with
# NONOS_STD_TESTS=1. userland/capsule_std_tests/run.sh builds and boots it.
NONOS_STORE_STD_TEST_ENTRIES := \
		--entry /capsules/std_tests.elf=$(std-tests_BIN) \
		--entry /capsules/std_tests.nonos_id_cert.bin=$(std-tests_CERT) \
		--entry /capsules/std_tests.manifest.bin=$(std-tests_MANIFEST) \
		--entry /capsules/std_tests.zk_trailer.bin=$(std-tests_ATTESTATION)

# The WebAssembly core spec tests (userland/capsule_wasm_spec), which
# spawn_proof starts when the store carries them, with the wasm they drive and
# the suite: the seal of a development image packs them only when nonos.toml
# [store] asks for wasm_spec, and the QEMU disk only with NONOS_WASM_SPEC=1.
# userland/capsule_wasm_spec/run.sh builds and boots it.
NONOS_STORE_WASM_SPEC_ENTRIES := \
		--entry /capsules/wasm_spec.elf=$(wasm-spec_BIN) \
		--entry /capsules/wasm_spec.nonos_id_cert.bin=$(wasm-spec_CERT) \
		--entry /capsules/wasm_spec.manifest.bin=$(wasm-spec_MANIFEST) \
		--entry /capsules/wasm_spec.zk_trailer.bin=$(wasm-spec_ATTESTATION) \
		--entry /capsules/wasm.elf=$(wasm_BIN) \
		--entry /capsules/wasm.nonos_id_cert.bin=$(wasm_CERT) \
		--entry /capsules/wasm.manifest.bin=$(wasm_MANIFEST) \
		--entry /capsules/wasm.zk_trailer.bin=$(wasm_ATTESTATION) \
		--entry /usr/share/wasm-spec/core.bundle=$(WASM_SPEC_BUNDLE)

# The wallpaper collection: every wallpaper, end to end, in
# nonos-data/wallpapers/catalog.txt order. vfs streams it from the disk and
# never loads it (nonos_disk_map STREAMED_PREFIX); the wallpaper catalog reads
# only the wallpapers kept at setup out of it, each held to its pinned SHA-256.
NONOS_WALLPAPER_COLLECTION := $(TARGET_DIR)/wallpapers/collection
NONOS_STORE_WALLPAPER_ENTRIES := --entry /Wallpapers/collection=$(NONOS_WALLPAPER_COLLECTION)
$(NONOS_WALLPAPER_COLLECTION): tools/nonos-wallpaper-pack nonos-data/wallpapers/catalog.txt \
		$(wildcard nonos-data/wallpapers/*.jpg)
	@$(NONOS_PYTHON) tools/nonos-wallpaper-pack pack $@

# Every store a NONOS disk carries, the QEMU disk and those of the stick: the demo
# capsules, the sample films, the Linux userland, and the test guests when
# NONOS_LINUX_GUESTS=1.
NONOS_STORE_DEPS := $(std-proof_ARTIFACTS) $(gui_demo_ARTIFACTS) $(game_2048_ARTIFACTS) \
	$(egui_proof_ARTIFACTS) $(LINUX_USERLAND_STORE_DEPS) $(LINUX_GUEST_STORE_DEPS) \
	tools/nonos-store-pack $(NONOS_WALLPAPER_COLLECTION)
NONOS_STORE_ENTRIES = $(NONOS_STORE_DEMO_ENTRIES) $(NONOS_STORE_MEDIA_ENTRIES) \
	$(if $(NONOS_CPYTHON_TESTS),$(NONOS_STORE_CPYTHON_TEST_ENTRIES)) \
	$(if $(NONOS_STD_TESTS),$(NONOS_STORE_STD_TEST_ENTRIES)) \
	$(if $(NONOS_WASM_SPEC),$(NONOS_STORE_WASM_SPEC_ENTRIES)) \
	$(NONOS_STORE_WALLPAPER_ENTRIES) $(LINUX_USERLAND_STORE_ENTRIES) $(LINUX_GUEST_STORE_ENTRIES)
$(QEMU_BLK_STORE_STAMP): $(NONOS_STORE_DEPS) | $(QEMU_BLK_IMG)
	@$(NONOS_PYTHON) tools/nonos-store-pack --image $(QEMU_BLK_IMG) --lba 256 $(NONOS_STORE_ENTRIES)
	@touch $@
# The stick packs the same store into its own image (mk/20-build.mk).
nonos-mk-usb-img: $(NONOS_STORE_DEPS)

# Declared in mk/20-build.mk; this only extends its prerequisites.
nonos-mk-run-from-config: $(QEMU_BLK_STORE_STAMP)

$(QEMU_OVMF_VARS_RW): $(OVMF_VARS)
	@mkdir -p $(dir $@)
	@[ -n "$(OVMF_VARS)" ] || { echo "::error::OVMF_VARS not found"; exit 1; }
	@cp "$(OVMF_VARS)" "$@"
	@# The firmware writes its variables here, and a copy out of the
	@# read-only nix store keeps the store's read-only mode.
	@chmod u+w "$@"

# The kernel link and the ESP come last, in that order, because everything
# before them can refresh capsule ELFs and trailers the kernel embeds and an
# ESP packed earlier ships a kernel one generation behind the tree. They sit
# in the recipe rather than the prerequisite list: a prerequisite list states
# no order, it only states a set.
nonos-mk-run: nonos-mk-swtpm-start $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW) $(QEMU_LANE_IMAGES)
	$(call nonos_kernel_and_esp,nonos-mk-zerostate)
	@echo "Booting NONOS in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  TPM: swtpm $(if $(QEMU_LANE_TPM),TIS,CRB)"
	@echo "  Quit: Ctrl+A then X"
	@rm -f "$(QEMU_QMP_SOCK)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_TPM) $(QEMU_AUDIO) \
		$(QEMU_LANE_ARGS) $(QEMU_QMP) \
		-serial mon:stdio -vga none -display $(QEMU_DISPLAY) -no-reboot

nonos-mk-run-net:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=hostfwd nonos-mk-run

nonos-mk-run-nat:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=nat nonos-mk-run

nonos-mk-swtpm-stop:
	@# Matched on this run's state directory. `pkill -f swtpm` ends every
	@# emulator on the machine, and the victim sees only its TPM disappear.
	@pkill -f "tpmstate dir=$(SWTPM_STATE)" 2>/dev/null || true

nonos-mk-swtpm-start: nonos-mk-swtpm-stop
	@command -v "$(SWTPM)" >/dev/null || { echo "swtpm not found: run make from the flake shell"; exit 1; }
	@rm -rf "$(SWTPM_STATE)"
	@mkdir -p "$(SWTPM_STATE)"
	@# Give the emulated part an endorsement key before the daemon takes the
	@# state directory. Without one every EK read answers TPM_RC_HANDLE, so the
	@# boot chain measures but never binds to a hardware identity, and the one
	@# path that matters most goes untested. Skipped rather than fatal when the
	@# tool is absent: measured boot still works, EK binding does not.
	@# --create-ek-cert is what makes swtpm_setup generate the key; the
	@# certificate it then tries to issue needs a local CA that a dev box has no
	@# reason to own, so that step is expected to fail and the key it already
	@# wrote is what matters. ReadPublic needs the key, not a certificate.
	@if command -v "$(SWTPM_SETUP)" >/dev/null; then \
		"$(SWTPM_SETUP)" --tpm2 --tpmstate "$(SWTPM_STATE)" \
			--create-ek-cert --overwrite --config /dev/null 2>&1 \
			| grep -q 'created RSA .* EK' \
			&& echo "  swtpm: endorsement key provisioned at 0x81010001" \
			|| echo "  swtpm: no endorsement key; EK binding will be skipped"; \
	else \
		echo "  swtpm_setup not found; EK binding will be skipped"; \
	fi
	@# swtpm_setup runs its own swtpm to author the state and normally tears it
	@# down, but the failing certificate step aborts it first and leaves that
	@# daemon holding the state lock. The real daemon below then cannot lock and
	@# the boot dies, so reap it by the pidfile only setup uses.
	@pkill -f 'swtpm_setup.pidfile' >/dev/null 2>&1 || true
	@while pgrep -f 'swtpm_setup.pidfile' >/dev/null 2>&1; do \
		sleep 0.1; \
	done
	@rm -f "$(SWTPM_STATE)/.lock"
	@$(SWTPM) socket --tpm2 --tpmstate dir="$(SWTPM_STATE)" --ctrl type=unixio,path="$(SWTPM_SOCK)" --flags startup-clear --daemon
	@while [ ! -S "$(SWTPM_SOCK)" ]; do sleep 0.1; done

nonos-mk-run-wizard: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@echo "Booting NONOS (first-boot setup; skipped once a boot kept its answers)..."
	@echo "  Network: $(QEMU_NET_DESC); quit: Ctrl+A then X"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) \
		-serial mon:stdio -vga none -no-reboot

nonos-mk-terminal-only-run: $(QEMU_OVMF_VARS_RW)
	$(call nonos_kernel_and_esp,nonos-mk-terminal-only-prod)
	@echo "Booting NONOS terminal-only in QEMU..."
	@echo "  Quit: Ctrl+A then X"
	@$(QEMU) -m 1G -cpu $(QEMU_CPU) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_GPU) $(QEMU_RNG) \
		-serial mon:stdio -no-reboot

nonos-mk-run-serial: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_LANE_IMAGES)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@echo "Booting NONOS serial console in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_LANE_ARGS) \
		-serial mon:stdio -display none -no-reboot

nonos-mk-run-serial-net:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=hostfwd nonos-mk-run-serial

nonos-mk-run-serial-nat:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=nat nonos-mk-run-serial

# What nonos-mk-run-serial-log boots, built and not booted: the selftest
# linux lane builds it first under its build bound (tools/nonos_selftest/
# linux_lane.py), so the bound of the boot is the boot alone.
nonos-mk-run-serial-log-image: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_LANE_IMAGES)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)

nonos-mk-run-serial-log: nonos-mk-run-serial-log-image
	@$(MAKE) --no-print-directory nonos-mk-run-serial-log-boot

# The boot alone, of the image the target above builds: no prerequisite and
# no make, so a harness that built the image first bounds only the boot.
# Re-entering the image rule here once rebuilt the loader and repacked the ESP
# inside that bound (mk/20-build.mk nonos-mk-esp).
nonos-mk-run-serial-log-boot:
	@mkdir -p $(dir $(QEMU_SERIAL_LOG))
	@echo "Booting NONOS serial console in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  Serial log: $(QEMU_SERIAL_LOG)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_LANE_ARGS) \
		-serial "file:$(QEMU_SERIAL_LOG)" -display none -no-reboot

nonos-mk-run-input-probe-inject-serial-log: nonos-mk-input-probe-inject-esp $(QEMU_BLK_IMG) $(QEMU_OVMF_VARS_RW)
	@mkdir -p $(dir $(QEMU_SERIAL_LOG))
	@echo "Booting NONOS input-probe inject serial console in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  Serial log: $(QEMU_SERIAL_LOG)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(NONOS_INPUT_PROBE_INJECT_ESP)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) \
		-serial "file:$(QEMU_SERIAL_LOG)" -display none -no-reboot

nonos-mk-debug:
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@echo "QEMU listening for GDB on :1234   (gdb -ex 'target remote :1234')"
	@$(QEMU) -m $(QEMU_MEM) -cpu $(QEMU_CPU) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_NET) $(QEMU_RNG) \
		-serial mon:stdio -vga std -s -S -no-reboot

.PHONY: nonos-mk-tamper nonos-mk-tamper-run nonos-mk-tamper-restore nonos-mk-tamper-status
nonos-mk-tamper:
	@nonos-utils/tamper_kernel.sh tamper $(ESP_DIR)/EFI/nonos/kernel.bin

nonos-mk-tamper-restore:
	@nonos-utils/tamper_kernel.sh restore $(ESP_DIR)/EFI/nonos/kernel.bin

nonos-mk-tamper-status:
	@nonos-utils/tamper_kernel.sh status $(ESP_DIR)/EFI/nonos/kernel.bin

nonos-mk-tamper-run:
	@echo "Booting current ESP as-is (no rebuild)..."
	@$(QEMU) -m $(QEMU_MEM) -cpu $(QEMU_CPU) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_NET) $(QEMU_RNG) \
		-serial mon:stdio -vga std -no-reboot

# Boot-test harnesses

nonos-mk-boot-ramfs:
	@./tests/boot/ramfs_round_trip.sh

nonos-mk-boot-hda-playback:
	@./tests/boot/hda_playback.sh

nonos-mk-boot-audio-player:
	@./tests/boot/audio_player_playback.sh

nonos-mk-boot-keyring:
	@./tests/boot/keyring_round_trip.sh

nonos-mk-boot-entropy:
	@./tests/boot/entropy_round_trip.sh

nonos-mk-boot-crypto-hash:
	@./tests/boot/crypto_hash_round_trip.sh

nonos-mk-boot-vfs:
	@./tests/boot/vfs_round_trip.sh

nonos-mk-boot-ps2-input:
	@./tests/boot/ps2_input_round_trip.sh

nonos-mk-boot-xhci:
	@./tests/boot/xhci_round_trip.sh

nonos-mk-boot-usb-hid:
	@./tests/boot/usb_hid_enum.sh

nonos-mk-boot-input-e2e-ps2:
	@./tests/boot/input_e2e_ps2.sh

nonos-mk-boot-input-e2e-xhci:
	@./tests/boot/input_e2e_xhci.sh

nonos-mk-boot-desktop-gui:
	@./tests/boot/desktop_gui_boot.sh

nonos-mk-boot-ntp:
	@./tests/boot/ntp_round_trip.sh

.PHONY: nonos-mk-boot-image-viewer
nonos-mk-boot-image-viewer:
	@./tests/boot/image_viewer_round_trip.sh; rc=$$?; \
		echo "Restoring GUI image_viewer capsule (undo smoketest artifact)..."; \
		$(MAKE) -B nonos-mk-image-viewer-sign >/dev/null 2>&1; \
		exit $$rc

.PHONY: nonos-mk-boot-video-player
nonos-mk-boot-video-player:
	@./tests/boot/video_player.sh; rc=$$?; \
		echo "Restoring GUI video_player capsule (undo smoketest artifact)..."; \
		$(MAKE) -B nonos-mk-video-player-sign >/dev/null 2>&1; \
		exit $$rc

.PHONY: nonos-mk-pack-install-test
nonos-mk-pack-install-test: $(NONOS_PACK_BIN)
	@./tests/boot/pack_install_boot.sh

.PHONY: nonos-mk-boot-terminal
nonos-mk-boot-terminal:
	@./tests/boot/terminal_round_trip.sh; rc=$$?; \
		echo "Restoring GUI terminal capsule (undo autorun-selftest artifact)..."; \
		$(MAKE) -B nonos-mk-terminal-sign >/dev/null 2>&1; \
		exit $$rc

# The kernel build and the ESP pack are sequential sub-makes, never sibling
# prerequisites: under -j the ESP chain wins the race on a clean tree, finds
# no kernel ELF, and the default rule builds the featureless microkernel-core
# image into the same output path. The ESP then boots a kernel whose capsule
# embeds are all empty stubs, and every spawn refuses with a cert EOF. Dev
# trees never see it because a feature kernel is already newer than the rule.
nonos-mk-plan-a-runtime: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@QEMU="$(QEMU)" OVMF="$(OVMF)" OVMF_VARS="$(OVMF_VARS)" \
		QEMU_OVMF_VARS_RW="$(QEMU_OVMF_VARS_RW)" QEMU_BLK_IMG="$(QEMU_BLK_IMG)" \
		ESP_DIR="$(ESP_DIR)" ./nonos-ci/plan-a-runtime.sh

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
nonos-mk-boot-matrix-esp-up:
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@rm -rf $(BOOT_MATRIX_DIR)/esp-up && mkdir -p $(BOOT_MATRIX_DIR) && cp -R $(ESP_DIR) $(BOOT_MATRIX_DIR)/esp-up

nonos-mk-boot-matrix-esp-smp:
	$(call nonos_kernel_and_esp,nonos-mk-smp-prod)
	@rm -rf $(BOOT_MATRIX_DIR)/esp-smp && mkdir -p $(BOOT_MATRIX_DIR) && cp -R $(ESP_DIR) $(BOOT_MATRIX_DIR)/esp-smp

# The device cells with a NIC (scripts/bootmatrix/devices.py): the desktop with
# the wired drivers QEMU models, so each card must take a lease through itself.
nonos-mk-boot-matrix-esp-eth:
	$(call nonos_kernel_and_esp,nonos-mk-ethernet-prod)
	@rm -rf $(BOOT_MATRIX_DIR)/esp-eth && mkdir -p $(BOOT_MATRIX_DIR) && cp -R $(ESP_DIR) $(BOOT_MATRIX_DIR)/esp-eth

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
