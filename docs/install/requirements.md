# Requirements

What a machine needs to boot NONOS 0.9.4 from a USB stick, and to install it on a disk.

| Need | What NONOS 0.9.4 asks for |
|---|---|
| [Processor](#processor-and-firmware) | x86_64, with NX and at least 36 bits of physical address |
| [Firmware](#processor-and-firmware) | UEFI; there is no legacy BIOS path |
| [Random source](#processor-and-firmware) | RDRAND or a TPM, or virtio-rng in a virtual machine |
| [Secure Boot and a TPM](#secure-boot-and-the-tpm) | neither, for Standard on a `standard` image; both, for Hardened |
| [IOMMU](#the-iommu) | VT-d or AMD-Vi, turned on in the firmware |
| [Memory](#memory) | what the loader holds by the handoff and what the services and the kernel heap take after it, counted from each image (1961 MiB for the test image); the loader refuses less on the screen; above that, the amount decides what runs |
| [USB stick](#usb-stick) | 2 GB or more |
| [Install disk](#a-disk-to-install-to) | NVMe or SATA, 2177 MiB or more, with 512-byte blocks; the whole disk |
| [Network](#network) | optional |

## Processor and firmware

- An x86_64 processor, with one core or many. NONOS starts every core the firmware enables, up to 256 ([constants.rs](../../src/arch/x86_64/gdt/constants.rs#L17 "MAX_CPUS")), and uses them all. The image carries one loader, `EFI/BOOT/BOOTX64.EFI`, and an x86_64 kernel ([esp.py](../../tools/nonos_seal/esp.py#L40 "place")).
- UEFI firmware. The stick is a GPT disk whose only boot path is its EFI system partition, the [ESP](../overview/glossary-dma-pool.md#esp). There is no legacy BIOS path: turn CSM, also called Legacy or compatibility support, off in the firmware settings.
- The NX bit, and at least 36 bits of physical address. The loader stops on a processor without them, and its reason reads `This CPU has no NX bit` or `This CPU addresses under 36 bits of physical memory` ([hardware.rs](../../nonos-bootloader/src/boot/security/hardware.rs#L27 "verify_hardware_requirements")).
- A hardware random source. Every boot entry needs one for the keys of the boot, and the menu lists `hardware RNG` as missing when none answers ([`nonos-bootloader/src/bootmenu/ready.rs:58`](../../nonos-bootloader/src/bootmenu/ready.rs#L58 "hardware_rng_available")). The advice of the loader itself is to turn on RDRAND or the TPM in the firmware, or to give a virtual machine a virtio-rng device ([`nonos-bootloader/src/display/boot/refusal/platform.rs:37`](../../nonos-bootloader/src/display/boot/refusal/platform.rs#L37 "remedy")).

## Secure Boot and the TPM

What the firmware must have on depends on the boot entry you pick and on how the image was built.

| Entry | Secure Boot | TPM 2.0 |
|---|---|---|
| Standard, Safe Mode, Recovery, Install | not needed | optional |
| Air-Gapped | not needed | needed, for the [rollback floor](../overview/glossary-peer-list.md#rollback-floor) |
| Hardened | on, with a platform key (PK) and a signature database (db) | needed |

Hardened and Air-Gapped also need an IOMMU in service, and stop without one whatever DMA protection says ([The IOMMU](#the-iommu)).

These are the floors of an image built with the `standard`, `qemu` or `core` [build profile](../overview/glossary-boot-root-record.md#build-profile). An image built `hardened` or `airgapped` uses the loader production policy: every entry then needs [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) and a [TPM](../overview/glossary-stark-proof.md#tpm), because the menu can raise the floor of the build and never lower it. The text menu lists that floor as `build floor` ([`nonos-bootloader/src/security/enforce/modes/mod.rs:19`](../../nonos-bootloader/src/security/enforce/modes/mod.rs#L19 "standard")), beside the Secure Boot and TPM state, before you choose.

Unless the NONOS db certificate is enrolled in your firmware, turn Secure Boot off and boot Standard. Firmware with Secure Boot on starts a loader only when its own db trusts the signature, and the [seal](../overview/glossary-rollback-index.md#seal) signs `BOOTX64.EFI` with the NONOS db key and no other ([`tools/nonos_seal/chain.py:100`](../../tools/nonos_seal/chain.py#L100 "secure_boot")). Without that key the loader is not signed for Secure Boot at all, and a `--release` seal of a `hardened` or `airgapped` image stops. With Secure Boot off the firmware starts any loader; [Boot chain and signatures](../security/boot-chain-and-signatures-capsules.md#secure-boot) says what still holds. A `hardened` or `airgapped` image cannot boot that way, because every entry on it needs Secure Boot. This release documents no procedure for the enrollment, and booting with Secure Boot on is not tested in this release.

A Standard boot runs without a TPM, with these things missing:

- No rollback floor. The text menu shows `rollback no counter`, the loader shows the rollback check as `not checked` and notes `Rollback protection is off`, and an older signed kernel would boot.
- No measured check of the loader. The kernel checks the loader file the loader handed over, on the word of the loader itself, and its log says `self-reported, not measured`.
- No key for an installed disk [data volume](../overview/glossary-claim-epoch.md#data-volume). The kernel derives that key from the TPM ([kernel_label.rs](../../src/security/tpm/machine_key/kernel_label.rs#L37 "derive_for_kernel")), and without one it leaves the volume closed.
- No remembered Wi-Fi networks. A remembered passphrase is sealed with ChaCha20-Poly1305 under a key the TPM derives ([file.rs](../../userland/nonos_wifi_client/src/saved/file.rs#L29 "seal_file")), and is never written in the clear. Without a TPM, remembering a network fails with `No TPM to seal the passphrase with` ([error.rs](../../userland/nonos_wifi_client/src/saved/error.rs#L44 "NoTpm")).

## The IOMMU

The IOMMU, which firmware calls VT-d on Intel and AMD-Vi or IOMMU on AMD, keeps each device to the memory its driver gave it. Turn it on in the firmware settings.

With no IOMMU in service every entry stops before any driver starts, on a screen titled `NONOS BOOT STOPPED` with the step `IOMMU`, and no key goes on from there: hold the power button to turn the machine off, then turn the IOMMU on in the firmware. On a machine that has none, the boot menu entry DMA protection switches the protection off; Standard, Safe Mode, Recovery and Install then start, while Hardened and Air-Gapped still stop. With the protection off, only one disk controller and one display controller are driven. Every other device that reads memory itself is refused: USB keyboards and mice, network and Wi-Fi cards, and sound. Without a PS/2 keyboard, setup then cannot be answered, so turning the IOMMU on is the way to use such a machine ([Platform coverage](../hardware/coverage-platform.md)).

## Memory

The loader hardware check names only NX and the physical address width, and this release sets no fixed figure for memory: the least memory an image starts in depends on the image, and is counted from it in one place ([kernel_fit.py](../../tools/nonos_dev_image/kernel_fit.py#L155 "least_memory")). By the handoff the loader holds the kernel file it read, the segments it loads beside that file, and a copy of the package store and one of the loader itself, both handed to the kernel ([install_source.rs](../../nonos-bootloader/src/entry/install_source.rs#L29 "install_source")), beside what the firmware keeps. After the handoff, the services the kernel starts, up to the desktop with a Terminal open, take 774 MiB, and the kernel heap an eighth of memory, at least 32 MiB and at most 256 MiB ([need.rs](../../nonos-bootloader/src/loader/room/need.rs#L28 "SYSTEM_MIB")). For the test image at b58f0897c9 that comes to 1961 MiB: a kernel file of 318 MiB, segments of 424 MiB, a store copy of 111 MiB, a loader of 15 MiB and 73 MiB for the firmware, then 774 MiB and a heap of 245 MiB. The figure of the test image is written in its stamp, `target/dev/test-image.json`, as `least_memory_mib` ([`tools/nonos_test_image/__init__.py:132`](../../tools/nonos_test_image/__init__.py#L132 "least_memory_mib")), and the row `acpi-small` and the rows of one core and no GPU boot on that much rounded up to 64 MiB (`--mem least`).

Before the handoff the loader sets the memory the firmware map leaves free against that need. With too little, it starts nothing: its screen is titled `This machine has too little memory`, the line below it reads `Too little memory: 1088 MiB here, 1961 MiB needed` with the figures of the machine, and the serial console says `[FATAL] too little memory` ([room.rs](../../nonos-bootloader/src/entry/room.rs#L30 "hold_or_stop")). The row `memory-short-refused` boots halfway between the kernel file and the least figure (`--mem short`) to see that. On less memory than the kernel file, the loader says `Kernel not read` ([kernel.rs](../../nonos-bootloader/src/display/boot/refusal/kernel.rs#L28 "Kernel not read")) and stops; the row `acpi-small-refused` boots on the kernel file size rounded down to 64 MiB (`--mem below-least`, from `kernel_mib` in the same stamp) to see that.

Above that figure, what memory decides is what runs:

- On a boot from the stick, the session data volume is held in RAM, and only when at least 256 MiB is free ([`src/fs/blockfs_volume/session.rs:39`](../../src/fs/blockfs_volume/session.rs#L39 "LEAST")) beyond what the kernel keeps for the system ([ram_room.rs](../../src/fs/cryptoblock/ram_room.rs#L23 "reserve")), which is the larger of 1 GiB and a quarter of memory. Below that, that boot has no data volume: the serial console says `[DATA] live boot:` with the memory free and `no volume in memory`, and a Qwen install stops with `Too little free memory to hold models on this live session` ([volume.rs](../../userland/market_proto/src/reason/volume.rs#L54 "WHY_NO_MEMORY")).
- The Qwen model step in setup offers only the tiers that fit this machine memory ([Local AI](../using/local-ai.md)).
- The QEMU boots give the virtual machine 8 GiB by default (`--mem 8G`), and the help of the boot tool says Qwen, Linux programs and a second window need more than 2G ([`tools/nonos_qemu/options.py:58`](../../tools/nonos_qemu/options.py#L58 "--mem")).

## USB stick

The sealed image `nonos.img` is 1,043,148,800 bytes, about 995 MiB:

| Part | Size |
|---|---|
| Partition table, [package store](../overview/glossary-linux-personality.md#store), [disk plan](../overview/glossary-claim-epoch.md#disk-plan) and ESP | 384 MiB ([media.py](../../tools/nonos_seal/media.py#L30 "USB_MB")) |
| The Qwen3 0.6B model file, laid past the ESP | 639,446,688 bytes ([pinned_qwen3.rs](../../userland/capsule_linux/src/linux/file/models/pinned_qwen3.rs#L33 "bytes")), rounded up to whole sectors |
| Room for the backup partition table | 1 MiB ([media.py](../../tools/nonos_seal/media.py#L39 "GPT_TAIL")) |

Use a stick of 2 GB or more. Writing the image erases everything on the stick.

## A disk to install to

- An NVMe disk or a SATA disk on an AHCI controller. Under QEMU, a virtio disk. A USB disk is never a target. An eMMC disk on an Intel SDHCI host, or a UFS disk, is listed too: the standard image carries `driver.sdhci0` and `driver.ufs0`. Both disks have been listed by the installer under QEMU only; no install onto either is recorded in this release ([storage coverage](../hardware/coverage-storage.md)).
- At least 2177 MiB, which a drive label calls 2.3 GB ([`userland/nonos_disk/src/layout/sizes.rs:39`](../../userland/nonos_disk/src/layout/sizes.rs#L39 "MIN_DISK_SECTORS")).
- 512-byte logical blocks. A disk with 4096-byte blocks is listed and refused ([describe.rs](../../userland/nonos_blk_client/src/disks/describe.rs#L50 "refusal")).
- Preferably, the firmware storage mode set to AHCI. With Intel RST in RAID mode the SATA driver still takes the controller, and with VMD on the kernel brings up the drives behind it, but that bring-up has not run on a machine with a VMD ([Intel VMD](../drivers/storage/vmd.md)). When an RST or VMD controller is on the bus and no disk shows, the installer says so; set the mode to AHCI then.
- The whole disk. The installer replaces everything on it, whatever it holds.

Which controllers and chips have drivers, and what has been seen working, is in the [hardware support matrix](../hardware/MATRIX.md).

## Network

A network is optional, and off until you turn it on. On a real machine [kernel setup](../boot/kernel-setup.md) starts with Network `Off`, so no network driver starts, wired or Wi-Fi, and the Network step of first-boot setup says `Kernel setup has Network off, so no network driver started.` To use one, highlight an entry in the boot menu, press `k`, and set Network to `Wired only` or `Wired and Wi-Fi`.

- Wi-Fi goes through the drivers [Wi-Fi drivers](../drivers/wifi/README.md) lists, each with its status: Intel iwlwifi, Realtek RTL8821CE, RTL8822CE and RTL8852BE, and MediaTek MT7921. On an Intel card the driver takes but cannot join on, the Wi-Fi row reads `This card is not supported; use Ethernet or USB tethering` ([iwlwifi](../drivers/wifi/iwlwifi.md)). NONOS 0.9.4 has no USB Wi-Fi driver.
- With the network on in kernel setup, a wired card with a driver in the image is used as soon as a cable is plugged in. On QEMU the e1000, e1000e, igb, RTL8139 and virtio-net drivers each get a DHCP lease; no wired card has a report from real hardware yet ([Ethernet drivers](../drivers/ethernet/README.md)).

## Reported on real hardware

These items were reported working on one machine: Wi-Fi on the Realtek RTL8821CE (scan, join, DHCP, DNS, browser traffic), the local Qwen model offline, the Linux programs sh, python3, sqlite3 and john, the installer writing to an internal NVMe disk and booting from it, the I2C-HID touchpad on Intel LPSS, the PS/2 keyboard with its layouts, Intel HD Audio, the power button and the volume keys. Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## See also

- [Where this comes from](requirements-sources.md)
- [Get an image](get-an-image.md)
- [Boot modes](boot-modes.md)
- [Install to disk](install-to-disk.md)
- [Hardware support matrix](../hardware/MATRIX.md)
- [Measured boot and the TPM](../security/measured-boot-and-tpm.md)
- [Rollback protection](../security/rollback-protection.md)
