# Booting under QEMU, the boot-test harnesses: one capsule or path each,
# booted and judged from its serial lines, and the Plan A runtime boot.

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
