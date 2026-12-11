# NØNOS on Apple silicon

NØNOS boots on the bare MacBook Air M5 from its own volume beside macOS,
with no virtual machine and no macOS underneath. The reference machine has
24 GB.

## What exists

| Component | State |
|---|---|
| `nonos-apple-stage1` | the first stage iBoot loads: EL2 entry at 0x800, self-relocation, reads the Apple device tree (ADT), finds RAM, the AIC, every core, the power manager and the UART, starts and parks the cores, maps memory, writes the FDT the kernel reads, verifies the signed kernel exactly as the UEFI loader does, framebuffer console |
| stage 1 CI | boots under QEMU as iBoot would, RAM from 1 TiB (where M3 and later place it), E2H clear and set; admits a signed kernel and refuses ten mutants |
| kernel on aarch64 | MMU with RAM above 1 TiB (`tera-ram`), high entry, GICv3, SMMU, PAC, Spectre mitigations, multicore, capsules built for `aarch64-nonos-user` |
| AIC3 | `src/arch/aarch64/apple/` and `apple_aic.rs` find `apple,t8142-aic3`; tested against a model in `userland/apple_proofs` |
| FIQ sources, system registers | `fiq_sources.rs`, `sysregs.rs`, `window.rs` |

None of this has yet run on Apple hardware.

## Boot sequence

1. Installation, once, from recoveryOS. Create an APFS volume group for
   NØNOS (about 100 GB), set its security to Permissive for that group only
   (`bputil -nc -v <group>`), and register the stage as its boot object
   (`kmutil configure-boot -c boot.bin --raw --entry-point 2048
   --lowest-virtual-address 0 -v <volume>`). macOS is unchanged and stays
   the default; holding the power button selects NØNOS. This is Apple
   documented path for custom kernels.
2. iBoot loads the stage raw and enters it at EL2 with the ADT and a
   framebuffer at the native resolution of the panel.
3. Stage 1 reads the ADT, starts the cores, writes the FDT, verifies the
   carried kernel (Ed25519, ML-DSA-65 and attestation) and enters it.
4. The kernel runs at EL2 (VHE) on every performance and efficiency core,
   with AIC3 for interrupts, the generic timer by FIQ and DART for all DMA,
   starts userspace from the capsules the stage carries, then draws the
   desktop on the framebuffer.

Only the NØNOS volume group is set to Permissive; macOS keeps Full
Security. Nothing touches the Secure Enclave or the keys of macOS. Removing
NØNOS is deleting its volume group in Disk Utility.

## Devices

Each row nodes on the reference machine, and what is done and missing,
are in [the M5 device map](../apple/m5-map.md).

Apple documents none of these. Each is derived from the ADT, which names
every device and its registers, and from public reverse-engineering
documentation (the Asahi project and m1n1, MIT licensed). Upstream Linux
support ends at M2 with partial M3, so every M5 difference has to be found.

| Row | Device | Approach | Needed for |
|---|---|---|---|
| A-CPU | performance and efficiency cores, cluster start, frequency | ADT `cpus`, power manager registers | everything |
| A-AIC | AIC3 interrupt controller | in the tree; to be shown on hardware | everything |
| A-DART | the per-device IOMMU | page tables per stream, as on the SMMU path | any DMA |
| A-RTK | RTKit mailbox (coprocessor protocol) | ASC mailbox, endpoints, crash logs | NVMe, input, display |
| A-NVMe | internal SSD (ANS behind RTKit, SART) | NVMe queues over the ANS interface | storage, Tide streaming |
| A-FB | the panel through iBoot framebuffer | used by the console of the stage already | the desktop at native resolution |
| A-IN | keyboard and trackpad (MTP over DockChannel) | HID reports from the MTP coprocessor | input |
| A-PWR | power domains, SMC, battery, sleep, thermals | power manager, SMC keys | battery life, the hardware planner |
| A-USB | USB-C (Type-C controller, ATC PHY, DWC3) | then USB keyboards, drives, Ethernet | backups, debugging |
| A-NET | Wi-Fi and Bluetooth: The N1 of Apple (PCIe 106b:1901-1903), with no public driver or documentation anywhere; the hardest row | PCIe host and DART first, then a driver written from the behaviour of the device; USB Ethernet until then | Nym, the Mesh |
| A-DCP | display coprocessor: brightness, modes, external screens | RTKit protocol | after the framebuffer |
| A-SME | SME2 matrix units | the documented ISA of Arm; ZA state in the FP/SIMD context switch | Tide on the M5 |

GPU, Neural Engine, camera, audio and Touch ID follow the release: the GPU
and Neural Engine have no public interface for M5, and the Secure Enclave
is closed by design.

## Tide on the M5

All 24 GB of unified memory belong to NØNOS, with 16 KiB pages, SME2 on
the CPU, and the internal SSD for streaming. The comparison is NØNOS
native against MLX and llama.cpp under macOS on the same machine, same
model and same bits. MLX uses the GPU and NØNOS uses the CPU, so the first
SME2 measurement is how much of the memory bandwidth the CPU clusters can
draw; it is published as measured.

## Device map

Before any boot, from macOS on the machine, with no changes to it:

    ioreg -lw0 -p IODeviceTree > m5-adt.txt
    sysctl hw > m5-hw.txt

The first is the device tree as macOS sees it, with every device
compatible string and registers; the second lists the CPU features. Every
row above is mapped from these into `docs/apple/m5-map.md`.

## Milestones

| # | Milestone | Evidence (a photo of the panel at each) |
|---|---|---|
| A0 | the ADT read; every row mapped to M5 registers | `docs/apple/m5-map.md` |
| A1 | stage 1 boots and prints the machine on the panel | RAM, cores, AIC3 found |
| A2 | the kernel on every core with AIC3, timer and console | per-core markers |
| A3 | userspace and capsules from RAM; the desktop drawn from kernel state | the desktop on the panel |
| A4 | RTKit and NVMe: the internal SSD read and written | Vault on the SSD; Tide streaming |
| A5 | keyboard and trackpad | the desktop driven from the machine |
| A6 | power, battery, sleep | hours on battery measured |
| A7 | SME2 kernels; Tide against MLX and llama.cpp under macOS | table published |
| A8 | USB-C and Wi-Fi | Nym over Wi-Fi |

A1 to A3 depend on code that exists. A4 to A6 depend on coprocessor
protocols not published for M5; progress is reported as found.
