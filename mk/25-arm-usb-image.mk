# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The stick of mk/21-usb-image.mk for aarch64: the ESP of the arm desktop and
# the store below it. The store is built first, as nonos-mk-arm-serial-log
# builds it, and -o keeps the make that lays the stick from packing the x86_64
# ESP over it. Boot it with the usb lane (tools/nonos_qemu/arm_usb.py).
ARM_USB_IMG := $(TARGET_DIR)/nonos-aarch64.img
.PHONY: nonos-mk-arm-usb-img
nonos-mk-arm-usb-img:
	@$(MAKE) --no-print-directory NONOS_USER_TARGET=aarch64-nonos-user \
		QEMU_BLK_IMG=$(ARM_BLK_IMG) $(ARM_BLK_IMG).store.stamp
	@$(MAKE) --no-print-directory nonos-mk-arm-gui-esp
	@echo 'fs0:\EFI\Boot\BOOTAA64.EFI' > $(ARM_ESP_DIR)/startup.nsh
	@$(MAKE) --no-print-directory -o nonos-mk-esp NONOS_USER_TARGET=aarch64-nonos-user \
		ESP_DIR=$(ARM_ESP_DIR) USB_IMG=$(ARM_USB_IMG) nonos-mk-usb-img
