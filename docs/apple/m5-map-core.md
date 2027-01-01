# MacBook Air M5: the core rows

This page covers the rows from the cores to the framebuffer, each with its
ADT nodes, what runs today and what is missing.

**A-CPU.** Ten cores: four performance (macOS: "Super") and six
efficiency ([`sysctl.txt:13`](../hardware/apple-m5-j813-sysctl.txt#L13 "Super")); 24 GiB ([`:3`](../hardware/apple-m5-j813-sysctl.txt#L3 "memsize")); cache line 128 bytes ([`:123`](../hardware/apple-m5-j813-sysctl.txt#L123 "cachelinesize"));
SME, SME2 and SME2p1, with a streaming vector of at most 64 bytes
([`:69`](../hardware/apple-m5-j813-sysctl.txt#L69 "FEAT_SME"), [`:93`](../hardware/apple-m5-j813-sysctl.txt#L93 "sme_max_svl_b"); row A-11). Nodes: `cpus/cpu0@0` to `cpu9@103`
([`adt.tsv:4`](../hardware/apple-m5-j813-adt.tsv#L4 "cpu0"), [`:13`](../hardware/apple-m5-j813-adt.tsv#L13 "cpu9")); `pmgr@70700000` (`pmgr1,t8142`, [`:109`](../hardware/apple-m5-j813-adt.tsv#L109 "pmgr")). Today:
stage 1 reads every core from `cpus` ([`machine.rs:152`](../../nonos-apple-stage1/src/machine.rs#L152 "impl_reg")), starts the waiting
ones through `cpu-impl-reg` and parks them for the kernel
([`start.rs:21`](../../nonos-apple-stage1/src/start.rs#L21 "cpu")), and writes them into the kernel FDT by MPIDR
([`kernel_tree_cpus.rs`](../../nonos-apple-stage1/src/kernel_tree_cpus.rs#L37 "mpidr")); the kernel brings up every core
it is given, names one that does not answer and runs without it ([`start_cpus.rs`](../../src/arch/aarch64/boot/multicore/start_cpus.rs#L53 "wait_for_checkin")). The stage boots whichever core iBoot entered on, which need
not be cpu0. The kernel reads the kind of each core from its affinity
([`core_type.rs`](../../src/arch/aarch64/apple/core_type.rs#L49 "core_type")) and records it where `wake_idle_cpu` offers new work
to an idle performance core first. A secondary takes processes once its own
registers, read back, match the record of the boot CPU
([`record.rs`](../../src/arch/aarch64/user_cpu/record.rs#L109 "refusal")). One that differs, which includes a core of the
other kind with other caches or features, runs no user code and prints what
differs ([`user_setup_aarch64.rs`](../../src/smp/ap/user_setup_aarch64.rs#L18 "differs")). Missing: a run on the machine, which
says whether the two kinds match; a way to keep background work on the efficiency
cores it is offered to first ([`on_cpu_wake.rs`](../../src/process/scheduler/selection/on_cpu_wake.rs#L58 "wake_idle_for")); cluster frequency and idle states, which go through the power
manager and `pmp@70E00000`.

**A-AIC.** Nodes: `aic@71000000` (`aic,3`, 0x1cc000 long, [`adt.tsv:87`](../hardware/apple-m5-j813-adt.tsv#L87 "aic")),
`aic-timebase@81180000` ([`:88`](../hardware/apple-m5-j813-adt.tsv#L88 "aic")). Today: stage 1 accepts `aic,3`
([`machine.rs:125`](../../nonos-apple-stage1/src/machine.rs#L125 "is_compatible")) and hands the kernel its window; `src/arch/aarch64/apple`
drives AIC3 ([`aic.rs`](../../src/arch/aarch64/apple/aic.rs#L17 "AIC")), with the register layout and FIQ sources tested in
`userland/apple_proofs` ([`aic_layout_tests.rs:14`](../../userland/apple_proofs/src/aic_layout_tests.rs#L14 "aic1_counts_come_from_info_alone")).
That layout is the one the node states (stride 0x4a00 a die, ioreg, 2026-12-23), which takes tables of
4096 interrupts ([`aic_layout_tests.rs:62`](../../userland/apple_proofs/src/aic_layout_tests.rs#L62 "the_layout_is_the_one_an_m5_states")).
Every interrupt the ADT names, up to 1614, has a kernel line ([`aic_event.rs:69`](../../src/arch/aarch64/apple/aic_event.rs#L69 "line_of")).
The broker binds, masks and acknowledges a line through the controller in service
([`lines.rs:79`](../../src/arch/aarch64/interrupt_controller/lines.rs#L79 "set_trigger")).
Missing: a run on the machine; the interrupts of devices, which the stage
does not write into the kernel tree. The kernel decodes them as the Asahi
binding writes them, three or four cells ([`aic.rs:44`](../../src/arch/fdt/irq/aic.rs#L44 "aic_irq")).
The boot says once whether a fast IPI reaches each other core
([`reached.rs:40`](../../src/arch/aarch64/interrupt_controller/apple_aic/reached.rs#L40 "say_reached")), names a core at the first shared line it takes
([`first_line.rs:28`](../../src/arch/aarch64/interrupt_controller/apple_aic/first_line.rs#L28 "say_first")), and counts the interrupts firmware gave a route
([`aic_route.rs:39`](../../src/arch/aarch64/apple/aic_route.rs#L39 "routed")); the AIC picks the core for every other.
Seen on a model of ten cores, not on the M5.

**A-DART.** 29 nodes `dart,t8110` (for one, [`adt.tsv:56`](../hardware/apple-m5-j813-adt.tsv#L56 "dart")), one per DMA master, among them
`dart-apcie0@78000000`, `dart-usb0@2F00000`, `dart-usb1@AF00000`,
`dart-mtp@84800000`, `dart-dcp@76340000`, `dart-disp0@76300000`,
`dart-aop@80FC0000`, `dart-sio@95060000`. Today: the t8110 driver
geometry, 16 KiB page tables, reset, attach, TLB flush, retire and fault
read, tested and fuzzed on the host ([dart.md](dart.md)); the DARTs and
their mappers read from the ADT into the tree of the kernel, a device
`iommus` resolved from its `iommu-parent`; the DARTs behind
`memory::iommu` when no SMMU is in service. Missing: a run on the M5.
No DMA device is turned on before it, since DMA goes
through an IOMMU or not at all.

**A-RTK.** The coprocessors are `iop,ascwrap-v6` nodes: `ans@71600000`
([`adt.tsv:125`](../hardware/apple-m5-j813-adt.tsv#L125 "ans")), `smc@7C600000` ([`:128`](../hardware/apple-m5-j813-adt.tsv#L128 "smc")), `mtp@84600000`, `dcp@76E00000`, `aop@80600000`,
`pmp@70E00000`, `sio@95E00000`. Today: the ASC mailbox and RTKit
messages and boot handshake, a session that runs one coprocessor, and the
memory its RTKit asks for given through its IOMMU, tested and fuzzed on
the host ([coprocessors.md](coprocessors.md)). Missing: a coprocessor
started on the M5; this is shared by every row below that names a
coprocessor.

**A-NVMe.** Nodes: `ans@71600000`, `sart-ans@75C50000`
(`sart,coastguard`, [`adt.tsv:127`](../hardware/apple-m5-j813-adt.tsv#L127 "sart")). Today: a driver core that
can only read, held by a model and called by nothing ([ans.md](ans.md)); it
has not run on an M5. Missing: the layout of the SART (the `coastguard`
variant is new to M5 and undocumented), the registers of the M5 ANS, and
the windows of both.
macOS: `AppleANS3CGv2Controller` (IONVMeFamily) over `RTBuddy(ANS2)`, the
APPLE SSD AP1024Z, with the data of the user on namespace `NS_01`
(`IOEmbeddedNVMeBlockDevice`) and the namespaces of the Secure Enclave
(`NS_02`, `NS_03`) beside it; an `NVMeSEPNotifier` is present. The driver
core reads `NS_01` alone and has no command for another namespace.

**A-FB.** iBoot leaves the panel lit and passes the
framebuffer in its boot arguments. The ADT map gives the panel as
2560x1664 and the display service of macOS as 2048x1332; which one iBoot
framebuffer is, the stage `panel` line of the A1 run says
([`survey.rs:30`](../../nonos-apple-stage1/src/survey.rs#L30 "panel")).
Today: stage 1 draws its console on it
([`fbcon.rs:32`](../../nonos-apple-stage1/src/fbcon.rs#L32 "Console")) and hands it to the kernel in the loader handoff, Reserved
in the memory map of the handoff ([`ram_map.rs:51`](../../nonos-apple-stage1/src/ram_map.rs#L51 "Reserved")): BGRX at depth 32,
XRGB2101010 at depth 30 ([`handoff_fb.rs:29`](../../nonos-apple-stage1/src/handoff_fb.rs#L29 "depth")), which the kernel console packs
and draws ([`packing.rs:54`](../../src/kernel_core/init/framebuffer/packing.rs#L54 "Xrgb2101010")). Missing: a run on the M5.
