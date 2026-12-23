# Boot handoff: kernel entry and init

This page follows the kernel from its entry point through core systems and microkernel init to the first capsule, and lists the limits.

## Kernel entry

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    L[exit_and_jump] --> S[_start]
    S --> E[kernel_entry]
    E --> H[init_handoff]
    H -->|refused| V[vga_fallback]
    H -->|accepted| C[init_core_systems]
    C --> I[microkernel_init]
    I --> M[microkernel_main]
    M --> R[run_init]
```

The kernel image is entered at `_start` ([`src/arch/x86_64/asm/start.S:8-43`](../../src/arch/x86_64/asm/start.S#L8-L43 "_start")). It masks interrupts, writes `NX64` to the COM1 port `0x3F8`, resets the x87 unit, sets CR0 and CR4 for SSE, aligns the stack and calls `kernel_entry`.

`kernel_entry` ([`src/nonos_main.rs:56-99`](../../src/nonos_main.rs#L56-L99 "kernel_entry")) paints the first breadcrumb in a bring-up build, writes `R` to COM1, starts the serial console, validates the handoff, runs `init_core_systems`, prints the security status and enters the microkernel.

Only a kernel built with `nonos-bringup-trace` paints the milestones (`MILESTONES`, `src/boot/entry_marker.rs`); every other leaves the screen as the loader drew it, and marks a refused handoff alone. The breadcrumbs are a strip of segments along the top of the framebuffer, each 180 pixels wide and 10 pixels tall with 20 pixels between them, written by `paint` straight to the framebuffer through the loader mapping ([`src/boot/entry_marker.rs:35-45`](../../src/boot/entry_marker.rs#L35-L45 "paint")). The module header says what `paint` is for: a machine with no serial console, where the strip records how far the kernel got before any other output exists ([`src/boot/entry_marker.rs:35-53`](../../src/boot/entry_marker.rs#L35-L53 "paint")). `paint` checks every geometry field first, since it may be handed the raw, unchecked handoff ([`src/boot/entry_marker.rs:35-45`](../../src/boot/entry_marker.rs#L35-L45 "paint")).

| Segment | Value written | When |
|---|---|---|
| 0 | `0xFFFF8000` | first instruction path of `kernel_entry` |
| 0 | `0xFFFF0000` | the handoff was refused |
| 0 | `0xFF00FFFF` | the handoff was accepted |
| 1 | `0xFFFFD000` | `init_core_systems` returned and the security status was printed |

`paint` writes the value as it is, without converting it to the panel pixel format, so the colour seen depends on that format. Read the position of the segment, then its colour.

Inside `init_core_systems`, just before `init_platform_baseline` draws the boot session nonce and the token signing key, `apply_boot_seed` feeds the 32-byte seed to the kernel random generator through `seed_from_bootloader`, then `wipe_boot_seed` overwrites the seed in the handoff page ([`src/entry/security.rs:50-68`](../../src/entry/security.rs#L50-L68 "seed_from_bootloader"), [`src/boot/handoff/api/cleanup.rs:35-49`](../../src/boot/handoff/api/cleanup.rs#L35-L49 "wipe_boot_seed")). After `init_core_systems`, `log_security_status` prints whether the kernel signature was verified and whether Secure Boot is on. The seed itself is never printed. The measurements stay readable for the life of the system; only the seed is secret.

## Core systems

`init_core_systems` runs on the boot CPU with interrupts masked until its fifth step ([`src/boot/main/core_init/init_core_systems.rs:27-73`](../../src/boot/main/core_init/init_core_systems.rs#L27-L73 "init_core_systems")):

1. The serial console, the boot timestamp and the clock anchor. See [timers](timers.md).
2. `init_cpu_tables`: the GDT, the SYSCALL registers, an early IDT, the 64 MiB bootstrap heap and the full IDT ([`src/boot/main/core_init/cpu_tables.rs:26-48`](../../src/boot/main/core_init/cpu_tables.rs#L26-L48 "init_cpu_tables")).
3. `init_acpi_tables`: the RSDP from the handoff, the ACPI parse, the power button, and a TSC calibration against the ACPI PM timer when no rate is known yet ([`src/boot/main/core_init/acpi_tables.rs:23-37`](../../src/boot/main/core_init/acpi_tables.rs#L23-L37 "init_acpi_tables")). The tables are on [PCI and ACPI](pci-and-acpi.md).
4. The local APIC, the idle-timer fix and the 100 Hz preemption timer. A failure in `install_on_bsp` stops the boot ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:34-36`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L34-L36 "install_on_bsp")).
5. `sti`, memory encryption detection, the PCI scan, `apply_boot_seed`, and `init_platform_baseline`: BAR assignment, the device broker, the entropy source, the boot session nonce and the [capability token](../overview/glossary-boot-root-record.md#capability-token) signing key ([`src/kernel_core/init/platform/baseline.rs:39-65`](../../src/kernel_core/init/platform/baseline.rs#L39-L65 "init_platform_baseline")).

## Microkernel init

`microkernel_init` is an ordered list of stages, each in its own file with the reason for its place ([`src/kernel_core/init/entry/microkernel_init.rs:33-43`](../../src/kernel_core/init/entry/microkernel_init.rs#L33-L43 "microkernel_init")):

| Stage | What it does |
|---|---|
| `init_boot_entropy` ([`src/kernel_core/init/entry/microkernel_init.rs:38`](../../src/kernel_core/init/entry/microkernel_init.rs#L38 "init_boot_entropy")) | draws the per-boot nonce; [memory and paging](memory-and-paging.md) says what reads it |
| `init_arch_memory_and_framebuffer` ([`src/kernel_core/init/entry/microkernel_init.rs:39`](../../src/kernel_core/init/entry/microkernel_init.rs#L39 "init_arch_memory_and_framebuffer")) | builds the physical allocator from the memory map; see [frame allocator](frame-allocator.md) |
| `init_arch_firmware` ([`src/kernel_core/init/entry/microkernel_init.rs:44`](../../src/kernel_core/init/entry/microkernel_init.rs#L44 "init_arch_firmware")) | takes the firmware blob table from the handoff |
| `init_core_services` ([`src/kernel_core/init/entry/microkernel_init.rs:45`](../../src/kernel_core/init/entry/microkernel_init.rs#L45 "init_core_services")) | speculation mitigations, the random generator, the [IPC](ipc.md) secret, the boot CPU SMP record, the scheduler and the clocks |
| `init_vm_and_protection` ([`src/kernel_core/init/entry/microkernel_init.rs:46`](../../src/kernel_core/init/entry/microkernel_init.rs#L46 "init_vm_and_protection")) | the paging manager, removal of the low identity map, SMEP, SMAP, UMIP, NX, write protect and stack guards; see [memory and paging](memory-and-paging.md) |
| `init_extended_state` ([`src/kernel_core/init/entry/microkernel_init.rs:47`](../../src/kernel_core/init/entry/microkernel_init.rs#L47 "init_extended_state")) | CPUID, and the SSE and AVX state the kernel owns from here on |
| `init_dma_protection` ([`src/kernel_core/init/entry/microkernel_init.rs:56`](../../src/kernel_core/init/entry/microkernel_init.rs#L56 "init_dma_protection")) | the IOMMU, in kernels built with `nonos-arch-iommu`; see [IOMMU](iommu.md) |
| `run_selftest` ([`src/kernel_core/init/entry/microkernel_init.rs:62`](../../src/kernel_core/init/entry/microkernel_init.rs#L62 "run_selftest")) | checks SHA3-256, BLAKE3, ChaCha20-Poly1305 and Ed25519 against known answers |
| `init_platform_baseline` ([`src/kernel_core/init/entry/microkernel_init.rs:68`](../../src/kernel_core/init/entry/microkernel_init.rs#L68 "init_platform_baseline")) | already done on x86_64, so it returns at once |
| `init_arch_framebuffer` ([`src/kernel_core/init/entry/microkernel_init.rs:78`](../../src/kernel_core/init/entry/microkernel_init.rs#L78 "init_arch_framebuffer")) | maps the framebuffer now that the paging manager exists |
| `register_boot_framebuffer` ([`src/kernel_core/init/entry/microkernel_init.rs:82`](../../src/kernel_core/init/entry/microkernel_init.rs#L82 "register_boot_framebuffer")) | publishes the boot framebuffer to the [hardware broker](hardware-broker.md) and names the GPU whose claim takes its scanout; its window is known only once the framebuffer is mapped |
| `init_device_routing`, `init_process_runtime` ([`src/kernel_core/init/entry/microkernel_init.rs:86-87`](../../src/kernel_core/init/entry/microkernel_init.rs#L86-L87 "init_process_runtime")) | device interrupt routing, then the process tables and the ELF loader |
| `start_secondary_cpus` ([`src/kernel_core/init/entry/microkernel_init.rs:102`](../../src/kernel_core/init/entry/microkernel_init.rs#L102 "start_secondary_cpus")) | starts every other CPU; see [scheduler and SMP](scheduler-and-smp.md) |

Not every stage stops the boot. `init_core_services`, `init_vm_and_protection` and `init_extended_state` stop it on failure through `fatal`, which calls `boot::stop` for a [boot stop](../overview/glossary-amnesic-boot.md#boot-stop) ([`src/kernel_core/init/entry/fatal.rs:22-25`](../../src/kernel_core/init/entry/fatal.rs#L22-L25 "fatal")). A missing boot nonce, an unarmed stack guard and a failed device routing step each print a warning and the boot goes on. A failed self test prints `[CRYPTO-POST] FAIL` with the name of the primitive and the boot also goes on: `run_selftest` returns whether all four passed ([`src/crypto/application/certification/selftest.rs:43-61`](../../src/crypto/application/certification/selftest.rs#L43-L61 "run_selftest")), and `microkernel_init` discards that answer ([`src/kernel_core/init/entry/microkernel_init.rs:66`](../../src/kernel_core/init/entry/microkernel_init.rs#L66 "run_selftest")). The full list of steps that stop the boot is on [panic and boot stop](panic-and-boot-stop.md).

## From init to the first capsule

`microkernel_main` runs two refusals first ([`src/kernel_core/init/entry/microkernel_main.rs:26-65`](../../src/kernel_core/init/entry/microkernel_main.rs#L26-L65 "microkernel_main")). If the person asked to install and the image has no installer, the boot stops with a notice. If the kernel check of the bootloader refused it or had nothing to check, the boot stops with a notice. Both are on [panic and boot stop](panic-and-boot-stop.md).

It then waits 2500 ms by `uptime_ms` so the boot log can be read ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init")), creates the `init` process at `High` priority, gives it an address space and a kernel stack, and calls `run_init`.

`run_init` applies the boot profile and spawns the capsules in a fixed order: the RAM file system, the core services that need it, the display core, the drivers, the virtual file system, the network, the desktop, the marketplace and the apps ([`src/userspace/init/entry.rs:21-49`](../../src/userspace/init/entry.rs#L21-L49 "run_init")). Afterwards `init` lowers itself to `Low` priority and stays as the supervisor. Spawning is described on [processes and spawn](processes-and-spawn.md).

The boot profile changes what starts. `network` is true only for Standard and Hardened, `minimal` only for Safe Mode, which then starts no audio driver and no optional app, and `skips_setup` only for Recovery ([`src/boot/handoff/api/profile.rs:55-68`](../../src/boot/handoff/api/profile.rs#L55-L68 "skips_setup")). The profiles themselves are on [boot modes](../install/boot-modes.md).

## Limits

- The handoff is x86_64 and UEFI only. The aarch64 `kernel_entry` takes a device tree pointer instead ([`src/arch/aarch64/boot/entry.rs:33-34`](../../src/arch/aarch64/boot/entry.rs#L33-L34 "kernel_entry")); see [aarch64](../architectures/aarch64.md).
- The CPU count in the summary of the kernel itself of the handoff is fixed at one by `cpus` ([`src/boot/handoff/kernel_handoff/x86_64/builders.rs:47-49`](../../src/boot/handoff/kernel_handoff/x86_64/builders.rs#L47-L49 "cpus")). The real count comes from the ACPI MADT during SMP bring-up.
- The checks of [what the kernel checks](boot-handoff-structure.md#what-the-kernel-checks) are about structure. Whether the kernel image was signed and attested is decided by the loader, which also measures it into PCR 9 when it finds a TPM measuring; the kernel later check covers the loader, not the kernel. See [boot chain and signatures](../security/boot-chain-and-signatures.md).
