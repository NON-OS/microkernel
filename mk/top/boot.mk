# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Booting under QEMU by the older names and the installer lanes, writing a
# sealed image to a disk, and what a machine needs before its first build.

# The installer lane: the sealed stick beside a blank NVMe disk, then that disk
# alone, which proves the machine boots from what the installer wrote.
## Boot: the sealed stick beside a blank NVMe disk, to try the installer
boot-install:
	@$(SAY_WORD); $(MAKE) --no-print-directory boot NONOS_WORD=$@ QEMU_ARGS="--install-target $(QEMU_ARGS)"

## Boot: the disk the installer wrote, alone
boot-installed:
	@$(SAY_WORD); $(MAKE) --no-print-directory boot NONOS_WORD=$@ QEMU_ARGS="--installed $(QEMU_ARGS)"

# The names these had before boot existed.
## Boot: the sealed image under QEMU with no TPM, by its older name
qemu:
	@$(BOOT_HW_CHECK); $(NIX) run .#qemu -- $(if $(PROFILE),--profile $(PROFILE)) $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

## Boot: the older name of boot
qemu-tpm:
	$(MAKE) --no-print-directory qemu QEMU_ARGS="--tpm $(QEMU_ARGS)"

## Boot: the older name of boot-install
qemu-install:
	$(MAKE) --no-print-directory qemu QEMU_ARGS="--tpm --install-target $(QEMU_ARGS)"

## Boot: the older name of boot-installed
qemu-installed:
	$(MAKE) --no-print-directory qemu QEMU_ARGS="--tpm --installed $(QEMU_ARGS)"

# Writing a disk is the one step that touches the machine, so it asks for the
# disk twice. macOS names the raw device rdiskN and unmounts the disk first.
# The image make run starts, unless USB_IMG names a file: an image of your own is
# packed into one file first (nonos-mk-own-usb-img), as the menu does.
## Tools: write the image make run starts to DISK=..., asking twice (FOR= as make run, USB_IMG= a file of your own)
usb:
	@img=$$(FOR=$(call QUOTED,$(FOR)) PROFILE=$(call QUOTED,$(PROFILE)) USB_IMG=$(call QUOTED,$(USB_IMG)) $(WORDS) usb) || exit 2; \
	test -n "$(DISK)" || { echo "Image: $$img. Write it with: make usb DISK=/dev/..."; exit 1; }; \
	test -b "$(DISK)" || test -c "$(DISK)" || { echo "$(DISK) is no disk of this machine (WSL2 and containers see no USB disk)"; exit 1; }; \
	if [ -z "$(USB_IMG)" ] && [ "$$img" = target/nonos.img ]; then $(MAKE) --no-print-directory nonos-mk-own-usb-img || exit 2; fi; \
	echo "About to OVERWRITE $(DISK) with $$img. Everything on it is destroyed."; \
	printf "Type the disk path again to confirm: "; read -r confirm; \
	if [ "$$confirm" != "$(DISK)" ]; then echo "Mismatch; not writing."; exit 1; fi; \
	if [ "$$(uname -s)" = Darwin ]; then \
		diskutil unmountDisk "$(DISK)" && \
		sudo dd if="$$img" of="$$(echo $(DISK) | sed 's#/dev/disk#/dev/rdisk#')" bs=4m && sync && \
		diskutil eject "$(DISK)"; \
	else \
		sudo dd if="$$img" of="$(DISK)" bs=4M status=progress conv=fsync; \
	fi

## Tools: which targets this machine can run, and what is missing for the others (FOR=usb for one of them, JSON=1)
doctor:
	@$(HOST_PY) tools/nonos-doctor $(if $(JSON),--json) $(FOR)
