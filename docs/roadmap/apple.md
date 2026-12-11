# NØNOS on Apple silicon

NØNOS boots on the bare MacBook Air M5 from its own volume beside macOS,
with no virtual machine and no macOS underneath. The reference machine has
24 GB.

## What exists

| Component | State |
|---|---|
| `nonos-apple-stage1` | the first stage iBoot loads: EL2 entry at 0x800, self-relocation, reads the Apple device tree (ADT), finds RAM, the AIC, every core, the power manager and the UART, starts and parks the cores, maps memory, writes the FDT the kernel reads, verifies the signed kernel exactly as the UEFI loader does, framebuffer console |
| loader handoff | stage 1 passes the kernel a handoff in x1: the framebuffer, a seed from `/chosen` `random-seed`, and a memory map that keeps the stage, the memory of iBoot and the framebuffer out of the free RAM of the kernel; only a kernel whose signatures and attestation held is placed or handed over as checked |
| `nonos-install-mac` | the installer, run from macOS (boot sequence, step 1) |
| stage 1 CI | boots under QEMU as iBoot would, RAM from 1 TiB (where M3 and later place it), E2H clear and set; admits a signed kernel and refuses ten mutants |
| kernel on aarch64 | MMU with RAM above 1 TiB (`tera-ram`), high entry, GICv3, SMMU, PAC, Spectre mitigations, multicore, capsules built for `aarch64-nonos-user` |
| AIC3 | `src/arch/aarch64/apple/` and `apple_aic.rs` find `apple,t8142-aic3`; tested against a model in `userland/apple_proofs` |
| FIQ sources, system registers | `fiq_sources.rs`, `sysregs.rs`, `window.rs` |

None of this has yet run on Apple hardware.

## Boot sequence

1. Installation, from the macOS the Mac already has, with
   `tools/nonos-install-mac`: it adds the NONOS APFS volume beside macOS
   (never erasing or resizing, at least 60 GB free, with a backup), macOS
   is installed onto it, and the installer verifies the
   `boot.bin` of the release (SHA-256, Ed25519 and ML-DSA-65) and writes it with a
   recoveryOS script. In the recoveryOS of that install, entered as 1TR, the
   person runs the script: `bputil -nc -v <NONOS group>` and `kmutil
   configure-boot -c boot.bin --raw --entry-point 2048
   --lowest-virtual-address 0 -v <NONOS system>`. macOS is unchanged and
   stays the default; holding the power button selects NØNOS.
2. iBoot loads the stage raw and enters it at EL2 with the ADT and the
   framebuffer of the panel.
3. Stage 1 reads the ADT, starts the cores, writes the FDT and the loader
   handoff (framebuffer, `/chosen` entropy, memory map), verifies the
   kernel (Ed25519, ML-DSA-65 and attestation) and enters it.
4. The kernel runs at EL2 (VHE) on every core, with AIC3, the timer by FIQ
   and DART for all DMA.

Only the NØNOS volume group is set to Permissive; macOS keeps Full
Security. Nothing touches the Secure Enclave or the macOS keys, and nothing
writes the macOS volume group. `sudo nonos-install-mac uninstall` removes NØNOS.

## The program

The Mac is a product, not a demonstration boot. The rows are worked in
this order, each production code with host tests, a fuzzer on every
parser, DMA only through DART, and evidence from the machine: a photo of
the panel or numbers against macOS on the same machine. The ADT
nodes and macOS drivers of each row are in [the M5 device map](../apple/m5-map.md)
(rows A-*).

| # | Row | What it covers | Evidence |
|---|---|---|---|
| 0 | Installer and boot chain | `nonos-install-mac`; stage 1 installed once, gaining a read-only ANS3 NVMe path (RTKit, SART) and a reader for the NØNOS boot area, so it loads and verifies the kernel from disk and updates never need recoveryOS; two kernel slots with fallback (as O-UPD); rollback protection without a TPM (`docs/apple/rollback.md`); the production stage signed by the release signer, CI stages by dev keys | the installer log on the M5; a kernel update booted from disk; a fallback forced and seen |
| 1 | CPU and memory (A-CPU, A-SME) | all 10 cores; capacity-aware placement on performance and efficiency cores; DVFS through pmgr; deep idle; SME2 and ZA in the context switch; PAC, BTI and FPAC in kernel and userland; MTE tags on the kernel heap and capsule allocations, its cost measured; 16 KiB pages end to end | per-core markers; MTE fault caught; cost table |
| 2 | Interrupts and timers (A-AIC) | AIC3, the FIQ timer, fast IPIs through the system registers | interrupt and IPI latency measured |
| 3 | Coprocessors (A-RTK) | the ASC mailbox and RTKit: crash-log capture, power states, a fuzzed message parser | a coprocessor started, its crash log read |
| 4 | Storage (A-NVMe) | ANS3 NVMe at rated speed; the NØNOS data area, a raw partition or a file-backed area inside the NONOS volume read through extents (a decision, with its tradeoffs); never a write to the macOS group | throughput and latency against macOS |
| 5 | Display (A-FB, A-DCP) | the framebuffer at native resolution (the A1 photograph settles 2560x1664 against 2048x1332), then DCP: brightness, modes, sleep, external displays over DP alt mode | the desktop at native resolution; an external display |
| 6 | Input (A-IN) | keyboard and trackpad over MTP and DockChannel, multitouch gestures, Force Touch haptics | the desktop driven from the machine |
| 7 | Power and thermals (A-PWR) | the Air has no fan, so thermal control is safety: DVFS throttling from the sensors; battery gauge and charging through SMC; lid, sleep and resume with the state of every coprocessor | hours on battery against macOS on the same workload |
| 8 | USB-C and Thunderbolt (A-USB) | the SN201202x port controllers on SPMI for power delivery (charging never broken), ATC PHY, DWC3, xHCI under DART, the class drivers (NCM first, for the AX88179B), DP alt mode, then USB4 and Thunderbolt docks | the AX88179B at 5 Gb/s against macOS |
| 9 | Network (A-NET) | USB Ethernet now; the Wi-Fi and Bluetooth of the N1 as research: find its firmware (it is not in `/usr/share/firmware`) and its interface, with weekly evidence | the findings of each week |
| 10 | Audio | speakers only behind a speaker-protection model (thermal and excursion limits; driven raw they can be damaged), microphones, the headphone jack | a measured protection model; sound |
| 11 | Logs and lab | a RAM log ring that survives a warm reboot; UDP log streaming to the lab once Ethernet works; network boot of signed kernels (trust path); an automated M5 cycle: build, sign with dev keys, serve, reboot, read logs | the cycle run end to end |
| 12 | Tide on the M5 | SME2 kernels for every quant; unified-memory bandwidth measured; against MLX and llama.cpp under macOS on the same models | the table published |

Outside 0.9.4: the GPU, the Neural Engine, the camera, Touch ID and the
Secure Enclave. Nothing ever touches the Secure Enclave or the macOS keys.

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

The first is the device tree as macOS sees it, with the
compatible string and registers of every device; the second lists the CPU features. Every
row above is mapped from these into `docs/apple/m5-map.md`.

## Milestones

| # | Milestone | Evidence (a photo of the panel at each) |
|---|---|---|
| A0 | the ADT read; every row mapped to M5 registers, with what macOS binds | `docs/apple/m5-map.md` |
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
