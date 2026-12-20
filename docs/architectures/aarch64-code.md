# aarch64: what exists and where a boot stops

The modules of the aarch64 backend, and the point where a boot stops today.

## What exists

`src/arch/aarch64` holds 618 files and 29617 lines, headers included.

| Module | Size | What it holds |
|---|---|---|
| `abi` ([`src/arch/aarch64/mod.rs:25`](../../src/arch/aarch64/mod.rs#L25 "abi")) | 10 files, 296 lines | the `Aarch64` implementation of `ArchOps` |
| `acpi` ([`src/arch/aarch64/mod.rs:28`](../../src/arch/aarch64/mod.rs#L28 "acpi")) | 39 files, 2106 lines | the Arm ACPI tables parsed from their bytes (MADT, GTDT, SPCR, IORT and more); nothing calls them until a UEFI boot hands the tables over |
| `asm` ([`src/arch/aarch64/mod.rs:31`](../../src/arch/aarch64/mod.rs#L31 "asm")) | 20 files, 1730 lines | `start.S`, the vector table, user entry and resume, FP and SIMD save and restore |
| `boot` ([`src/arch/aarch64/mod.rs:32`](../../src/arch/aarch64/mod.rs#L32 "boot")) | 74 files, 3629 lines | entry, the device tree adapter, `BootInfo`, the memory map, secondary cores, PCI windows, refusals, trap proofs |
| `context` ([`src/arch/aarch64/mod.rs:35`](../../src/arch/aarch64/mod.rs#L35 "context")) | 16 files, 860 lines | first entry to EL0, saving and resuming user frames, the kernel-side switch context |
| `cpu` ([`src/arch/aarch64/mod.rs:36`](../../src/arch/aarch64/mod.rs#L36 "cpu")) | 28 files, 1158 lines | barriers, feature registers, MPIDR affinity, interrupt masking, wait for event |
| `cpu_random` ([`src/arch/aarch64/mod.rs:37`](../../src/arch/aarch64/mod.rs#L37 "cpu_random")) | 3 files, 136 lines | RNDR and RNDRRS from FEAT_RNG |
| `dma` ([`src/arch/aarch64/mod.rs:38`](../../src/arch/aarch64/mod.rs#L38 "dma")) | 3 files, 96 lines | the 2 MiB non-cacheable block cut from the low DMA pool, and whether the PCI host bridge snoops the CPU caches |
| `exceptions` ([`src/arch/aarch64/mod.rs:39`](../../src/arch/aarch64/mod.rs#L39 "exceptions")) | 29 files, 1366 lines | the vector install, exception frames, syndrome decoding, the trap contract, fatal paths |
| `firmware` ([`src/arch/aarch64/mod.rs:40`](../../src/arch/aarch64/mod.rs#L40 "firmware")) | 10 files, 468 lines | the VideoCore firmware of the Raspberry Pi through its mailbox: clock rates and the framebuffer |
| `fpu` ([`src/arch/aarch64/mod.rs:41`](../../src/arch/aarch64/mod.rs#L41 "fpu")) | 10 files, 351 lines | lazy FP and SIMD state per task |
| `gic` ([`src/arch/aarch64/mod.rs:42`](../../src/arch/aarch64/mod.rs#L42 "gic")) | 98 files, 4334 lines | GICv2 and GICv3, with the v3 ITS and the v2m MSI frame: distributor, redistributors, ICC registers, SGIs, interrupt handlers including ones bound for capsules |
| `idle_states` ([`src/arch/aarch64/mod.rs:44`](../../src/arch/aarch64/mod.rs#L44 "idle_states")) | 17 files, 811 lines | idle states entered through PSCI CPU_SUSPEND, as the device tree lists them |
| `interrupt_controller` ([`src/arch/aarch64/mod.rs:45`](../../src/arch/aarch64/mod.rs#L45 "interrupt_controller")) | 3 files, 106 lines | the shared IPI interface, carried on GIC SGIs |
| `iommu` ([`src/arch/aarch64/mod.rs:46`](../../src/arch/aarch64/mod.rs#L46 "iommu")) | 41 files, 2168 lines | device DMA confinement, through the SMMUv3 |
| `iort` ([`src/arch/aarch64/mod.rs:47`](../../src/arch/aarch64/mod.rs#L47 "iort")) | 12 files, 689 lines | the Arm IO Remapping Table read into the records the broker takes from a device tree |
| `mmu` ([`src/arch/aarch64/mod.rs:48`](../../src/arch/aarch64/mod.rs#L48 "mmu")) | 59 files, 2970 lines | MAIR, TCR and SCTLR, the boot map, the image map, tables, TLB and TTBR |
| `platform_devices` ([`src/arch/aarch64/mod.rs:50`](../../src/arch/aarch64/mod.rs#L50 "platform_devices")) | 3 files, 125 lines | the device tree platform devices, handed to the broker once it can map registers |
| `psci` ([`src/arch/aarch64/mod.rs:51`](../../src/arch/aarch64/mod.rs#L51 "psci")) | 18 files, 753 lines | PSCI calls: CPU on and off, suspend, system off and reset |
| `rtc` ([`src/arch/aarch64/mod.rs:52`](../../src/arch/aarch64/mod.rs#L52 "rtc")) | 3 files, 93 lines | the PL031 real-time clock |
| `security` ([`src/arch/aarch64/mod.rs:53`](../../src/arch/aarch64/mod.rs#L53 "security")) | 49 files, 2360 lines | pointer authentication, BTI, MTE, speculation barriers and SSBS |
| `smccc` ([`src/arch/aarch64/mod.rs:54`](../../src/arch/aarch64/mod.rs#L54 "smccc")) | 4 files, 159 lines | the SMC Calling Convention: the conduit firmware calls take, and the SMCCC 1.1 workaround discovery |
| `timer` ([`src/arch/aarch64/mod.rs:55`](../../src/arch/aarch64/mod.rs#L55 "timer")) | 38 files, 1466 lines | the generic timer, physical and virtual, deadlines, delays, the preemption tick |
| `uart` ([`src/arch/aarch64/mod.rs:57`](../../src/arch/aarch64/mod.rs#L57 "uart")) | 21 files, 914 lines | the console: PL011, 16550 and the mini UART of the Raspberry Pi |

`aarch64-nonos.json` keeps `cpu` at `generic`, so ordinary code is ARMv8.0, and its `features` add pointer authentication, the speculation barriers, memory tagging and the RNG for the instructions the kernel writes by hand (`aarch64-nonos.json:20-21`). The note on `aarch64-nonos.json` in `mk/20-build.mk` gives the reason for `generic`: naming an architecture version instead would let LLVM put newer instructions into ordinary code, and every hand-written use sits behind an ID register check ([`mk/20-build.mk:1766-1773`](../../mk/20-build.mk#L1766-L1773 "features")). `linker_aarch64.ld` links the image at `0x40080000` on the `virt` board and starts writable data on a 2 MB boundary, so the 2 MB blocks of the boot map can keep text read only and executable (`__kernel_rw_start`, `linker_aarch64.ld:18-41`).

## Where a boot stops today

A boot started without a NONOS loader, as the QEMU `-kernel` starts it, comes up to the kernel check of the bootloader and stops there. `check_bootloader` needs the loader boot-root record and boot trailer, and either a TCG log with a TPM to read or the image of the loader itself (`decide`, [`src/security/boot/loader_check/run.rs:34-55`](../../src/security/boot/loader_check/run.rs#L34-L55 "decide")). With no loader there is none of them, so the verdict is `NoEvidence`, and `refuse_unchecked_loader` starts no userspace ([`src/kernel_core/init/entry/loader_refusal.rs:31-52`](../../src/kernel_core/init/entry/loader_refusal.rs#L31-L52 "refuse_unchecked_loader")). The serial log then ends with:

```
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

The check is never skipped on aarch64. A boot reaches userspace only when a loader hands the kernel its evidence.
