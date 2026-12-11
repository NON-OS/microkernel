# MacBook Air M5: device map

This page maps each Apple-silicon row of [the roadmap](../roadmap/apple.md)
to the nodes of the Apple device tree of the reference machine (ADT), and says
what NØNOS does with them today and what is missing. The tree is
[`docs/hardware/apple-m5-j813-adt.tsv`](../hardware/apple-m5-j813-adt.tsv):
288 nodes, read on the machine with `ioreg -lw0 -p IODeviceTree`. Addresses
below are as the ADT gives them, in the child address space of arm-io. Stage 1
translates them through arm-io `ranges`, which the dump does not include.

## The machine

| | |
|---|---|
| Model | MacBook Air, Mac17,3, board J813, board-id 0x24 |
| SoC | t8142 (M5), arm-io compatible `arm-io,t8142` |
| Firmware | system firmware and OS loader 18000.161.9; macOS 26.6 (25G72) |
| Memory | 24 GB (hw.memsize 25769803776), 16 KiB pages, 128-byte cache lines |
| Timer | 24 MHz timebase |
| CPUs | cpu0-5 `apple,sawtooth` efficiency cores, MPIDR aff1 0, 6 MiB L2; cpu6-9 `apple,everest` performance cores, MPIDR 0x100-0x103, 16 MiB L2 |
| ISA | SME, SME2, SME2p1 (SVL 512 bits), BF16, I8MM, PAuth2 with FPAC, BTI, MTE2 and MTE4, LSE2, ECV, WFxT; no SSBS, no SPECRES |
| Storage | APPLE SSD AP1024Z, 1 TB |
| Panel | 2560x1664, Parade DP855 timing controller on `spi4@95110000` |
| Wireless | Apple N1 (`centauri`), PCIe 106b:1901/1902/1903 behind `apcie@B0000000` |

## Rows

**A-CPU.** Nodes: `cpus/cpu0@0` to `cpu9@103`; `pmgr@70700000`
(`pmgr1,t8142`). Today: stage 1 reads every core from `cpus`, starts the
waiting ones through `cpu-impl-reg` and parks them for the kernel, and
writes them into the FDT of the kernel by MPIDR; the kernel brings up every core
it is given. The stage boots whichever core iBoot entered on, which need
not be cpu0. Missing: a run on the machine; cluster frequency and idle
states, which go through the power manager and `pmp@70E00000`.

**A-AIC.** Nodes: `aic@71000000` (`aic,3`, 0x1cc000 long),
`aic-timebase@81180000`. Today: stage 1 accepts `aic,3` and hands the
kernel its window; `src/arch/aarch64/apple` drives AIC3 (`apple_aic`), with
the register layout and FIQ sources tested in `userland/apple_proofs`.
Missing: a run on the machine.

**A-DART.** 29 nodes `dart,t8110`, one per DMA master, among them
`dart-apcie0@78000000`, `dart-usb0@2F00000`, `dart-usb1@AF00000`,
`dart-mtp@84800000`, `dart-dcp@76340000`, `dart-disp0@76300000`,
`dart-aop@80FC0000`, `dart-sio@95060000`. Today: nothing; the kernel DMA
isolation is the SMMU (`src/arch/aarch64/iommu`), and the granule probe
notes that DART pages are 16 KiB. Missing: a DART t8110 driver (stream
tables, 16 KiB page tables, TLB invalidation, faults). No DMA device is
turned on before it, since DMA goes through an IOMMU or not at all.

**A-RTK.** The coprocessors are `iop,ascwrap-v6` nodes: `ans@71600000`,
`smc@7C600000`, `mtp@84600000`, `dcp@76E00000`, `aop@80600000`,
`pmp@70E00000`, `sio@95E00000`. Today: nothing. Missing: the ASC mailbox
and the RTKit protocol (management, crash log, syslog and I/O report
endpoints), shared by every row below that names a coprocessor.

**A-NVMe.** Nodes: `ans@71600000`, `sart-ans@75C50000`
(`sart,coastguard`). Today: nothing on Apple; the NVMe driver capsule
serves PCIe controllers. Missing: ANS brought up through RTKit, the SART
that bounds the DMA of ANS (the `coastguard` variant is new to M5 and
undocumented), and NVMe queues over the MMIO of ANS.

**A-FB.** iBoot leaves the panel lit at 2560x1664 and passes the
framebuffer in its boot arguments. Today: stage 1 draws its console on it
(`fbcon.rs`). Missing: the FDT stage 1 writes for the kernel carries no
framebuffer, so the kernel cannot draw on the panel; the stage must pass
the boot arguments' base, size, stride and format, and reserve the region.

**A-IN.** Nodes: `mtp@84600000`, `dockchannel-mtp@84B00000`
(`dockchannel,t8002`), `dart-mtp@84800000`, `mtp-aop-mux`. Today: nothing.
Missing: MTP started through RTKit, DockChannel FIFOs, and the HID reports
for the keyboard and trackpad.

**A-PWR.** Nodes: `pmgr@70700000`, `smc@7C600000`, `smc-gpio@7C820000`,
`smctempsensor0`, `wdt@782B0000`, `nub-spmi0@78714000`. Today: stage 1
reads the windows of the power manager. Missing: power domains, SMC keys
(battery, thermals, lid, power button) through RTKit, sleep, and the
watchdog.

**A-USB.** Nodes: `usb-drd0@2280000`, `usb-drd1@A280000`
(`usb-drd,t8142`), `atc-phy0@2A90000`, `atc-phy1@AA90000`
(`atc-phy,t8142`, `atc-phy,t8132`), `dart-usb0`, `dart-usb1`. Today: the
kernel has xHCI and USB class drivers for PC hardware. Missing: the ATC
PHY, the Type-C controller, and DWC3 role setup; DART first.

**A-NET.** `centauri` and `bluetooth` behind `apcie@B0000000`, PCIe IDs
106b:1901, 106b:1902 and 106b:1903: The N1 chip of Apple, not the Broadcom
parts earlier Macs used. No public driver or documentation exists for it,
in Linux or elsewhere, so this is the hardest row: it needs the PCIe host
(`apcie,t8142`), DART, and a driver written from the behaviour of the device. Until it exists, the M5 reaches a network over USB Ethernet.

**A-DCP.** Nodes: `dcp@76E00000`, `disp0@74000000`, `dart-dcp`,
`dart-disp0`, and `dcpext0`, `dcpext1` for external displays. Today:
nothing. Missing: DCP over RTKit for brightness, modes and external
screens. The panel works without it through the framebuffer (A-FB).

**A-SME.** The cores report SME2p1 with a 512-bit SVL. Today: the kernel
feature probe reads SME (`src/arch/aarch64/cpu/features`). Missing: ZA and
streaming-mode state in the FP/SIMD context switch, and SME2 kernels in
Tide.

## Not planned for this release

`sgx@70000000` (`gpu,t8142`), `ane@10000000`, `isp@90000000`, `avd`,
`ave`, the audio controllers, and `sep@FA600000`: no public interface
exists for the GPU and Neural Engine on M5, and the Secure Enclave is
closed by design.

## First boot

Row A1, the first stage on the panel, is run by the procedure in
[a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md).
