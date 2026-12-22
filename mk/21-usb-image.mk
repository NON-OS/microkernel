# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# Produce a real, flashable GPT disk image with a FAT32 EFI System Partition.
# Use it on real hardware or as a raw disk under QEMU.
# The stick is laid out as an installed disk is: the store at LBA 256, below
# the 120 MiB the kernel reads a store from, and the ESP from 128 MiB. The kernel
# asks a USB disk first and keeps the one that carries a store, so a live
# session runs its Linux tree and apps from the stick and keeps its state
# there. mk/40-boot-disk.mk adds the store entries as prerequisites.
USB_ESP_MIB := 128
USB_IMAGE_CLOCK := TZ=UTC SOURCE_DATE_EPOCH=1767225600
nonos-mk-usb-img: nonos-mk-esp
	@echo "Building GPT/FAT32 USB image $(USB_IMG) ($(USB_IMG_MB) MiB)..."
	@dd if=/dev/zero of=$(USB_IMG) bs=1048576 count=$(USB_IMG_MB) status=none 2>/dev/null \
		|| dd if=/dev/zero of=$(USB_IMG) bs=1048576 count=$(USB_IMG_MB) 2>/dev/null
	@sgdisk -Z $(USB_IMG) >/dev/null 2>&1 || true
	@# The GUIDs follow the ESP contents. The FAT serial and dates are fixed.
	@sgdisk $$(cd tools && $(NONOS_PYTHON) -m nonos_seal.gpt_ids $(abspath $(ESP_DIR)) $$(($(USB_ESP_MIB) * 2048)) NONOS-ESP) \
		$(USB_IMG) >/dev/null
	@find $(ESP_DIR) -exec env TZ=UTC touch -h -t 202601010000.00 {} +
	@$(USB_IMAGE_CLOCK) mformat -i $(USB_IMG)@@$(USB_ESP_MIB)M -N 4e4f4e4f -F ::
	@$(USB_IMAGE_CLOCK) $(NONOS_PYTHON) tools/nonos-fat-fill --image $(USB_IMG)@@$(USB_ESP_MIB)M --to ::/EFI $(ESP_DIR)/EFI
	@$(USB_IMAGE_CLOCK) mcopy -i $(USB_IMG)@@$(USB_ESP_MIB)M -m $(ESP_DIR)/startup.nsh ::/
	@$(NONOS_PYTHON) tools/nonos-store-pack --image $(USB_IMG) --lba 256 $(NONOS_STORE_ENTRIES)
	@echo "USB image ready at $(USB_IMG)"
	@echo "  Validate as a real disk:  make nonos-mk-usb-run"
	@echo "  Flash (macOS): sudo dd if=$(USB_IMG) of=/dev/rdiskN bs=4m && sync"
	@echo "  Flash (Linux): sudo dd if=$(USB_IMG) of=/dev/sdX  bs=4M oflag=direct && sync"
