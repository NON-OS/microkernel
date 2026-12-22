# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Booting under QEMU by the older names and the installer lanes, writing a
# sealed image to a disk, and what a machine needs before its first build.

# The installer lane: the sealed stick beside a blank NVMe disk, then that disk
# alone, which proves the machine boots from what the installer wrote.
## Boot: the sealed stick beside a blank NVMe disk, to try the installer
boot-install:
	$(MAKE) --no-print-directory boot QEMU_ARGS="--install-target $(QEMU_ARGS)"

## Boot: the disk the installer wrote, alone
boot-installed:
	$(MAKE) --no-print-directory boot QEMU_ARGS="--installed $(QEMU_ARGS)"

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
USB_IMG = $(firstword $(wildcard target/release/$(if $(PROFILE),$(PROFILE),*)/nonos.img))
## Tools: write the sealed image to DISK=..., asking twice
usb:
	@test -n "$(USB_IMG)" || { echo "no sealed image: make seal"; exit 1; }
	@test -n "$(DISK)" || { echo "Image: $(USB_IMG). Write it with: make usb DISK=/dev/..."; exit 0; }
	@echo "About to OVERWRITE $(DISK) with $(USB_IMG). Everything on it is destroyed."
	@printf "Type the disk path again to confirm: "; read confirm; \
	if [ "$$confirm" != "$(DISK)" ]; then echo "Mismatch; not writing."; exit 1; fi; \
	if [ "$$(uname -s)" = Darwin ]; then \
		diskutil unmountDisk "$(DISK)" && \
		sudo dd if="$(USB_IMG)" of="$$(echo $(DISK) | sed 's#/dev/disk#/dev/rdisk#')" bs=4m && sync && \
		diskutil eject "$(DISK)"; \
	else \
		sudo dd if="$(USB_IMG)" of="$(DISK)" bs=4M status=progress conv=fsync; \
	fi

## Tools: what this machine needs: Nix, KVM, free disk, cores and ports
doctor:
	@command -v $(NIX) >/dev/null || { \
		echo "Install Nix (https://nixos.org/download), then run make again."; exit 1; }
	@$(NIX) --extra-experimental-features "nix-command flakes" flake metadata . >/dev/null && \
		echo "ok    nix, with flakes" || { \
		echo "Turn on flakes: add 'experimental-features = nix-command flakes' to ~/.config/nix/nix.conf"; exit 1; }
	@if [ -w /dev/kvm ] || [ "$$(uname -s)-$$(uname -m)" = Darwin-x86_64 ]; then echo "ok    hardware virtualization for QEMU"; \
		elif [ "$$(uname -s)-$$(uname -m)" = Darwin-arm64 ]; then \
		echo "note  Apple silicon: its hypervisor runs only arm64 guests, and NONOS is x86_64, so QEMU"; \
		echo "      emulates the CPU. Boots use up to 8 cores on their own threads; a small Qwen tier"; \
		echo "      (MODEL=small) is the one to try here. Full speed needs an x86_64 machine with KVM."; \
		else echo "note  no hardware virtualization for an x86_64 guest (no writable /dev/kvm): QEMU emulates the CPU"; fi
	@if command -v python3 >/dev/null; then python3 tools/nonos-doctor; else echo "note  no python3 here: the disk, core and port checks need it"; fi
	@echo "This machine can build NONOS: make"
