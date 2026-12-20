# MacBook Air M5: the core rows

This page covers the rows from the cores to the framebuffer, each with its
ADT nodes, what runs today and what is missing.

**A-CPU.** Ten cores: four performance (macOS: "Super") and six
efficiency; 24 GiB; cache line 128 bytes; SME, SME2 and SME2p1, with a
streaming vector of at most 64 bytes (row A-11). Nodes: `cpus/cpu0@0` to `cpu9@103`; `pmgr@70700000`
(`pmgr1,t8142`). Today: stage 1 reads every core from `cpus`, starts the
waiting ones through `cpu-impl-reg` and parks them for the kernel, and
writes them into the kernel FDT by MPIDR; the kernel brings up every core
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
`dart-aop@80FC0000`, `dart-sio@95060000`. Today: the t8110 driver
geometry, 16 KiB page tables, reset, attach, TLB flush, retire and fault
read, tested and fuzzed on the host ([dart.md](dart.md)); the DARTs and
their mappers read from the ADT into the tree of the kernel, a device
`iommus` resolved from its `iommu-parent`; the DARTs behind
`memory::iommu` when no SMMU is in service. Missing: a run on the M5, and
grants placed on 16 KiB pages by the broker. No DMA device is turned on before it, since DMA goes
through an IOMMU or not at all.

**A-RTK.** The coprocessors are `iop,ascwrap-v6` nodes: `ans@71600000`,
`smc@7C600000`, `mtp@84600000`, `dcp@76E00000`, `aop@80600000`,
`pmp@70E00000`, `sio@95E00000`. Today: the ASC mailbox and RTKit
messages and boot handshake, a session that runs one coprocessor, and the
memory its RTKit asks for given through its IOMMU, tested and fuzzed on
the host ([coprocessors.md](coprocessors.md)). Missing: a coprocessor
started on the M5; this is shared by every row below that names a
coprocessor.

**A-NVMe.** Nodes: `ans@71600000`, `sart-ans@75C50000`
(`sart,coastguard`). Today: nothing on Apple; the NVMe driver capsule
serves PCIe controllers. Missing: ANS brought up through RTKit, the SART
that bounds the DMA of ANS (the `coastguard` variant is new to M5 and
undocumented), and NVMe queues over the MMIO of ANS.
macOS: `AppleANS3CGv2Controller` (IONVMeFamily) over `RTBuddy(ANS2)`, the
APPLE SSD AP1024Z, with the data of the user on namespace `NS_01`
(`IOEmbeddedNVMeBlockDevice`) and the namespaces of the Secure Enclave
(`NS_02`, `NS_03`) beside it; an `NVMeSEPNotifier` is present. NONOS reads
and writes `NS_01` alone and never issues a command to another namespace.

**A-FB.** iBoot leaves the panel lit and passes the
framebuffer in its boot arguments. The ADT map gives the panel as
2560x1664 and the display service of macOS as 2048x1332; which one iBoot
framebuffer is, the stage `panel` line of the A1 run says.
Today: stage 1 draws its console on it
(`fbcon.rs`) and hands it to the kernel in the loader handoff, Reserved in
the memory map of the handoff: BGRX at depth 32, XRGB2101010 at depth 30
(`handoff_fb.rs`), which the kernel console packs and draws
(`kernel_core/init/framebuffer/packing.rs`). Missing: a run on the M5.
