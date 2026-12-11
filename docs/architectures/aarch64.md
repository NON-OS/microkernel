# aarch64

What exists of the aarch64 port of NONOS, how to build it and boot it under QEMU, and what is missing before it is a system you can install.

## Status

aarch64 is a preview. The kernel builds only with the `nonos-arch-preview` feature, which `compile_error!` demands for every architecture but x86_64 (`src/lib.rs:28-35`). It targets QEMU `virt` board. The NONOS UEFI loader builds for it (below), but no release image carries it, and it has not been tested on real hardware in this release. CI builds it and boot-tests it on every pull request: `ci.yml` runs on each `pull_request` and calls both aarch64 workflows (`.github/workflows/ci.yml:7-35`). Whether those jobs pass at this commit is not recorded here.

The missing pieces below are read from the code. No page here gives a date for them.

## Build and boot under QEMU

```
make nonos-mk-arm
make nonos-mk-arm-run
```

Not tested in this release.

- Outside the shell of the flake, a `nonos-mk-*` target enters `nix develop` first, so these need nothing but Nix (`NONOS_IN_FLAKE`, `Makefile:144-147`).
- `nonos-mk-arm` builds the kernel with `ARM_KERNEL_BUILD_FLAGS` and the `microkernel-core` and `nonos-arch-preview` features, and sets `NONOS_USER_TARGET` so the kernel embeds [capsules](../overview/glossary-boot-root-record.md#capsule) built for `aarch64-nonos-user` (`mk/20-build.mk:856-862`).
- The build signs the embedded manifest with an Ed25519 seed. When the file named by `SIGNING_KEY` does not exist, make writes 32 random bytes there first (`mk/10-qemu.mk:163-167`). That seed is for local images only.
- `nonos-mk-arm-run` boots the ELF with `ARM_QEMU_FLAGS`: `-M virt,gic-version=3 -cpu max -m 512 -nographic -serial mon:stdio -device virtio-rng-pci` (`mk/20-build.mk:885-901`). The comment above it gives the reasons: the kernel drives a GICv3 and `virt` defaults to a GICv2, `-cpu max` makes the feature-guarded paths run, and the RNG refuses to seed without an entropy device.

The kernel lands at `target/aarch64-nonos/release/nonos-kernel`. `tools/arm_kernel_report.py` reads it without a cross toolchain and prints its ELF header, segments, section sizes, symbols, the entry path from `_start` to `microkernel_main`, and the capsules built for `aarch64-nonos-user` (`report_entry_path`, `tools/arm_kernel_report.py:284-299`).

```
python3 tools/arm_kernel_report.py --fast
```

With no kernel built, it says so, prints `build one with: make nonos-mk-arm` and exits with status 1 (`KERNEL`, `tools/arm_kernel_report.py:370-374`).

### The desktop

`nonos-mk-arm-gui` builds the desktop base capsules for `aarch64-nonos-user` and a kernel with `microkernel-desktop-base` (`NONOS_USER_TARGET`, `mk/20-build.mk:1171-1182`). `nonos-mk-arm-gui-run` boots it with `ARM_GUI_QEMU_FLAGS`: a virtio GPU, keyboard, tablet and RNG, and 2048 MB (`mk/20-build.mk:926-937`). The kernel gets no device tree on this path either, so it uses its 512 MB default rather than the 2048 MB QEMU provides; the list at the end of this page says why. No CI job boots the desktop, and this release has not tested it.

```
make nonos-mk-arm-gui-run
```

Not tested in this release.

## What CI checks

- `ci-build-aarch64.yml` builds through `nonos-mk-arm` and checks the result is a loadable AArch64 kernel: a static executable whose entry is `_start`, the entry in an executable `PT_LOAD`, no segment both writable and executable, and the manifest and signature sections present (`.github/workflows/ci-build-aarch64.yml:3-12`).
- `ci-boot-aarch64.yml` boots fourteen cells under QEMU `virt` with a GICv3 and `-cpu max`, emulated on an x86_64 runner, and holds each serial log to `scripts/check_aarch64_boot.py`: `trap-sp0`, `trap-kernel-abort`, `high-ram`, `tera-ram`, `apple-aic`, `esp`, `esp-userspace`, `uboot-userspace`, `trap-stack-overflow`, `trap-thread-stack`, `proof-timer-fiq`, `proof-sme`, `proof-sme-nofa64` and `esp-capsules` (the `matrix` in `.github/workflows/ci-boot-aarch64.yml`). The checker also has a `core` cell, which the matrix of the lane does not run; it runs by hand as below.
- The `core` image, booted with `-kernel`, must print the `CORE_MARKERS` in order, `[KSEC] 4/4 sections mapped as declared`, `[NONOS] Core ready` and the two lines of the stop described under [Where a boot stops today](#where-a-boot-stops-today), and none of the `NEVER` lines (`scripts/check_aarch64_boot.py:87-91`). `NEVER` includes `[UKERNEL] Entering userspace` and `[INIT] Starting`: a boot without a loader that started userspace would have skipped the check of the bootloader.
- The `trap-sp0` and `trap-kernel-abort` images are built with the `nonos-trap-proof-sp0` and `nonos-trap-proof-kernel-abort` features, each of which compiles one deliberate exception into the boot path, `sp_el0_vector` or `kernel_data_abort`; no profile enables either (`src/arch/aarch64/boot/trap_proof.rs:17-59`). Each must print the `[TRAP]` line the architecture defines for it, such as `SP0_ESR` 0xF2005350 for the breakpoint that `BRK_5350` encodes (`scripts/check_aarch64_boot.py:127-131`).
- The `high-ram` cell boots the core image the way m1n1 boots it on Apple silicon, whose RAM starts above 4 GiB: The device tree of QEMU with its memory rewritten to start at 4 GiB, the Image at `HIGH_KERNEL` (0x1_0008_0000), and a stub at the reset vector that enters it at EL2 with the MMU off and the tree in `x0` (`m1n1_stub`). The kernel must still run from TTBR1 and print `[KSEC] 4/4 sections mapped as declared` (`HIGH_MARKERS`, `HIGH_NEVER`).
- The `tera-ram` cell does the same with RAM only from 1 TiB (`TERA_RAM_BASE`, 0x100_0000_0000), where the M3 of Apple and later start it; the device tree of an M5 gives that `dram-base`. QEMU is given enough RAM to reach past it, 1040 GiB from a sparse file, so the runner allocates only what the kernel touches, and the tree declares 8 GiB from 1 TiB with the Image and tree inside it (`tera_args`). That is past the 512 GiB one level 0 entry spans: the kernel must map it in both the identity and direct maps, each 512 GiB of physical address space under its own level 0 entry (`src/arch/aarch64/mmu/l1_span.rs`), run from TTBR1 and reach the core markers, and never run out of tables (`TERA_MARKERS`, `TERA_NEVER`).
- The `esp` cell builds through `nonos-mk-arm-esp` and lets edk2 boot the result, as under [Booting from the NONOS loader](#booting-from-the-nonos-loader). The kernel must print `HANDOFF`, that it took the handoff of the loader with its signature verified, before the core markers, and no `[FATAL]` line from the loader may appear (`ESP_MARKERS`, `ESP_NEVER`).
- The `apple-aic` cell boots the core image with the device tree of QEMU, its GICv3 node rewritten as an Apple AIC3 at the same address (`aic_args`, through `scripts/fdt_tree.py`): `apple,t8142-aic3`, the bindings of a name Linux do not list, then the `apple,t8122-aic3` fallback every AIC3 carries, with the `core` and `event` windows and three interrupt cells. the generic ECAM host of the virt is left out, as an Apple tree has none: The PCIe of Apple is `apple,pcie`, which the kernel does not parse, and virt host routes its INTx to the node that is now an AIC. The kernel finds AICs by their generic names (`src/arch/fdt/find/aic`) and must name what it found, `[DT] Apple AIC3` with both windows, then move to TTBR1 with the windows mapped and probe the AIC (`src/arch/aarch64/interrupt_controller/apple_aic.rs`). What it reads at the core window is virt GIC distributor, whose INFO3 slot is zero, so it must refuse those counts as no AIC, and never bring an AIC up on them, fault, or report the tree as having no interrupt controller (`AIC_MARKERS`, `AIC_NEVER`). The driver behind the probe is tested on the host against a model AIC (`userland/apple_proofs`). Nothing here has run on Apple hardware.
- The `esp-userspace` cell builds the same ESP after `nonos-ci/scratch-trust-bootstrap.sh` has made keys for the runner, the device policy key among them, so the ESP also carries the loader trailer and a boot-root record the kernel trusts (below). The kernel must admit the loader, enter userspace and print `[INIT] Starting` and `[INIT] Capsules spawned`, with no trap, refusal or stop at the check on the way (`USER_MARKERS`, `USER_NEVER`).
- The `trap-stack-overflow` image is built with `nonos-trap-proof-stack-overflow` and booted on four CPUs. CPU 1 recurses until its stack runs out, then the boot CPU, whose stack is that of the one below CPU 1, says it came through and does the same (`overflow_this_stack`, `overflow_after_cpu1`, `src/arch/aarch64/boot/trap_proof.rs:75-118`). The log must hold exactly two stack overflow reports, CPU 1 then those of CPU 0, each on that CPU slot of the stack window with its fault address and SP in the unmapped half below the stack (`judge_overflow`, `scripts/check_aarch64_boot.py:250-286`).
- The `trap-thread-stack` image is built with `nonos-trap-proof-thread-stack`. Once the frame allocator is up, the boot CPU takes two thread stacks from the stack window, writes the first, frees it and checks with `AT S1E1R` that neither of its ends still translates, then recurses on the second (`thread_stack_overflow`, `src/arch/aarch64/boot/trap_proof.rs`). The log must show both stacks in thread slots, the first freed and gone, and one stack overflow report on the second (`judge_thread_stack`).
- The `proof-timer-fiq` image is built with `nonos-proof-timer-fiq` and booted on four CPUs. Each CPU moves the PPI of the timer to Group 0 (`move_to_group0_here`, `src/arch/aarch64/gic/enable.rs`), which a GICv3 with one security state signals to EL1 as an FIQ, and the FIQ vectors serve it like an IRQ (`src/arch/aarch64/exceptions/handlers/fiq.rs`). CPUs 1 to 3, idle once up, must each report a hundred ticks taken that way, and the boot must reach the core markers (`judge_timer_fiq`).
- The `uboot-userspace` cell boots the `esp-userspace` ESP with U-Boot `qemu_arm64` build as the firmware instead of edk2, the ESP on a virtio disk, which is the UEFI that m1n1 hands over to on Apple silicon. U-Boot banner must come first and the boot must then make every claim `esp-userspace` makes (`UBOOT_MARKERS`). The flake builds that U-Boot, `.#uboot-qemu-arm64` on Linux hosts, and the job of only this cell builds it. This covers the chain after m1n1 under QEMU; nothing in it has run on Apple hardware.
- The `esp-capsules` cell builds that ESP with the capsules of `ARM_CAPSULES` naming init, so each is built for `aarch64-nonos-user`, signed and enrolled on the runner and carried by the kernel. The kernel must verify and spawn ramfs, keyring, entropy, crypto and vfs in turn and say so for each, report none as not built in, and run no stack out. The kernel is built with `capsule-serial-debug` too (`ARM_KERNEL_EXTRA_FEATURES`), so init then runs proof_io, whose line must say the proof of the syscall boundary passed (`SYSCALL_PROOF`, `CAPSULE_MARKERS`, `CAPSULE_NEVER`). proof_io then holds SME at EL0 across yields, the kernel `[SME] svl=` line at the first open, the classes of Tide declared from the hwcap words, and the cost of a syscall and a yield from EL0, `[BENCH-EL0]` last ([SME](../apple/sme.md)).
- The `proof-sme` image holds the kernel SME save and restore: Z, P, ZA, ZT0 and FPSR across a round trip, two slots through the halves of the switch, each with its own TPIDR2_EL0, a slot redirected mid-SME through a thread redirect delivery and op 2 halves, back byte for byte after a handler used SME, and a thread marked mid-SME through the redirect slots, whose handler finds TPIDR2_EL0, FPSR, FPCR and Q 0 and uses SME, and which gets back Z, P, ZA, ZT0 with SME2, Q, SVCR, FPSR, FPCR and TPIDR2_EL0 after op 2 (`make nonos-mk-arm-proof-sme`, then `python3 scripts/check_aarch64_boot.py --cell proof-sme --elf target/aarch64-nonos/release/nonos-kernel`).

- The `apple-stage1` job builds the NONOS first stage for Apple silicon (`nonos-apple-stage1`) and boots it under QEMU as iBoot would, an Apple device tree and boot arguments in RAM and the raw image entered at EL2 0x800 in, at three 16 KiB-aligned load addresses in RAM from 1 TiB, one above the top_of_kernel_data of iBoot, each with HCR_EL2.E2H clear and set (`scripts/check_apple_stage1.py`). It must turn its identity map on and off again, place the arena of its heap on the first 16 KiB page from top_of_kernel_data clear of its own image, write the device tree of the kernel as it was given and stop for want of a kernel, and must not run when loaded off a 16 KiB boundary. Carrying a test kernel enrolled, signed and attested with keys made for that run, it must check it as the aarch64 loader would and admit it (0x58), and refuse each of ten mutants at its own stop: the kernel, either signature, either signer, the bundle, the footer, the proof, a missing proof, a length past what iBoot loaded. Nothing of it has run on Apple hardware.

The checker tests itself without QEMU:

```
python3 scripts/check_aarch64_boot.py --self-test
```

On this tree it answers that 114 bad logs were rejected and 20 good ones accepted. The `core` cell runs by hand with `--cell core --elf target/aarch64-nonos/release/nonos-kernel`.

## Boot path

```mermaid
flowchart LR
    S[_start] --> E[kernel_entry]
    E --> D[dtb_adapter]
    D --> I[init]
    I --> H[KernelHandoff]
    H --> K[microkernel_init]
    K --> M[microkernel_main]
```

- `_start` drops from EL2 to EL1 when entered at EL2, resets SCTLR_EL1 with the MMU and caches off, parks every core but the first in `wfe`, clears BSS, turns on FP and SIMD in CPACR_EL1, installs VBAR_EL1 and calls `kernel_entry` with the device tree pointer from x0 (`src/arch/aarch64/asm/start.S:13-77`).
- `kernel_entry` opens the PL011 console on its default base, fills `BootInfo` through `dtb_adapter`, runs `init`, and says on the console when it found no usable device tree and assumed QEMU `virt` (`src/arch/aarch64/boot/entry.rs:32-69`).
- It then arms the bootstrap heap and builds a `KernelHandoff`, so from `microkernel_init` and `microkernel_main` on the kernel runs the same code x86_64 runs (`src/arch/aarch64/boot/entry.rs:76-80`). [Boot handoff](../kernel/boot-handoff.md) explains the [handoff](../overview/glossary-amnesic-boot.md#handoff).
- `init` brings up the console and the CPU, latches the CPU list, publishes the PCI windows and the RTC base, installs the vectors, runs `security::init_all`, `init_mmu`, `init_gic` and the timer, starts the other cores, and unmasks interrupts last (`src/arch/aarch64/boot/init.rs:20-81`).

`init` stops the boot through `refuse` when `security::init_all` fails (`src/arch/aarch64/boot/init.rs:53-55`), when the device tree names a GIC other than v3 (`src/arch/aarch64/boot/init.rs:57-59`) and when the timer tick cannot be installed, for example with no timer interrupt id (`install_on_cpu`, `src/arch/aarch64/timer/preemption/install.rs:23-32`). `security::init_all` turns on pointer authentication, BTI, memory tagging and the speculation mitigations (`init_pac`, `src/arch/aarch64/security/init_all.rs:22-28`), each feature only where the ID registers report it, as `has_feature` does for pointer authentication (`src/arch/aarch64/security/pac/init.rs:24-27`). Each secondary core runs `security::init_all` again as it starts, and stops the same way when it fails (`aarch64_ap_entry`, `src/arch/aarch64/boot/multicore/ap_entry.rs:30-35`). The speculation barrier runs on every CPU whatever the ID registers say: `sb` where the CPU has it, `dsb sy` then `isb` where it does not (`speculative_barrier`, `src/arch/aarch64/security/spectre/barrier.rs:33-46`).

The generic timer ticks every 10 ms and each tick calls the shared scheduler `tick` (`TICK_PERIOD_NS`, `src/arch/aarch64/timer/preemption/handler.rs:20-25`). Page descriptors keep execution from crossing privilege: `execute_never` sets PXN on every user page and UXN on every kernel page, whatever the caller asked (`src/arch/paging/descriptor/aarch64/build.rs:53-63`).

## What exists

`src/arch/aarch64` holds 618 files and 29617 lines, headers included.

| Module | Size | What it holds |
|---|---|---|
| `abi` (`src/arch/aarch64/mod.rs:22`) | 10 files, 296 lines | the `Aarch64` implementation of `ArchOps` |
| `acpi` (`src/arch/aarch64/mod.rs:25`) | 39 files, 2106 lines | the ACPI tables of Arm parsed from their bytes (MADT, GTDT, SPCR, IORT and more); nothing calls them until a UEFI boot hands the tables over |
| `asm` (`src/arch/aarch64/mod.rs:26`) | 20 files, 1730 lines | `start.S`, the vector table, user entry and resume, FP and SIMD save and restore |
| `boot` (`src/arch/aarch64/mod.rs:27`) | 74 files, 3629 lines | entry, the device tree adapter, `BootInfo`, the memory map, secondary cores, PCI windows, refusals, trap proofs |
| `context` (`src/arch/aarch64/mod.rs:29`) | 16 files, 860 lines | first entry to EL0, saving and resuming user frames, the kernel-side switch context |
| `cpu` (`src/arch/aarch64/mod.rs:30`) | 28 files, 1158 lines | barriers, feature registers, MPIDR affinity, interrupt masking, wait for event |
| `cpu_random` (`src/arch/aarch64/mod.rs:31`) | 3 files, 136 lines | RNDR and RNDRRS from FEAT_RNG |
| `dma` (`src/arch/aarch64/mod.rs:32`) | 3 files, 96 lines | the 2 MiB non-cacheable block cut from the low DMA pool, and whether the PCI host bridge snoops the caches of the CPU |
| `exceptions` (`src/arch/aarch64/mod.rs:33`) | 29 files, 1366 lines | the vector install, exception frames, syndrome decoding, the trap contract, fatal paths |
| `firmware` (`src/arch/aarch64/mod.rs:34`) | 10 files, 468 lines | the VideoCore of the Raspberry Pi firmware through its mailbox: clock rates and the framebuffer |
| `fpu` (`src/arch/aarch64/mod.rs:35`) | 10 files, 351 lines | lazy FP and SIMD state per task |
| `gic` (`src/arch/aarch64/mod.rs:36`) | 98 files, 4334 lines | GICv2 and GICv3, with the v3 ITS and the v2m MSI frame: distributor, redistributors, ICC registers, SGIs, interrupt handlers including ones bound for capsules |
| `idle_states` (`src/arch/aarch64/mod.rs:37`) | 17 files, 811 lines | idle states entered through PSCI CPU_SUSPEND, as the device tree lists them |
| `interrupt_controller` (`src/arch/aarch64/mod.rs:38`) | 3 files, 106 lines | the shared IPI interface, carried on GIC SGIs |
| `iommu` (`src/arch/aarch64/mod.rs:39`) | 41 files, 2168 lines | device DMA confinement, through the SMMUv3 |
| `iort` (`src/arch/aarch64/mod.rs:40`) | 12 files, 689 lines | the IO of Arm Remapping Table read into the records the broker takes from a device tree |
| `mmu` (`src/arch/aarch64/mod.rs:41`) | 59 files, 2970 lines | MAIR, TCR and SCTLR, the boot map, the image map, tables, TLB and TTBR |
| `platform_devices` (`src/arch/aarch64/mod.rs:43`) | 3 files, 125 lines | the platform devices of the device tree, handed to the broker once it can map registers |
| `psci` (`src/arch/aarch64/mod.rs:44`) | 18 files, 753 lines | PSCI calls: CPU on and off, suspend, system off and reset |
| `rtc` (`src/arch/aarch64/mod.rs:45`) | 3 files, 93 lines | the PL031 real-time clock |
| `security` (`src/arch/aarch64/mod.rs:46`) | 49 files, 2360 lines | pointer authentication, BTI, MTE, speculation barriers and SSBS |
| `smccc` (`src/arch/aarch64/mod.rs:47`) | 4 files, 159 lines | the SMC Calling Convention: the conduit firmware calls take, and SMCCC 1.1 workaround discovery |
| `timer` (`src/arch/aarch64/mod.rs:48`) | 38 files, 1466 lines | the generic timer, physical and virtual, deadlines, delays, the preemption tick |
| `uart` (`src/arch/aarch64/mod.rs:50`) | 21 files, 914 lines | the console: PL011, 16550 and the mini UART of the Raspberry Pi |

`aarch64-nonos.json` keeps `cpu` at `generic`, so ordinary code is ARMv8.0, and its `features` add pointer authentication, the speculation barriers, memory tagging and the RNG for the instructions the kernel writes by hand (`aarch64-nonos.json:20-21`). The note on `aarch64-nonos.json` in `mk/20-build.mk` gives the reason for `generic`: naming an architecture version instead would let LLVM put newer instructions into ordinary code, and every hand-written use sits behind an ID register check (`mk/20-build.mk:836-843`). `linker_aarch64.ld` links the image at `0x40080000` on the `virt` board and starts writable data on a 2 MB boundary, so the 2 MB blocks of the boot map can keep text read only and executable (`__kernel_rw_start`, `linker_aarch64.ld:18-41`).

## Where a boot stops today

A boot started without a NONOS loader, as QEMU `-kernel` starts it, comes up to the kernel check of the bootloader and stops there. `check_bootloader` needs the loader boot-root record and boot trailer, and either a TCG log with a TPM to read or the image of the loader (`decide`, `src/security/boot/loader_check/run.rs:30-55`). With no loader there is none of them, so the verdict is `NoEvidence`, and `refuse_unchecked_loader` starts no userspace (`src/kernel_core/init/entry/loader_refusal.rs:31-54`). The serial log then ends with:

```
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

The check is never skipped on aarch64. A boot reaches userspace only when a loader hands the kernel its evidence.

## Booting from the NONOS loader

`nonos-bootloader` builds for `aarch64-unknown-uefi`. The loader verifies the kernel as it does on x86_64, then leaves UEFI by the arm64 boot protocol:
- It takes the device tree from the UEFI configuration table (`device_tree`, `nonos-bootloader/src/arch/aarch64/dtb.rs`). Firmware that publishes ACPI and no tree, as AAVMF does on `virt` unless started with `acpi=off`, is refused: the loader says why on the console and halts, since the kernel takes its platform from the tree (`refuse_no_tree`, `nonos-bootloader/src/handoff/exit/no_tree.rs`).
- It places the kernel, a self-relocating ET_DYN, in a 2 MiB aligned block at its link offset, across the size its arm64 Image header claims, so the boot stack past the last segment is the kernel (`place_image`, `nonos-bootloader/src/loader/core/exec/placement.rs`; `footprint`, `footprint.rs`). Anything else, an ET_EXEC or an image linked high, and an image with no Image header, is refused rather than moved (`route` and `footprint_rule`, `image_rules.rs`).
- After `ExitBootServices` it cleans its own allocations and the tree to the point of coherency by address (`clean_handed_over`, `nonos-bootloader/src/arch/aarch64/exit/clean.rs`), then masks interrupts, turns the data cache off, cleans every cache level by set and way with a barrier after each level, turns the MMU and instruction cache off and branches with `x0` the tree and `x1` the handoff (`nonos-bootloader/src/arch/aarch64/asm/`).
- Its entropy needs the UEFI RNG protocol or RNDR, or it refuses the boot (`strong_enough`, `nonos-bootloader/src/entropy/strong_rule.rs`).

The kernel takes the handoff in `x1` beside the tree in `x0` (`src/arch/aarch64/boot/loader/`). The handoff is the same `BootHandoffV1` as those of x86_64; it is copied while the MMU is off and installed through the same checks, and a non-zero `x1` that is not a whole, current handoff refuses the boot. With a handoff, free RAM comes from the EFI map of the loader: Conventional memory only, as on x86_64, and of that only write-back memory not set aside for a specific purpose. The tree calls RAM available that the handoff, the map and the runtime services still hold. Each free run is then held inside the RAM of the tree, which is what the direct map covers, and below where the direct map stops (`ram`, `src/arch/aarch64/boot/memory/ram.rs`; `within`, `clip.rs`). The TPM driver of the kernel reads its register window from the tree `tcg,tpm-tis-mmio` node (`src/arch/fdt/find/tpm/`), and the loader uses only the firmware TCG2 protocol on Arm.

Under QEMU with AAVMF (`-M virt,gic-version=3,acpi=off -cpu max`), with throwaway keys, the serial log reads:

```
  [CRYPTO] Ed25519 verify ....................... [PASS]
  [CRYPTO] ML-DSA-65 verify .................... [PASS]
[NONOS] dtb at 0x0000000047EF6000
[BOOT] NONOS loader handoff taken: kernel verified=1 secure boot=0
[MEM] phys init OK
[NONOS] Core ready
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

That boot had no boot-root record, which only a policy key signs, so it stops at the same check. `nonos-mk-arm-esp` packs one when it can: it enrolls the aarch64 loader under a root of its own beside the build, then takes the record from `ARM_BOOT_ROOT_APPROVAL` when a maintainer has signed one for that root, or has the device policy key at `DEVICE_POLICY_KEY` sign it, and puts both where the loader reads them, `\EFI\nonos\bootloader.trailer` and `\EFI\nonos\boot_root.approval` (`nonos-mk-arm-boot-evidence`, `mk/20-build.mk`). With neither, the ESP is as above. With a scratch policy key the kernel was built with, the same boot goes on:

```
[BOOT-ATTEST] bootloader self-reported, not measured: enrolled, epoch 1
[UKERNEL] Creating init
[UKERNEL] Entering userspace
[INIT] Starting
[INIT] Capsules spawned
```

The core profile starts no capsules, so each of init says it is not built into this kernel. `ARM_CAPSULES` names capsules for the kernel to carry: `nonos-mk-arm` builds, signs and enrolls each for `aarch64-nonos-user` first, then builds the kernel with their `nonos-capsule-<slug>` features under `nonos-production` (`mk/20-build.mk`).

Three targets build and boot this chain:

```
make nonos-mk-arm-bootloader ARM_KERNEL_ATTEST_ROOT_BIN=<root>
make nonos-mk-arm-esp
make nonos-mk-arm-esp-run
```

- `nonos-mk-arm-bootloader` builds the loader for `aarch64-unknown-uefi` with the x86_64 loader keys, flags and default policy. The loader refuses every kernel when its attestation root is zero, in every policy (`handle_failed_attestation`), so `ARM_KERNEL_ATTEST_ROOT_BIN` names the enrolled root of an aarch64 kernel; the x86_64 root is never used for it.
- `nonos-mk-arm-esp` builds the kernel, enrolls a copy of its ELF with `nonos-stark-enroll`, signs that copy with `sign-kernel`, embeds the trailer and builds the loader against the root, all with the tools of the x86_64 chain. It lays out `target/esp-aarch64` with `EFI/Boot/BOOTAA64.EFI` and `EFI/nonos/kernel.bin`.
- `nonos-mk-arm-esp-run` boots that ESP with `acpi=off`, four CPUs and the aarch64 firmware of edk2, which the shell names of the flake in `AAVMF` and `AAVMF_VARS`.

## Measured under QEMU

The `esp-capsules` cell, built and booted from the repository root with
throwaway keys (`nonos-ci/setup-signing-key.sh`, then
`nonos-ci/scratch-trust-bootstrap.sh`):

```
make nonos-mk-arm-esp SIGNING_KEY=.keys/signing_key_v1.bin \
    ARM_CAPSULES="proof-io ramfs keyring entropy crypto vfs" \
    ARM_KERNEL_EXTRA_FEATURES=capsule-serial-debug
python3 scripts/check_aarch64_boot.py --cell esp-capsules \
    --elf target/aarch64-nonos/release/nonos-kernel --esp target/esp-aarch64 \
    --firmware /usr/share/AAVMF/AAVMF_CODE.fd --vars /usr/share/AAVMF/AAVMF_VARS.fd
```

Under QEMU 8.2 TCG on an x86_64 host, the line read of proof_io:

```
[BENCH-EL0] syscall 23872 ns, yield 69414 ns, 2000 calls each, counter 62500000 Hz
```

These are emulator figures: they show the path works end to end and
bound nothing on hardware.

### The proving step cost

The same build proves the six capsules, the kernel and the loader with
`nonos-stark-enroll`, two proofs at a time. Measured on an x86_64 host
with 4 vCPUs and 15 GB of RAM, at commit d2795891c7, from a clean
checkout: wall time from the tool `progress:` lines and from each call,
peak resident memory from each call `getrusage(RUSAGE_CHILDREN)`.

| Proved | Proofs | Wall time | Peak RSS |
|---|---|---|---|
| capsules | 6, two at a time | 384 s, each about 2 m 10 s | 2510 MiB, about 1.25 GiB a proof |
| kernel | 1 | 77 s | 1343 MiB |
| loader | 1 | 94 s | 1375 MiB |
| all | 8 | 555 s | 2510 MiB |

Checking a proof takes at most 0.1 s and 31 MiB. The capsule stage
grows with the number of capsules, by about 2 m 10 s for each two.

## What is missing

- A sealed image. `nonos-mk-arm-esp` lays out an ESP and `nonos-mk-arm-esp-run` boots it (above), but the Nix image build makes the x86_64 kernel and loader only (`tools/nix/image.nix`), the profiles carry no architecture (`tools/nix/config.nix`), and `tools/nonos_qemu` starts only x86_64 machines. So `make dev-image` has no aarch64 profile, and no maintainer has signed a boot-root record for an aarch64 loader: only a scratch key admits one.
- Booting from ACPI alone. Servers built to SBSA publish ACPI and no device tree, and the kernel reads its platform only from a tree.
- The capsules that link the std platform layer in the desktop (`DESKTOP_STD_TOOL_ARTIFACTS`, `mk/20-build.mk`). They build for `aarch64-nonos-user`: the layer reaches the kernel through one file per the registers of the architecture (`toolchain/nonos-std/sys/pal/nonos/trap.rs`). The arm desktop does not carry them, and none has run on aarch64.
- Checks for every profile. The flake `profileChecks` type-check each profile against `x86_64-nonos.json` only (`tools/nix/checks.nix`).

Tested on the host, and not held by a boot cell of their own: the SMMUv3
(`src/arch/aarch64/iommu/smmu`), PAN on every CPU that has it
(`src/arch/aarch64/security/pan.rs`), TLS through `tpidr_el0`, kept per
thread (`src/arch/aarch64/context/tls.rs`), and GICv2.

## See also

- [Architectures](README.md)
- [x86_64](x86_64.md)
- [riscv64](riscv64.md)
- [Boot handoff](../kernel/boot-handoff.md)
- [IOMMU](../kernel/iommu.md)
- [Make targets](../build/make-targets.md)
