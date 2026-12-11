# aarch64

What exists of the aarch64 port of NONOS, how to build it and boot it under QEMU, and what is missing before it is a system you can install.

## Status

aarch64 is a preview. The kernel builds only with the `nonos-arch-preview` feature, which `compile_error!` demands for every architecture but x86_64 (`src/lib.rs:28-35`). It targets the QEMU `virt` board. The NONOS UEFI loader builds for it (below), but no release image carries it, and it has not been tested on real hardware in this release. CI builds it and boot-tests it on every pull request: `ci.yml` runs on each `pull_request` and calls both aarch64 workflows (`.github/workflows/ci.yml:7-35`). Whether those jobs pass at this commit is not recorded here.

The missing pieces below are read from the code. No page here gives a date for them.

## Build and boot under QEMU

```
make nonos-mk-arm
make nonos-mk-arm-run
```

Not tested in this release.

- Outside the shell of the flake, a `nonos-mk-*` target enters `nix develop` first, so these need nothing but Nix (`NONOS_IN_FLAKE`, `Makefile:94-97`).
- `nonos-mk-arm` builds the kernel with `ARM_KERNEL_BUILD_FLAGS` and the `microkernel-core` and `nonos-arch-preview` features, and sets `NONOS_USER_TARGET` so the kernel embeds [capsules](../overview/glossary-boot-root-record.md#capsule) built for `aarch64-nonos-user` (`mk/20-build.mk:856-862`).
- The build signs the embedded manifest with an Ed25519 seed. When the file named by `SIGNING_KEY` does not exist, make writes 32 random bytes there first ([`mk/10-qemu.mk:171-175`](../../mk/10-qemu.mk#L171-L175 "SIGNING_KEY")). That seed is for local images only.
- `nonos-mk-arm-run` boots the ELF with `ARM_QEMU_FLAGS`: `-M virt,gic-version=3 -cpu max -m 512 -nographic -serial mon:stdio -device virtio-rng-pci` ([`mk/20-build.mk:1105-1121`](../../mk/20-build.mk#L1105-L1121 "SIGNING_KEY")). The comment above it gives the reasons: the kernel drives a GICv3 and `virt` defaults to a GICv2, `-cpu max` makes the feature-guarded paths run, and the RNG refuses to seed without an entropy device.

The kernel lands at `target/aarch64-nonos/release/nonos-kernel`. `tools/arm_kernel_report.py` reads it without a cross toolchain and prints its ELF header, segments, section sizes, symbols, the entry path from `_start` to `microkernel_main`, and the capsules built for `aarch64-nonos-user` (`report_entry_path`, [`tools/arm_kernel_report.py:284-299`](../../tools/arm_kernel_report.py#L284-L299 "report_entry_path")).

```
python3 tools/arm_kernel_report.py --fast
```

With no kernel built, it says so, prints `build one with: make nonos-mk-arm` and exits with status 1 (`KERNEL`, [`tools/arm_kernel_report.py:43-47`](../../tools/arm_kernel_report.py#L43-L47 "KERNEL")).

### The aarch64 machine of nonos-qemu

`nonos-qemu --arch aarch64` boots an ESP directory, such as
`target/esp-aarch64`, on QEMU virt with an SMMUv3 and edk2, a virtio GPU at
1920x1080 (or `--size`), a virtio keyboard and tablet, and the serial
console, QMP socket and display modes of the x86_64 machine, so
`tools/nonos-drive` steps it the same way (`tools/nonos_qemu/arm.py`). Each
virtio device reaches memory through the SMMU, which the kernel brings into
service and confines every device with; a virtio device without
ACCESS_PLATFORM is refused under it. It runs under the emulator on an x86_64
host, and natively where the host is arm64 with KVM or the hypervisor
framework.

An ESP built with the desktop capsules (`ARM_CAPSULES` naming compositor,
wm, desktop-shell, toolkit, the virtio drivers and the apps) boots on it to
`[INIT] Capsules spawned` with `[KSEC] 4/4 sections mapped as declared`, at
1, 2 and 4 GiB. edk2 drives the virtio GPU without a linear framebuffer, so
the loader draws nothing; the virtio-gpu capsule then holds the device and
the compositor draws the boot splash on its scanout, `[DISPLAY] on
driver.virtio_gpu0 1920x1080` and `[SPLASH] up 1920x1080` on the serial
console. The desktop goes no further on this machine, which attaches no disk
that carries the NONOS store.

```
python3 -m unittest tools/nonos_qemu/test_arm.py
```

That test starts the machine on an empty ESP and reads a 1920x1080 frame
back over QMP; it skips where `qemu-system-aarch64` or edk2 for aarch64 is
missing.

### The desktop

`nonos-mk-arm-gui` builds the desktop base capsules for `aarch64-nonos-user` and a kernel with `microkernel-desktop-base` (`NONOS_USER_TARGET`, `mk/20-build.mk:1171-1182`). `nonos-mk-arm-gui-run` boots it with `ARM_GUI_QEMU_FLAGS`: a virtio GPU, keyboard, tablet and RNG, and 2048 MB ([`mk/20-build.mk:1016-1027`](../../mk/20-build.mk#L1016-L1027 "NONOS_USER_TARGET")). The kernel gets no device tree on this path either, so it uses its 512 MB default rather than the 2048 MB QEMU provides; the list at the end of this page says why. No CI job boots the desktop, and this release has not tested it.

```
make nonos-mk-arm-gui-run
```

Not tested in this release.

## What CI checks

- `ci-build-aarch64.yml` builds through `nonos-mk-arm` and checks the result is a loadable AArch64 kernel: a static executable whose entry is `_start`, the entry in an executable `PT_LOAD`, no segment both writable and executable, and the manifest and signature sections present (`.github/workflows/ci-build-aarch64.yml:3-12`).
- `ci-boot-aarch64.yml` boots fourteen cells under QEMU `virt` with a GICv3 and `-cpu max`, emulated on an x86_64 runner, and holds each serial log to `scripts/check_aarch64_boot.py`: `trap-sp0`, `trap-kernel-abort`, `high-ram`, `tera-ram`, `apple-aic`, `esp`, `esp-userspace`, `uboot-userspace`, `trap-stack-overflow`, `trap-thread-stack`, `proof-timer-fiq`, `proof-sme`, `proof-sme-nofa64` and `esp-capsules` (the `matrix` in `.github/workflows/ci-boot-aarch64.yml`). The checker also has a `core` cell, which the matrix of the lane does not run; it runs by hand as below.
- The `core` image, booted with `-kernel`, must print the `CORE_MARKERS` in order, `[KSEC] 4/4 sections mapped as declared`, `[NONOS] Core ready` and the two lines of the stop described under [Where a boot stops today](#where-a-boot-stops-today), and none of the `NEVER` lines ([`scripts/aarch64_boot_checks/core.py:25-26`](../../scripts/aarch64_boot_checks/core.py#L25-L26 "NEVER")). `NEVER` includes `[UKERNEL] Entering userspace` and `[INIT] Starting`: a boot without a loader that started userspace would have skipped the check of the bootloader.
- The `trap-sp0` and `trap-kernel-abort` images are built with the `nonos-trap-proof-sp0` and `nonos-trap-proof-kernel-abort` features. Each compiles one deliberate exception into the boot path, `sp_el0_vector` or `kernel_data_abort`. Release profiles leave both disabled ([`src/arch/aarch64/boot/trap_proof.rs:59-101`](../../src/arch/aarch64/boot/trap_proof.rs#L59-L101 "kernel_data_abort")). Each must print the `[TRAP]` line the architecture defines for it, such as `SP0_ESR` 0xF2005350 for the breakpoint that `BRK_5350` encodes ([`scripts/aarch64_boot_checks/exception_checks.py:24`](../../scripts/aarch64_boot_checks/exception_checks.py#L24 "SP0_ESR")).
- The `high-ram` cell boots the core image the way m1n1 boots it on Apple silicon, whose RAM starts above 4 GiB: The QEMU own device tree with its memory rewritten to start at 4 GiB, the Image at `HIGH_KERNEL` (0x1_0008_0000), and a stub at the reset vector that enters it at EL2 with the MMU off and the tree in `x0` (`m1n1_stub`). The kernel must still run from TTBR1 and print `[KSEC] 4/4 sections mapped as declared` (`HIGH_MARKERS`, `HIGH_NEVER`).
- The `tera-ram` cell does the same with RAM only from 1 TiB (`TERA_RAM_BASE`, 0x100_0000_0000), where the Apple M3 and later start it; the device tree of an M5 gives that `dram-base`. QEMU is given enough RAM to reach past it, 1040 GiB from a sparse file, so the runner allocates only what the kernel touches, and the tree declares 8 GiB from 1 TiB with the Image and tree inside it (`tera_args`). That is past the 512 GiB one level 0 entry spans: the kernel must map it in both the identity and direct maps, each 512 GiB of physical address space under its own level 0 entry (`src/arch/aarch64/mmu/l1_span.rs`), run from TTBR1 and reach the core markers, and never run out of tables (`TERA_MARKERS`, `TERA_NEVER`).
- The `esp` cell builds through `nonos-mk-arm-esp` and lets edk2 boot the result, as under [Booting from the NONOS loader](#booting-from-the-nonos-loader). The kernel must print `HANDOFF`, that it took the loader handoff with its signature verified, before the core markers, and no `[FATAL]` line from the loader may appear (`ESP_MARKERS`, `ESP_NEVER`).
- The `apple-aic` cell boots the core image with the QEMU own device tree, its GICv3 node rewritten as an Apple AIC3 at the same address (`aic_args`, through `scripts/fdt_tree.py`): `apple,t8142-aic3`, a name the Linux bindings do not list, then the `apple,t8122-aic3` fallback every AIC3 carries, with the `core` and `event` windows and three interrupt cells. the generic ECAM host of virt is left out, as an Apple tree has none: The Apple PCIe is `apple,pcie`, which the kernel does not parse, and the virt host routes its INTx to the node that is now an AIC. The kernel finds AICs by their generic names (`src/arch/fdt/find/aic`) and must name what it found, `[DT] Apple AIC3` with both windows, then move to TTBR1 with the windows mapped and probe the AIC ([`src/arch/aarch64/interrupt_controller/apple_aic/setup.rs:37-51`](../../src/arch/aarch64/interrupt_controller/apple_aic/setup.rs#L37-L51 "bring_up")). What it reads at the core window is the GIC distributor of virt, whose INFO3 slot is zero, so it must refuse those counts as the counts of no AIC, and never bring an AIC up on them, fault, or report the tree as having no interrupt controller (`AIC_MARKERS`, `AIC_NEVER`). The driver behind the probe is tested on the host against a model AIC (`userland/apple_proofs`). Nothing here has run on Apple hardware.
- The `esp-userspace` cell builds the same ESP after `nonos-ci/scratch-trust-bootstrap.sh` has made keys for the runner, the device policy key among them, so the ESP also carries the loader trailer and a boot-root record the kernel trusts (below). The kernel must admit the loader, enter userspace and print `[INIT] Starting` and `[INIT] Capsules spawned`, with no trap, refusal or stop at the check on the way (`USER_MARKERS`, `USER_NEVER`).
- The `trap-stack-overflow` image is built with `nonos-trap-proof-stack-overflow` and booted on four CPUs. CPU 1 recurses until its stack runs out, then the boot CPU, whose stack is the one below that of CPU 1, reports the overflow and recurses on its own stack (`overflow_this_stack`, `overflow_after_cpu1`, [`src/arch/aarch64/boot/trap_proof.rs:93-136`](../../src/arch/aarch64/boot/trap_proof.rs#L93-L136 "overflow_after_cpu1")). The log must hold exactly two stack overflow reports, that of CPU 1 then that of CPU 0, each on the slot of that CPU of the stack window with its fault address and SP in the unmapped half below the stack (`judge_overflow`, [`scripts/aarch64_boot_checks/stack_checks.py:40-63`](../../scripts/aarch64_boot_checks/stack_checks.py#L40-L63 "judge_overflow")).
- The `trap-thread-stack` image is built with `nonos-trap-proof-thread-stack`. Once the frame allocator is up, the boot CPU takes two thread stacks from the stack window, writes the first, frees it and checks with `AT S1E1R` that neither of its ends still translates, then recurses on the second (`thread_stack_overflow`, `src/arch/aarch64/boot/trap_proof.rs`). The log must show both stacks in thread slots, the first freed and gone, and one stack overflow report on the second (`judge_thread_stack`).
- The `proof-timer-fiq` image is built with `nonos-proof-timer-fiq` and booted on four CPUs. Each CPU moves the PPI of the timer to Group 0 (`move_to_group0_here`, `src/arch/aarch64/gic/enable.rs`), which a GICv3 with one security state signals to EL1 as an FIQ, and the FIQ vectors serve it like an IRQ (`src/arch/aarch64/exceptions/handlers/fiq.rs`). CPUs 1 to 3, idle once up, must each report a hundred ticks taken that way, and the boot must reach the core markers (`judge_timer_fiq`).
- The `uboot-userspace` cell boots the `esp-userspace` ESP with the U-Boot `qemu_arm64` build as the firmware instead of edk2, the ESP on a virtio disk, which is the UEFI that m1n1 hands over to on Apple silicon. The U-Boot banner must come first and the boot must then make every claim `esp-userspace` makes (`UBOOT_MARKERS`). The flake builds that U-Boot, `.#uboot-qemu-arm64` on Linux hosts, and only the job of this cell builds it. This covers the chain after m1n1 under QEMU; nothing in it has run on Apple hardware.
- The edk2 and U-Boot cells boot `virt` with an SMMUv3 and the RNG and the ESP disk behind it, as `nonos-qemu --arch aarch64` does (`confined_machine` and `esp_disk` in `scripts/aarch64_boot_checks/qemu_args.py`): a kernel built for userspace stops a boot whose device DMA no IOMMU confines (`src/memory/iommu/no_iommu_stop.rs`).
- The `esp-capsules` cell builds that ESP with `ARM_CAPSULES` naming the capsules of init, so each is built for `aarch64-nonos-user`, signed and enrolled on the runner and carried by the kernel. The kernel must verify and spawn ramfs, keyring, entropy, crypto and vfs in turn and say so for each, report none as not built in, and run no stack out. The kernel is built with `capsule-serial-debug` too (`ARM_KERNEL_EXTRA_FEATURES`), so init then runs proof_io, whose line must say the proof of the syscall boundary passed (`SYSCALL_PROOF`, `CAPSULE_MARKERS`, `CAPSULE_NEVER`). proof_io then holds SME at EL0 across yields, the `[SME] svl=` line of the kernel at the first open, the Tide classes declared from the hwcap words, and the cost of a syscall and a yield from EL0, `[BENCH-EL0]` last ([SME](../apple/sme.md)).
- The `proof-sme` image holds the SME save and restore of the kernel: Z, P, ZA, ZT0 and FPSR across a round trip, two slots through the halves of the switch itself, each with its own TPIDR2_EL0, a slot redirected mid-SME through the delivery and op 2 halves of a thread redirect, back byte for byte after a handler used SME, and a thread marked mid-SME through the redirect slots, whose handler finds TPIDR2_EL0, FPSR, FPCR and Q 0 and uses SME, and which gets back Z, P, ZA, ZT0 with SME2, Q, SVCR, FPSR, FPCR and TPIDR2_EL0 after op 2 (`make nonos-mk-arm-proof-sme`, then `python3 scripts/check_aarch64_boot.py --cell proof-sme --elf target/aarch64-nonos/release/nonos-kernel`).

- The `apple-stage1` job builds the NONOS first stage for Apple silicon (`nonos-apple-stage1`) and boots it under QEMU as iBoot would, an Apple device tree and boot arguments in RAM and the raw image entered at EL2 0x800 in, at three 16 KiB-aligned load addresses in RAM from 1 TiB, one above the iBoot top_of_kernel_data, each with HCR_EL2.E2H clear and set (`scripts/check_apple_stage1.py`). It must turn its identity map on and off again, place the arena of its heap on the first 16 KiB page from top_of_kernel_data clear of its own image, write the device tree of the kernel as it was given and stop for want of a kernel, and must not run when loaded off a 16 KiB boundary. Carrying a test kernel enrolled, signed and attested with keys made for that run, it must check it as the aarch64 loader would and admit it (0x58), and refuse each of ten mutants at its own stop: the kernel, either signature, either signer, the bundle, the footer, the proof, a missing proof, a length past what iBoot loaded. Nothing of it has run on Apple hardware.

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

- `_start` drops from EL2 to EL1 when entered at EL2, resets SCTLR_EL1 with the MMU and caches off, parks every core but the first in `wfe`, clears BSS, turns on FP and SIMD in CPACR_EL1, installs VBAR_EL1 and calls `kernel_entry` with the device tree pointer from x0 ([`src/arch/aarch64/asm/start.S:8-72`](../../src/arch/aarch64/asm/start.S#L8-L72 "kernel_entry")).
- `kernel_entry` opens the PL011 console on its default base, fills `BootInfo` through `dtb_adapter`, runs `init`, and says on the console when it found no usable device tree and assumed QEMU `virt` ([`src/arch/aarch64/boot/entry.rs:28-65`](../../src/arch/aarch64/boot/entry.rs#L28-L65 "dtb_adapter")).
- It then arms the bootstrap heap and builds a `KernelHandoff`, so from `microkernel_init` and `microkernel_main` on the kernel runs the same code x86_64 runs ([`src/boot/handoff/kernel_handoff/handoff.rs:30-34`](../../src/boot/handoff/kernel_handoff/handoff.rs#L30-L34 "KernelHandoff")). [Boot handoff](../kernel/boot-handoff.md) explains the [handoff](../overview/glossary-amnesic-boot.md#handoff).
- `init` brings up the console and the CPU, latches the CPU list, publishes the PCI windows and the RTC base, installs the vectors, runs `security::init_all`, `init_mmu`, `init_gic` and the timer, starts the other cores, and unmasks interrupts last ([`src/arch/aarch64/gic/api.rs:35-64`](../../src/arch/aarch64/gic/api.rs#L35-L64 "init_gic")).

`init` stops the boot through `refuse` when `security::init_all` fails ([`src/arch/aarch64/boot/init.rs:42-44`](../../src/arch/aarch64/boot/init.rs#L42-L44 "init_all")), when the device tree names a GIC other than v3 ([`src/arch/aarch64/boot/init.rs:67-69`](../../src/arch/aarch64/boot/init.rs#L67-L69 "refuse")) and when the timer tick cannot be installed, for example with no timer interrupt id (`install_on_cpu`, [`src/arch/aarch64/timer/preemption/install.rs:26-35`](../../src/arch/aarch64/timer/preemption/install.rs#L26-L35 "install_on_cpu")). `security::init_all` turns on pointer authentication, BTI, memory tagging and the speculation mitigations (`init_pac`, [`src/arch/aarch64/security/init_all.rs:31-36`](../../src/arch/aarch64/security/init_all.rs#L31-L36 "init_all")), each feature only where the ID registers report it, as `has_feature` does for pointer authentication ([`src/arch/aarch64/timer/preemption/install.rs:26-29`](../../src/arch/aarch64/timer/preemption/install.rs#L26-L29 "install_on_cpu")). Each secondary core runs `security::init_all` again as it starts, and stops the same way when it fails (`aarch64_ap_entry`, [`src/arch/aarch64/boot/multicore/ap_entry.rs:36-41`](../../src/arch/aarch64/boot/multicore/ap_entry.rs#L36-L41 "aarch64_ap_entry")). The speculation barrier runs on every CPU whatever the ID registers say: `sb` where the CPU has it, `dsb sy` then `isb` where it does not (`speculative_barrier`, [`src/arch/aarch64/security/spectre/barrier.rs:36-49`](../../src/arch/aarch64/security/spectre/barrier.rs#L36-L49 "speculative_barrier")).

The generic timer ticks every 10 ms and each tick calls the `tick` of the shared scheduler (`TICK_PERIOD_NS`, [`src/arch/aarch64/timer/preemption/handler.rs:23-28`](../../src/arch/aarch64/timer/preemption/handler.rs#L23-L28 "TICK_PERIOD_NS")). Page descriptors keep execution from crossing privilege: `execute_never` sets PXN on every user page and UXN on every kernel page, whatever the caller asked ([`src/arch/paging/descriptor/aarch64/build.rs:57-67`](../../src/arch/paging/descriptor/aarch64/build.rs#L57-L67 "execute_never")).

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

`aarch64-nonos.json` keeps `cpu` at `generic`, so ordinary code is ARMv8.0, and its `features` add pointer authentication, the speculation barriers, memory tagging and the RNG for the instructions the kernel writes by hand (`aarch64-nonos.json:20-21`). The note on `aarch64-nonos.json` in `mk/20-build.mk` gives the reason for `generic`: naming an architecture version instead would let LLVM put newer instructions into ordinary code, and every hand-written use sits behind an ID register check ([`mk/20-build.mk:1742-1749`](../../mk/20-build.mk#L1742-L1749 "features")). `linker_aarch64.ld` links the image at `0x40080000` on the `virt` board and starts writable data on a 2 MB boundary, so the 2 MB blocks of the boot map can keep text read only and executable (`__kernel_rw_start`, `linker_aarch64.ld:18-41`).

## Where a boot stops today

A boot started without a NONOS loader, as the QEMU `-kernel` starts it, comes up to the kernel check of the bootloader and stops there. `check_bootloader` needs the loader boot-root record and boot trailer, and either a TCG log with a TPM to read or the image of the loader itself (`decide`, [`src/security/boot/loader_check/run.rs:34-55`](../../src/security/boot/loader_check/run.rs#L34-L55 "decide")). With no loader there is none of them, so the verdict is `NoEvidence`, and `refuse_unchecked_loader` starts no userspace ([`src/kernel_core/init/entry/loader_refusal.rs:31-52`](../../src/kernel_core/init/entry/loader_refusal.rs#L31-L52 "refuse_unchecked_loader")). The serial log then ends with:

```
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

The check is never skipped on aarch64. A boot reaches userspace only when a loader hands the kernel its evidence.

## Booting from the NONOS loader

`nonos-bootloader` builds for `aarch64-unknown-uefi`. The loader verifies the kernel as it does on x86_64, then leaves UEFI by the arm64 boot protocol:
- It takes the device tree from the UEFI configuration table (`device_tree`, `nonos-bootloader/src/arch/aarch64/dtb.rs`). Firmware that publishes ACPI and no tree, as AAVMF does on `virt` unless started with `acpi=off`, is refused: the loader says why on the console and halts, since the kernel takes its platform from the tree (`refuse_no_tree`, `nonos-bootloader/src/handoff/exit/no_tree.rs`).
- It places the kernel, a self-relocating ET_DYN, in a 2 MiB aligned block at its link offset, across the size its arm64 Image header claims, so the boot stack past the last segment belongs to the kernel (`place_image`, `nonos-bootloader/src/loader/core/exec/placement.rs`; `footprint`, `footprint.rs`). Anything else, an ET_EXEC or an image linked high, and an image with no Image header, is refused rather than moved (`route` and `footprint_rule`, `image_rules.rs`).
- After `ExitBootServices` it cleans its own allocations and the tree to the point of coherency by address (`clean_handed_over`, `nonos-bootloader/src/arch/aarch64/exit/clean.rs`), then masks interrupts, turns the data cache off, cleans every cache level by set and way with a barrier after each level, turns the MMU and instruction cache off and branches with `x0` the tree and `x1` the handoff (`nonos-bootloader/src/arch/aarch64/asm/`).
- Its entropy needs the UEFI RNG protocol or RNDR, or it refuses the boot (`strong_enough`, `nonos-bootloader/src/entropy/strong_rule.rs`).

The kernel takes the handoff in `x1` beside the tree in `x0` (`src/arch/aarch64/boot/loader/`). The handoff is the same `BootHandoffV1` as on x86_64; it is copied while the MMU is off and installed through the same checks, and a non-zero `x1` that is not a whole, current handoff refuses the boot. With a handoff, free RAM comes from the EFI map of the loader: Conventional memory only, as on x86_64, and of that only write-back memory not set aside for a specific purpose. The tree calls RAM available that the handoff, the map and the runtime services still hold. Each free run is then held inside the RAM of the tree, which is what the direct map covers, and below where the direct map stops (`ram`, `src/arch/aarch64/boot/memory/ram.rs`; `within`, `clip.rs`). The TPM driver of the kernel reads its register window from the `tcg,tpm-tis-mmio` node of the tree (`src/arch/fdt/find/tpm/`), and the loader uses only the TCG2 protocol of the firmware on Arm.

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

The core profile starts no capsules, so each of those of init says it is not built into this kernel. `ARM_CAPSULES` names capsules for the kernel to carry: `nonos-mk-arm` builds, signs and enrolls each for `aarch64-nonos-user` first, then builds the kernel with their `nonos-capsule-<slug>` features under `nonos-production` (`mk/20-build.mk`).

Three targets build and boot this chain:

```
make nonos-mk-arm-bootloader ARM_KERNEL_ATTEST_ROOT_BIN=<root>
make nonos-mk-arm-esp
make nonos-mk-arm-esp-run
```

- `nonos-mk-arm-bootloader` builds the loader for `aarch64-unknown-uefi` with the x86_64 loader keys, flags and default policy. The loader refuses every kernel when its attestation root is zero, in every policy (`handle_failed_attestation`), so `ARM_KERNEL_ATTEST_ROOT_BIN` names an aarch64 kernel enrolled root; the x86_64 root is never used for it.
- `nonos-mk-arm-esp` builds the kernel, enrolls a copy of its ELF with `nonos-stark-enroll`, signs that copy with `sign-kernel`, embeds the trailer and builds the loader against the root, all with the tools of the x86_64 chain. It lays out `target/esp-aarch64` with `EFI/Boot/BOOTAA64.EFI` and `EFI/nonos/kernel.bin`.
- `nonos-mk-arm-esp-run` boots that ESP with `acpi=off`, four CPUs and the edk2 aarch64 firmware, which the shell of the flake names in `AAVMF` and `AAVMF_VARS`.

## Measured

[aarch64: measured](aarch64-measured.md) gives the syscall and yield
times of the esp-capsules boot under QEMU, and the cost of proving in its
build per proof and in total, each with its command and host.

## What is missing

- A sealed image. `nonos-mk-arm-esp` lays out an ESP and `nonos-mk-arm-esp-run` boots it (above), but the Nix image build makes the x86_64 kernel and loader only (`tools/nix/image.nix`), the profiles carry no architecture (`tools/nix/config.nix`), and `tools/nonos_qemu` starts only x86_64 machines. So `make dev-image` has no aarch64 profile, and no maintainer has signed a boot-root record for an aarch64 loader: only a scratch key admits one.
- Booting from ACPI alone. Servers built to SBSA publish ACPI and no device tree, and the kernel reads its platform only from a tree.
- The capsules that link the std platform layer in the desktop (`DESKTOP_STD_TOOL_ARTIFACTS`, `mk/20-build.mk`). They build for `aarch64-nonos-user`: the layer reaches the kernel through one file for the registers of each architecture (`toolchain/nonos-std/sys/pal/nonos/trap.rs`). The arm desktop does not carry them, and none has run on aarch64.
- Checks for every profile. The flake `profileChecks` type-check each profile against `x86_64-nonos.json` only (`tools/nix/checks.nix`).

Tested on the host, and not held by a boot cell of their own: the SMMUv3
(`src/arch/aarch64/iommu/smmu`), PAN on every CPU that has it
(`src/arch/aarch64/security/pan.rs`), TLS through `tpidr_el0`, kept per
thread (`src/arch/aarch64/context/tls.rs`), and GICv2.

## See also

- [Architectures](README.md)
- [aarch64: measured](aarch64-measured.md)
- [x86_64](x86_64.md)
- [riscv64](riscv64.md)
- [Boot handoff](../kernel/boot-handoff.md)
- [IOMMU](../kernel/iommu.md)
- [Make targets](../build/make-targets.md)
