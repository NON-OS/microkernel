# Hardware support matrix

Look up your chips here to see whether NONOS 0.9.4 drives them, how far, and what that answer rests on: host tests, a QEMU run or a real machine.

## How to read it

Find your machine ids first: [Reporting a machine](report.md#read-the-ids-on-another-operating-system) shows how to read them with `lspci` and `lsusb`. Then find the row for each chip. Each row has one of four states:

- Works: the 0.9.4 Standard image carries the whole path for this device.
- Partial: part of the path is there; the row says what is missing.
- Refused: the kernel or the driver finds the device and declines it, for the reason the row gives. Where the refusal reaches the boot log or Settings, the row says so.
- Not supported: no driver for it in the 0.9.4 Standard image. Some of these have driver source and passing [proof crates](../overview/glossary-peer-list.md#proof-crate) in the tree, but the Standard profile does not enable their kernel feature, so its image does not carry them. `python3 tools/matrix_check/matrix_check.py` holds every row that names a driver capsule to the Standard image ([tools/matrix_check](../../tools/matrix_check/README.md)): a row that says the driver is not in the image fails when the image carries it, and any other row fails when it does not.

How verified:

- Proof crate: host tests that compile the shipping driver source against a model of the device. The number is the test count of its flake check, and the check passes unless the row says otherwise.
- QEMU: a QEMU run in the tree attaches this device: `make boot` (`devices`, [`tools/nonos_qemu/machine.py:193-202`](../../tools/nonos_qemu/machine.py#L193-L202 "devices")), the CI boot smoke, or the `mk/10-qemu.mk` and `mk/40-run.mk` targets. No boot log from this commit is recorded here.
- Real hardware: the one report this release has. Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), maintainer hardware report, 6 October 2026; the image commit was not recorded. It covers Wi-Fi on Realtek RTL8821CE (scan, join, DHCP, DNS, browser traffic), the local Qwen model offline, the Linux programs sh, python3, sqlite3 and john, the installer writing to an internal NVMe disk and booting from it, the I2C-HID touchpad on Intel LPSS, the PS/2 keyboard with its layouts, Intel HD Audio, the power button and the volume keys. Nothing else in this matrix has been run on real hardware for this release.

Hardware reports since 0.9.2. Every one ran a 0.9.3 image; no report on a 0.9.4 image is recorded yet:

| Machine | What ran | Result | Source |
|---|---|---|---|
| a reference laptop, Intel Gemini Lake, Realtek RTL8821CE (10ec:c821) beside a Samsung MZVLQ256HBJD NVMe | release seal of main | Wi-Fi works ("wifi works on real HW"); the claim beside driver.nvme0 holds since the isolation-group fix  | [evidence](../release-evidence/0.9.3/drivers/rtl8821ce/README.md) |
| KVM, QEMU 7.2 q35, `-cpu host`, OVMF, 8 GiB | the G run , local run | ICH9 AHCI (8086:2922) with nothing attached exits 3, "controller present, nothing behind it to serve"; with a SATA disk on `ide.0` it serves it (`[ahci] serving port 0`) | local report, 28 Oct |
| the same KVM machine | an NVMe target (`-device nvme`) | the installer lists the NVMe disk and writes it | local report, 28 Oct |
| the same KVM machine | the stick on virtio-blk, then on usb-storage on qemu-xhci | the stick boots and the install flow passes | local report, 28 Oct |
| QEMU TCG q35 | dev image of main | default machine and the e1000e, igb, e1000 and RTL8139 lanes each lease; every Wi-Fi driver stays out with its card absent | [evidence](../release-evidence/0.9.3/boot/README.md) |

No other Wi-Fi card (Intel, RTL8822CE, RTL8852BE, MediaTek) has run on real hardware yet; their rows say host-proven.

Every row is for x86_64 machines; [Architectures](../architectures/README.md) says what the other ports have. The rows describe the image the Standard [build profile](../overview/glossary-boot-root-record.md#build-profile) makes. The Air-Gapped image drops every network driver (`networkFeatures`, [`tools/nix/config.nix:50`](../../tools/nix/config.nix#L50 "networkFeatures")), and the QEMU image leaves out the drivers only real hardware has (`microkernel-desktop-gui`, [`tools/nix/config.nix:111-114`](../../tools/nix/config.nix#L111-L114 "about")).

PCI ids are vendor:device in hex. USB ids say USB, and ACPI ids are firmware `_HID` strings. Every driver named here is a [capsule](../overview/glossary-boot-root-record.md#capsule) unless the row says kernel.

## Parts

- [Platform; Display](matrix-platform-display.md)
- [GPUs, family by family](gpu.md)
- [Storage; USB; Input](matrix-storage-usb-input.md)
- [Audio; Wi-Fi](matrix-audio-wifi.md)
- [Ethernet](matrix-ethernet.md)
- [Sources](matrix-sources.md)
- [How the matrix is kept current; See also](matrix-kept-current.md)
