# Machines that should start NONOS 0.9.4

This list comes from the drivers and the boot census in the tree, not from boots.
Only a row that says "ran on real hardware" rests on a real machine, and no report
on a 0.9.4 image is recorded yet ([`docs/hardware/MATRIX.md:20`](../../docs/hardware/MATRIX.md#L20 "0.9.4")).
The words used for evidence: "ran on real hardware", "QEMU only", "host tests only".

## What every machine needs

The full list, each line with its source, is in [start-limits.md](start-limits.md). In short:

- An x86_64 processor with NX and at least 36 bits of physical address
  ([`hardware.rs:32-34`](../../nonos-bootloader/src/boot/security/hardware.rs#L32-L34 "NX")),
  and with SMEP and SMAP, which a release kernel such as Standard requires
  ([`protection.rs:58-62`](../../src/memory/mmu/types/protection.rs#L58-L62 "SMEP")).
  x2APIC, XSAVE and AVX are optional
  ([`init.rs:66`](../../src/arch/x86_64/interrupt/apic/init.rs#L66 "xAPIC"), [`sse_avx.rs:34`](../../src/arch/x86_64/boot/validation/sse_avx.rs#L34 "xsave")).
- UEFI firmware; there is no legacy BIOS path
  ([`docs/install/requirements.md:19`](../../docs/install/requirements.md#L19 "BIOS")).
- A CPU RNG, a firmware RNG or a TPM
  ([`boot_rule.rs:34-44`](../../src/crypto/util/rng/entropy/boot_rule.rs#L34-L44 "decide")).
- For a picture, a GOP with a linear 32-bit mode
  ([`docs/hardware/gpu.md:23-26`](../../docs/hardware/gpu.md#L23-L26 "GOP")).
- Secure Boot off, unless the NONOS db certificate is enrolled
  ([`docs/install/requirements.md:35`](../../docs/install/requirements.md#L35 "enrolled")).
- VT-d or AMD-Vi on, or the No DMA protection entry of the boot menu
  ([`no_iommu_refusal.rs:28-29`](../../src/memory/iommu/no_iommu_refusal.rs#L28-L29 "VT-d")).
- A TPM is optional for the Standard entry
  ([`docs/install/requirements.md:29`](../../docs/install/requirements.md#L29 "optional")),
  and the release sets no minimum of memory
  ([`docs/install/requirements.md:46`](../../docs/install/requirements.md#L46 "minimum")).

## The reference machines

These are the four reference machines of the release
([`docs/hardware/mainstream-machines.md:7`](../../docs/hardware/mainstream-machines.md#L7 "four")).
None of them has booted NONOS. "Expected" means the parts have drivers and nothing in the list above is
known to stop them; the CPU checks above are not recorded for these CPUs in the tree.
Marks: (hw) ran on real hardware on another machine, (QEMU) QEMU only, (host) host tests only.
The (hw) marks are the NVMe, PS/2 and HD Audio rows of the matrix
([`matrix-storage-usb-input.md:9`](../../docs/hardware/matrix-storage-usb-input.md#L9 "NVMe"),
[`matrix-storage-usb-input.md:30`](../../docs/hardware/matrix-storage-usb-input.md#L30 "PS/2"),
[`matrix-audio-wifi.md:9`](../../docs/hardware/matrix-audio-wifi.md#L9 "HD")); GOP is QEMU only
([`matrix-platform-display.md:28`](../../docs/hardware/matrix-platform-display.md#L28 "GOP")).

| Machine | Should start? | Works | Does not work | How known |
|---|---|---|---|---|
| ThinkPad T14 Gen 5 Intel (Meteor Lake) | Expected, not booted | picture through GOP (QEMU); PS/2 keyboard (hw); NVMe (hw); HDA output (hw) ([`mainstream-machines.md:11`](../../docs/hardware/mainstream-machines.md#L11 "GOP")); touchpad on LPSS 7e78 (host, [`device_info.rs:61`](../../userland/capsule_driver_i2c_pci/src/constants/device_info.rs#L61 "0x7E78")); I219-LM (host, [`matrix-ethernet.md:10`](../../docs/hardware/matrix-ethernet.md#L10 "I219")); AX211 on 7e40 and BE200, firmware carried (host, [`carried.rs:32-34`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L32-L34 "0x7E40")) | array microphone, needs SOF ([`mainstream-machines.md:11`](../../docs/hardware/mainstream-machines.md#L11 "SOF")); GPU acceleration; suspend | host tests and QEMU; no Wi-Fi card here has run ([`intel-laptop.md:16`](../../docs/hardware/bring-up/intel-laptop.md#L16 "None")) |
| ThinkPad T14 Gen 4 AMD (Phoenix) | Expected, not booted | picture through GOP (QEMU); PS/2 keyboard (hw); NVMe (hw); HDA output (hw); touchpad on AMDI0010 (host, [`matrix-storage-usb-input.md:33`](../../docs/hardware/matrix-storage-usb-input.md#L33 "AMDI0010")); RTL8111 (host, [`matrix-ethernet.md:13`](../../docs/hardware/matrix-ethernet.md#L13 "RTL8111")); MT7922 with the firmware package on the boot medium (host, [`matrix-audio-wifi.md:26`](../../docs/hardware/matrix-audio-wifi.md#L26 "MT7922")) | microphone on the ACP ([`matrix-audio-wifi.md:14`](../../docs/hardware/matrix-audio-wifi.md#L14 "ACP")); the Qualcomm WCN6855 option ([`amd-laptop.md:15`](../../docs/hardware/bring-up/amd-laptop.md#L15 "WCN6855")); GPU acceleration; suspend | host tests and QEMU; AMD-Vi not run on an AMD machine |
| Desktop boards: ASRock B650M Pro RS WiFi, ROG STRIX B760-F | Expected, not booted | picture through GOP (QEMU); USB keyboard and mouse (QEMU, [`matrix-storage-usb-input.md:36`](../../docs/hardware/matrix-storage-usb-input.md#L36 "USB")); NVMe (hw); SATA on AHCI (QEMU, [`matrix-storage-usb-input.md:10`](../../docs/hardware/matrix-storage-usb-input.md#L10 "AHCI")); HDA ALC897 (hw); RTL8125 (host, [`matrix-ethernet.md:13`](../../docs/hardware/matrix-ethernet.md#L13 "RTL8125")); Intel 2.5 GbE, part unverified (host, [`desktop-board.md:3`](../../docs/hardware/bring-up/desktop-board.md#L3 "unverified")) | ALC4080 of the B760-F may be USB audio, unverified ([`mainstream-machines.md:13`](../../docs/hardware/mainstream-machines.md#L13 "ALC4080")); native drivers for add-in AMD and NVIDIA GPUs ([`matrix-platform-display.md:32`](../../docs/hardware/matrix-platform-display.md#L32 "native")); suspend | host tests and QEMU |
| ASUS NUC 15 Pro (Arrow Lake-H) | Expected, not booted | picture through GOP (QEMU); USB input (QEMU); NVMe (hw); HDA 8086:7728 with its codec unlisted ([`mainstream-machines.md:14`](../../docs/hardware/mainstream-machines.md#L14 "7728")); I226-V (host, [`matrix-ethernet.md:11`](../../docs/hardware/matrix-ethernet.md#L11 "I226")); BE201 on 7740 (host, [`matrix-audio-wifi.md:25`](../../docs/hardware/matrix-audio-wifi.md#L25 "7740")) | GPU acceleration; suspend | host tests only for the network parts |

On the two AMD machines a Standard boot may stop at the No DMA protection choice: whether the kernel
puts their AMD-Vi in service is not recorded ([start-limits.md](start-limits.md)).

What holds on all four:

- GPU acceleration: none. The desktop draws on the firmware framebuffer at one mode
  ([`docs/hardware/gpu.md:21-22`](../../docs/hardware/gpu.md#L21-L22 "acceleration")).
- Suspend: none. S3 and suspend-to-idle are switched off
  ([`userland/capsule_acpi/src/suspend/switch.rs:24`](../../userland/capsule_acpi/src/suspend/switch.rs#L24 "SUSPEND")).
- Battery: read by `capsule_acpi`, not run on a real machine
  ([`docs/hardware/matrix-platform-display.md:18`](../../docs/hardware/matrix-platform-display.md#L18 "Battery")).
- Bluetooth: the USB host is in the Standard image
  ([`Cargo.toml:1289`](../../Cargo.toml#L1289 "nonos-capsule-driver-bt-usb")); the Intel and MediaTek setup is
  host tests only
  ([`real-hardware-checklist-bluetooth.md:65`](../../docs/hardware/real-hardware-checklist-bluetooth.md#L65 "Host-proven")).
- USB Wi-Fi: no adapter has a driver
  ([`docs/hardware/matrix-audio-wifi.md:30`](../../docs/hardware/matrix-audio-wifi.md#L30 "USB")).

## Machines that will not start

- BIOS-only machines, or UEFI set to legacy boot: there is no BIOS path
  ([`docs/install/troubleshooting.md:45`](../../docs/install/troubleshooting.md#L45 "BIOS")).
- 32-bit processors and 32-bit UEFI firmware: the image holds only the x86_64 loader `BOOTX64.EFI`
  ([`tools/nonos_seal/esp.py:40`](../../tools/nonos_seal/esp.py#L40 "BOOTX64")).
- Processors without NX, without 36 bits of physical address, or without SMEP and SMAP (see above).
- Machines with no CPU RNG, no firmware RNG and no TPM (see above).
- Secure Boot on with only the factory keys (see above).
- Apple silicon: nothing has run on the MacBook Air M5
  ([`docs/apple/support.md:5`](../../docs/apple/support.md#L5 "M5")).
- Other ARM laptops: aarch64 is a preview, QEMU `virt` only, with no release image
  ([`docs/architectures/README.md:10`](../../docs/architectures/README.md#L10 "Preview")).
  A kernel for another architecture does not build without `nonos-arch-preview`
  ([`src/lib.rs:33-34`](../../src/lib.rs#L33-L34 "compile_error")).
- riscv64: not supported
  ([`docs/architectures/README.md:11`](../../docs/architectures/README.md#L11 "riscv64")).
- Starts with no picture: a GPU whose firmware offers no linear 32-bit GOP mode (see above).

The tree holds no boot of any Intel Mac, or of any machine beyond the one in the next section
([`docs/hardware/MATRIX.md:18`](../../docs/hardware/MATRIX.md#L18 "Nothing")).

## What has run on real hardware

| What | Evidence | Source |
|---|---|---|
| Intel Gemini Lake laptop, 8 GB, report of 6 October 2026, image commit not recorded: RTL8821CE Wi-Fi, the install to NVMe and the boot from it, the I2C-HID touchpad on LPSS, the PS/2 keyboard, Intel HD Audio, the power button | ran on real hardware | [`MATRIX.md:18`](../../docs/hardware/MATRIX.md#L18 "Gemini") |
| A Gemini Lake laptop with RTL8821CE and a Samsung NVMe, a 0.9.3 image | ran on real hardware | [`MATRIX.md:24`](../../docs/hardware/MATRIX.md#L24 "RTL8821CE") |
| AHCI, NVMe install and the stick on virtio-blk and usb-storage, under KVM | QEMU only | [`MATRIX.md:25-27`](../../docs/hardware/MATRIX.md#L25-L27 "KVM") |
| The e1000e, igb, e1000 and RTL8139 leases | QEMU only | [`MATRIX.md:28`](../../docs/hardware/MATRIX.md#L28 "e1000e") |
| Every other row of the matrix | host tests or QEMU | [`MATRIX.md:18`](../../docs/hardware/MATRIX.md#L18 "Nothing") |

Every report since 0.9.2 ran a 0.9.3 image
([`docs/hardware/MATRIX.md:20`](../../docs/hardware/MATRIX.md#L20 "0.9.3")).
The hardware index counts the two Gemini Lake reports as two
([`docs/hardware/README.md:52`](../../docs/hardware/README.md#L52 "two")).

## How to add a machine

- Collect the log and the device list, and name the image you ran: [report-collect.md](../../docs/hardware/report-collect.md)
  ([`report-collect.md:7`](../../docs/hardware/report-collect.md#L7 "image")).
- Read the ids on another operating system: [report-read.md](../../docs/hardware/report-read.md).
- Leave out Wi-Fi names, keys and serials, and send it: [report-send.md](../../docs/hardware/report-send.md)
  ([`report-send.md:7-8`](../../docs/hardware/report-send.md#L7-L8 "serial")).
- The overview: [report.md](../../docs/hardware/report.md). For the four machines above, follow the
  [bring-up plans](../../docs/hardware/bring-up/README.md).
- A report is how a machine enters the [support matrix](../../docs/hardware/MATRIX.md)
  ([`report.md:3`](../../docs/hardware/report.md#L3 "matrix")).
