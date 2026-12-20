# aarch64: what exists and where a boot stops

The modules of the aarch64 backend, and the point where a boot stops today.

## What exists

`src/arch/aarch64` holds 726 tracked files and 41417 lines, headers included (`git ls-files`, counted 2026-12-20).

| Module | Size | What it holds |
|---|---|---|
| `abi` ([`src/arch/aarch64/mod.rs:25`](../../src/arch/aarch64/mod.rs#L25 "abi")) | 10 files, 332 lines | the `Aarch64` implementation of `ArchOps` |
| `acpi` ([`src/arch/aarch64/mod.rs:28`](../../src/arch/aarch64/mod.rs#L28 "acpi")) | 39 files, 2141 lines | the Arm ACPI tables parsed from their bytes (MADT, GTDT, SPCR, IORT and more); nothing calls them until a UEFI boot hands the tables over |
| `apple` ([`src/arch/aarch64/mod.rs:30`](../../src/arch/aarch64/mod.rs#L30 "apple")) | 51 files, 4455 lines | Apple silicon: the AIC interrupt controller, the FIQ sources of each core, and the ASC mailbox and RTKit of the coprocessors |
| `asm` ([`src/arch/aarch64/mod.rs:31`](../../src/arch/aarch64/mod.rs#L31 "asm")) | 21 files, 2099 lines | `start.S`, the vector table, user entry and resume, FP and SIMD save and restore |
| `boot` ([`src/arch/aarch64/mod.rs:32`](../../src/arch/aarch64/mod.rs#L32 "boot")) | 77 files, 4350 lines | entry, the device tree adapter, `BootInfo`, the memory map, secondary cores, PCI windows, refusals, trap proofs |
| `boot_cell` ([`src/arch/aarch64/mod.rs:33`](../../src/arch/aarch64/mod.rs#L33 "boot_cell")) | 1 files, 125 lines | what boot may share before the MMU is on, where an Apple core refuses an atomic read-modify-write on Device memory |
| `constants` ([`src/arch/aarch64/mod.rs:34`](../../src/arch/aarch64/mod.rs#L34 "constants")) | 1 files, 20 lines | the 4 KiB page size and the 32 KiB stack size |
| `context` ([`src/arch/aarch64/mod.rs:35`](../../src/arch/aarch64/mod.rs#L35 "context")) | 16 files, 942 lines | first entry to EL0, saving and resuming user frames, the kernel-side switch context |
| `cpu` ([`src/arch/aarch64/mod.rs:36`](../../src/arch/aarch64/mod.rs#L36 "cpu")) | 25 files, 1268 lines | barriers, feature registers, MPIDR affinity, interrupt masking, wait for event |
| `cpu_random` ([`src/arch/aarch64/mod.rs:37`](../../src/arch/aarch64/mod.rs#L37 "cpu_random")) | 3 files, 136 lines | RNDR and RNDRRS from FEAT_RNG |
| `dma` ([`src/arch/aarch64/mod.rs:38`](../../src/arch/aarch64/mod.rs#L38 "dma")) | 3 files, 99 lines | the 2 MiB non-cacheable block cut from the low DMA pool, and whether the PCI host bridge snoops the CPU caches |
| `exceptions` ([`src/arch/aarch64/mod.rs:39`](../../src/arch/aarch64/mod.rs#L39 "exceptions")) | 31 files, 1694 lines | the vector install, exception frames, syndrome decoding, the trap contract, fatal paths |
| `firmware` ([`src/arch/aarch64/mod.rs:40`](../../src/arch/aarch64/mod.rs#L40 "firmware")) | 10 files, 484 lines | the VideoCore firmware of the Raspberry Pi through its mailbox: clock rates and the framebuffer |
| `fpu` ([`src/arch/aarch64/mod.rs:41`](../../src/arch/aarch64/mod.rs#L41 "fpu")) | 22 files, 1720 lines | lazy FP and SIMD state per task |
| `gic` ([`src/arch/aarch64/mod.rs:42`](../../src/arch/aarch64/mod.rs#L42 "gic")) | 100 files, 4735 lines | GICv2 and GICv3, with the v3 ITS and the v2m MSI frame: distributor, redistributors, ICC registers, SGIs, interrupt handlers including ones bound for capsules |
| `guest` ([`src/arch/aarch64/mod.rs:43`](../../src/arch/aarch64/mod.rs#L43 "guest")) | 5 files, 311 lines | the registers of a hosted guest: what an `svc` from EL0 leaves in the frame, and the parked guest in the order of the arm64 Linux `struct sigcontext` |
| `idle_states` ([`src/arch/aarch64/mod.rs:44`](../../src/arch/aarch64/mod.rs#L44 "idle_states")) | 17 files, 822 lines | idle states entered through PSCI CPU_SUSPEND, as the device tree lists them |
| `interrupt_controller` ([`src/arch/aarch64/mod.rs:45`](../../src/arch/aarch64/mod.rs#L45 "interrupt_controller")) | 12 files, 703 lines | the shared IPI interface, carried on GIC SGIs |
| `iommu` ([`src/arch/aarch64/mod.rs:46`](../../src/arch/aarch64/mod.rs#L46 "iommu")) | 64 files, 3904 lines | device DMA confinement, through the SMMUv3 |
| `iort` ([`src/arch/aarch64/mod.rs:47`](../../src/arch/aarch64/mod.rs#L47 "iort")) | 12 files, 691 lines | the Arm IO Remapping Table read into the records the broker takes from a device tree |
| `mmu` ([`src/arch/aarch64/mod.rs:48`](../../src/arch/aarch64/mod.rs#L48 "mmu")) | 68 files, 3916 lines | MAIR, TCR and SCTLR, the boot map, the image map, tables, TLB and TTBR |
| `pci_intx` ([`src/arch/aarch64/mod.rs:49`](../../src/arch/aarch64/mod.rs#L49 "pci_intx")) | 1 files, 45 lines | legacy PCI INTx, taken from the `interrupt-map` of the device tree and never from config space |
| `platform_devices` ([`src/arch/aarch64/mod.rs:50`](../../src/arch/aarch64/mod.rs#L50 "platform_devices")) | 3 files, 133 lines | the device tree platform devices, handed to the broker once it can map registers |
| `psci` ([`src/arch/aarch64/mod.rs:51`](../../src/arch/aarch64/mod.rs#L51 "psci")) | 18 files, 797 lines | PSCI calls: CPU on and off, suspend, system off and reset |
| `rtc` ([`src/arch/aarch64/mod.rs:52`](../../src/arch/aarch64/mod.rs#L52 "rtc")) | 3 files, 100 lines | the PL031 real-time clock |
| `security` ([`src/arch/aarch64/mod.rs:53`](../../src/arch/aarch64/mod.rs#L53 "security")) | 49 files, 2465 lines | pointer authentication, BTI, MTE, speculation barriers and SSBS |
| `smccc` ([`src/arch/aarch64/mod.rs:54`](../../src/arch/aarch64/mod.rs#L54 "smccc")) | 4 files, 165 lines | the SMC Calling Convention: the conduit firmware calls take, and the SMCCC 1.1 workaround discovery |
| `timer` ([`src/arch/aarch64/mod.rs:55`](../../src/arch/aarch64/mod.rs#L55 "timer")) | 32 files, 1401 lines | the generic timer, physical and virtual, deadlines, delays, the preemption tick |
| `tpm_tree` ([`src/arch/aarch64/mod.rs:56`](../../src/arch/aarch64/mod.rs#L56 "tpm_tree")) | 1 files, 37 lines | the TPM register window as the device tree gives it, read once at boot |
| `uart` ([`src/arch/aarch64/mod.rs:57`](../../src/arch/aarch64/mod.rs#L57 "uart")) | 23 files, 1092 lines | the console: PL011, 16550 and the mini UART of the Raspberry Pi |

`aarch64-nonos.json` keeps `cpu` at `generic`, so ordinary code is ARMv8.0, and its `features` add the speculation barriers, memory tagging and the RNG for the instructions the kernel writes by hand ([`aarch64-nonos.json:20-21`](../../aarch64-nonos.json#L20-L21 "features")). Pointer authentication is left out of them, so that `pac-ret` returns through instructions a Cortex-A72 runs as hints; branch protection comes from a rustflag instead ([`.cargo/config.toml:29`](../../.cargo/config.toml#L29 "branch-protection")). The note on `aarch64-nonos.json` in `mk/20-build.mk` gives the reason for `generic`: naming an architecture version instead would let LLVM put newer instructions into ordinary code, and every hand-written use sits behind an ID register check ([`mk/20-build.mk:1202-1215`](../../mk/20-build.mk#L1202-L1215 "generic")). `linker_aarch64.ld` links the image at `0x40080000` on the `virt` board and starts writable data on a 2 MB boundary, so the 2 MB blocks of the boot map can keep text read only and executable (`__kernel_rw_start`, [`linker_aarch64.ld:22-62`](../../linker_aarch64.ld#L22-L62 "__kernel_rw_start")).

## Where a boot stops today

A boot started without a NONOS loader, as the QEMU `-kernel` starts it, comes up to the kernel check of the bootloader and stops there. `check_bootloader` needs the loader boot-root record and boot trailer, and either a TCG log with a TPM to read or the image of the loader itself (`decide`, [`src/security/boot/loader_check/run.rs:34-55`](../../src/security/boot/loader_check/run.rs#L34-L55 "decide")). With no loader there is none of them, so the verdict is `NoEvidence`, and `refuse_unchecked_loader` starts no userspace ([`src/kernel_core/init/entry/loader_refusal.rs:31-52`](../../src/kernel_core/init/entry/loader_refusal.rs#L31-L52 "refuse_unchecked_loader")). The serial log then ends with:

```
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

The check is never skipped on aarch64. A boot reaches userspace only when a loader hands the kernel its evidence.
