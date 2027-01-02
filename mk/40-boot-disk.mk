# Booting under QEMU, the disk and its lanes: the kernel and ESP built in
# order for a boot, the opt-in device lanes, and the store of the QEMU disk.

.PHONY: nonos-mk-boot-matrix nonos-mk-boot-matrix-esp-eth nonos-mk-boot-matrix-esp-smp nonos-mk-boot-matrix-esp-up nonos-mk-boot-matrix-esp-usb nonos-mk-boot-matrix-kernel-usb nonos-mk-check-caps nonos-mk-debug nonos-mk-plan-a-runtime nonos-mk-run nonos-mk-run-input-probe-inject-serial-log nonos-mk-run-iommu-serial-log nonos-mk-run-nat nonos-mk-run-net nonos-mk-run-serial nonos-mk-run-serial-log nonos-mk-run-serial-log-boot nonos-mk-run-serial-log-image nonos-mk-run-serial-nat nonos-mk-run-serial-net nonos-mk-run-smp-serial-log nonos-mk-scan nonos-mk-static nonos-mk-swtpm-start nonos-mk-swtpm-stop nonos-mk-verify nonos-mk-verify-fast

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

# The sample media, so Videos and Music have something to play on a fresh
# image: a test pattern and two tones that tools/nonos-sample-media makes from
# nothing (no download, no third-party material; the licence of the tree).
# They count against the store bound like every other entry (store_fit.py).
NONOS_SAMPLE_MEDIA := $(TARGET_DIR)/sample-media
NONOS_SAMPLE_MEDIA_FILES := $(NONOS_SAMPLE_MEDIA)/test-pattern.avi \
	$(NONOS_SAMPLE_MEDIA)/a440.wav $(NONOS_SAMPLE_MEDIA)/c-major-scale.wav
NONOS_STORE_MEDIA_ENTRIES := \
		--entry /Movies/test-pattern.avi=$(NONOS_SAMPLE_MEDIA)/test-pattern.avi \
		--entry /home/nonos/music/a440.wav=$(NONOS_SAMPLE_MEDIA)/a440.wav \
		--entry /home/nonos/music/c-major-scale.wav=$(NONOS_SAMPLE_MEDIA)/c-major-scale.wav
$(NONOS_SAMPLE_MEDIA_FILES) &: tools/nonos-sample-media
	@$(NONOS_PYTHON) tools/nonos-sample-media pack $(NONOS_SAMPLE_MEDIA)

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
		--entry /usr/lib/python314.zip=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python314.zip \
		--entry /usr/lib/python3.14/os.py=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python3.14/os.py \
		--entry /usr/lib/python3.14/lib-dynload/README=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python3.14/lib-dynload/README \
		--entry /usr/lib/python3.14/build-details.json=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python3.14/build-details.json \
		--entry /usr/lib/python3.14/nopkg/pip/__init__.py=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python3.14/nopkg/pip/__init__.py \
		--entry /usr/lib/python3.14/nopkg/pip/__main__.py=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python3.14/nopkg/pip/__main__.py \
		--entry /usr/lib/python3.14/site-packages/pip.pth=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/python3.14/site-packages/pip.pth \
		--entry /usr/pip.conf=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/pip.conf

# nonos_regrtest.py, which unpacks the test suite of CPython under /tmp and
# runs it a module at a time (userland/nonos_cpython). The zip of the suite
# rides the packages drive (tools/nonos_dev_drive.py): some 8 MB more would
# put a development store past its cap. The seal packs these only when
# nonos.toml [store] asks for cpython_tests, and the QEMU disk only with
# NONOS_CPYTHON_TESTS=1.
NONOS_STORE_CPYTHON_TEST_ENTRIES := \
		--entry /usr/lib/nonos_regrtest.py=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/nonos_regrtest.py \
		--entry /usr/lib/python3.14/site-packages/nonos-regrtest.pth=target/upstream-cpython$(NONOS_UPSTREAM_SUFFIX)/lib/nonos-regrtest.pth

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
	tools/nonos-store-pack $(NONOS_WALLPAPER_COLLECTION) $(NONOS_SAMPLE_MEDIA_FILES)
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
