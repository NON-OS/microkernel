# Hardware support matrix: Platform; Display

Part of [Hardware support matrix](MATRIX.md).

## Platform

The Release column names the release whose notes list the row: the 0.9.2 platform row ([`0.9.2-supported-hardware.md:14`](../release/0.9.2-supported-hardware.md#L14 "Platform")) and the 0.9.3 IOMMU section ([`0.9.3-supported-hardware.md:44`](../release/0.9.3-supported-hardware.md#L44 "VT-d")).

| Class | Chip and id | Driver capsule | State | How verified | Release |
|---|---|---|---|---|---|
| CPU | x86_64 cores, [SMP](../overview/glossary-rollback-index.md#smp): every core the firmware enables, up to 256 ([`gdt/constants.rs:17`](../../src/arch/x86_64/gdt/constants.rs#L17 "MAX_CPUS")) | kernel | Works | QEMU with 8 CPUs, or the cores of the host when fewer, under `make boot` and the CI boot smoke; 4 under `nonos-mk-run-smp-serial-log`; 1 to 8 across the boot matrix | 0.9.2 |
| [IOMMU](../overview/glossary-hardware-broker.md#iommu) | Intel VT-d DMA remapping | kernel | Works | proof crates `kernel_proofs`, `mechanism_proofs`; QEMU `intel-iommu` | 0.9.2 |
| IOMMU | Intel VT-d interrupt remapping | kernel | Works: on in every image, and a claim on a device no unit in service remaps is refused | proof crate `kernel_proofs`; no QEMU `intel-iommu,intremap=on` boot log is recorded yet | 0.9.2 |
| IOMMU | AMD-Vi DMA and interrupt remapping | kernel | Works: on in every image, from the firmware IVRS table, and a claim on a device no unit in service confines is refused; where the IVRS names no I/O APIC nothing is remapped, and a device is claimed only while its unit stops every message of each requester id the claim carries (the function, its isolation group and its aliases), its driver polling or taking its line ([`interrupts.rs:54`](../../src/hardware/broker/confine/interrupts.rs#L54 "at_unit")) | proof crate `kernel_proofs`; QEMU `amd-iommu` under TCG: `[IOMMU] amd-vi present, enforcing=1` ([`posture_line.rs:49`](../../src/memory/iommu/posture_line.rs#L49 "str")) (amd-vi.serial.log, m3-amd.serial.log); no AMD machine is recorded yet | 0.9.2 |
| [TPM](../overview/glossary-stark-proof.md#tpm) | TPM 2.0, FIFO and CRB interfaces ([`dispatch.rs:45-48`](../../src/security/tpm/transport/dispatch.rs#L45-L48 "Fifo")) | kernel | Works | proof crates `tpm_key_proofs`, `tpm_enroll_proofs`; QEMU `tpm-crb` with swtpm | 0.9.2 |
| ACPI | Fixed-feature power button | kernel | Partial: a press reaches the desktop as the Power key, which asks `Power off and wipe memory?` ([`power_off.rs:25`](../../userland/capsule_desktop_shell/src/render/power_off.rs#L25 "TITLE")) and then powers off through the wipe; booted under QEMU, not yet on this hardware | real hardware | 0.9.2 |
| ACPI | Power button through AML (PNP0C0C) or on a hardware-reduced platform | `capsule_acpi` | Partial: the AML of the platform runs in its own capsule, in Standard and built power-only ([`Cargo.toml:1297-1300`](../../Cargo.toml#L1297-L1300 "AML")); a PNP0C0C Notify 0x80 is a press ([`button.rs:17`](../../userland/capsule_acpi/src/power/off/button.rs#L17 "PNP0C0C")); not run on a real machine | none on hardware | 0.9.2 |
| ACPI | Battery charge, PNP0C0A | `capsule_acpi` | Partial: `capsule_acpi` reads every PNP0C0A battery and ACPI0003 adapter ([`power/read.rs:35`](../../userland/capsule_acpi/src/power/read.rs#L35 "PNP0C0A")); when it cannot, the top bar shows `Battery status unavailable` ([`userland/capsule_desktop_shell/src/state/indicators/battery_text/label.rs:27`](../../userland/capsule_desktop_shell/src/state/indicators/battery_text/label.rs#L27 "UNAVAILABLE")), or `No battery` when the firmware declares none; not run on a real machine | none on hardware | 0.9.3.5 ([`0.9.3.5.md:58`](../release/0.9.3.5.md#L58 "battery")) |
| GPIO | Pad level of the touchpad line: Intel Broxton family, AMD (AMD0030, AMDI0030, AMDI0031, AMDI0033, [`controller.rs:32`](../../userland/nonos_pinctrl/src/controller.rs#L32 "AMD_IDS")) | `capsule_driver_i2c_pci` with `nonos_pinctrl` | Partial: read-only, for the interrupt line of the touchpad; no general GPIO driver in this release. On other controllers, Intel Sunrise Point and later among them since the originality audit, the touchpad driver reads on a timer | proof crates `pinctrl_proofs`, `i2c_pci_proofs` | 0.9.2 |
| Entropy | virtio-rng 1af4:1005, 1af4:1044 ([`pci.rs:23-24`](../../userland/capsule_driver_virtio_rng/src/constants/pci.rs#L23-L24 "VIRTIO_RNG_TRANSITIONAL")) | `capsule_driver_virtio_rng` | Works | proof crate `virtio_rng_proofs`; QEMU | 0.9.2 |

## Display

The 0.9.2 rows are the display row of its notes ([`0.9.2-supported-hardware.md:15`](../release/0.9.2-supported-hardware.md#L15 "Display")).

| Class | Chip and id | Driver capsule | State | How verified | Release |
|---|---|---|---|---|---|
| Display | UEFI GOP framebuffer | kernel and compositor | Works | QEMU | 0.9.2 |
| Display | virtio-gpu 1af4:1050 ([`pci.rs:20`](../../userland/capsule_driver_virtio_gpu/src/constants/pci.rs#L20 "VIRTIO_GPU_MODERN")) | `capsule_driver_virtio_gpu` | Works | proof crate `virtio_gpu_proofs`; QEMU `virtio-vga` | 0.9.2 |
| Display | Bochs display adapter 1234:1111 ([`constants.rs:25`](../../userland/capsule_driver_bga/src/constants.rs#L25 "DEVICE_BGA")) | `capsule_driver_bga` | Partial: keeps the mode of the firmware and serves the display wire; written and tested on the host, in the full image ([`Cargo.toml:333`](../../Cargo.toml#L333 "nonos-capsule-driver-bga")) | proof crate `bga_proofs` | 0.9.3 |
| Display | Intel graphics 8086, PCI class 03, Haswell to Raptor Lake | `capsule_driver_intel_display` | Not supported: not in Standard. The driver takes over at the mode the firmware set; it is written and tested on the host against a model of the Gen9 engine, built only by the `microkernel-driver-intel-display` profile ([`Cargo.toml:839`](../../Cargo.toml#L839 "microkernel-driver-intel-display")), and not booted on a machine | proof crate `intel_display_proofs` | 0.9.3 |
| Display | Native GPUs: AMD 1002, NVIDIA 10de, PCI class 03 | none | Not supported: no modeset driver ([`missing.rs:28`](../../src/hardware/inventory/missing.rs#L28 "native")); the desktop draws on the firmware framebuffer ([Display](../drivers/display.md); [GPUs](gpu.md)) | none | 0.9.2 |
