# Boot handoff and kernel init

How control passes from the NONOS bootloader to the x86_64 kernel, what the kernel checks before it trusts what it was given, and the order it brings itself up in until the first [capsule](../overview/glossary-boot-root-record.md#capsule) runs.

## The last steps of the bootloader

The loader `exit_and_jump` does the transfer. While UEFI boot services can still hand out page-table frames, it builds the kernel page tables with `build_kernel_pml4` ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:75`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L75 "build_kernel_pml4")). Those tables hold an identity map of low physical memory and of the framebuffer, a linear map of physical memory at `PML4[256]` (the [directmap](../overview/glossary-claim-epoch.md#directmap)), and the kernel image in the upper half, in the order `build_kernel_pml4` adds them ([`nonos-bootloader/src/paging/build.rs:45-62`](../../nonos-bootloader/src/paging/build.rs#L45-L62 "build_kernel_pml4")). The identity window is `IDENTITY_LOW_BYTES`, 64 GiB ([`nonos-bootloader/src/paging/constants.rs:43`](../../nonos-bootloader/src/paging/constants.rs#L43 "IDENTITY_LOW_BYTES")).

The boot stack and the handoff structure are passed as directmap addresses, not physical ones, through `phys_to_directmap_virt` ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:89-96`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L89-L96 "phys_to_directmap_virt")). The kernel later removes the identity window, and a directmap address stays valid on both sides of that change.

The loader sizes the memory map buffer from the map of the firmware itself before it exits boot services, with room for 256 more descriptors and never fewer than 1024 entries (`nonos-bootloader/src/handoff/jump/mmap_copy.rs`, `mmap_capacity`). It then calls `exit_boot_services`, copies the final UEFI memory map with `copy_memory_map` and records it in the handoff ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:110-119`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L110-L119 "copy_memory_map")). A map that does not fit is not cut short: the loader writes `MMAPX` to COM1 and halts with POST code `0xE4` (`nonos-bootloader/src/handoff/exit/validate.rs`, `halt_map_overflow`). It loads the new page tables with `switch_to_kernel_pml4` ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:127`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L127 "switch_to_kernel_pml4")). Before the jump, `validate_and_jump` checks the entry, stack and handoff addresses ([`nonos-bootloader/src/handoff/exit/validate.rs:29-47`](../../nonos-bootloader/src/handoff/exit/validate.rs#L29-L47 "validate_and_jump")). `validate_handoff_address` refuses one that is zero, below 1 MiB, not 8-byte aligned or not canonical ([`nonos-bootloader/src/handoff/jump/validate.rs:47-55`](../../nonos-bootloader/src/handoff/jump/validate.rs#L47-L55 "validate_handoff_address")), and the loader then halts with code `0xE3` instead of jumping ([`nonos-bootloader/src/handoff/exit/validate.rs:39-42`](../../nonos-bootloader/src/handoff/exit/validate.rs#L39-L42 "validate_handoff_address")).

The jump itself is `nonos_arch_handoff_jump` ([`nonos-bootloader/src/arch/x86_64/asm/handoff_jump.S:11-31`](../../nonos-bootloader/src/arch/x86_64/asm/handoff_jump.S#L11-L31 "nonos_arch_handoff_jump")). It masks interrupts, loads the stack pointer, moves the handoff address into `rdi` and the entry address into `rax`, clears every other general register and jumps through `rax`. There is no way back to the loader.

## The handoff structure

The [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff) is one `#[repr(C)]` structure, `BootHandoffV1`, defined identically on both sides ([`src/boot/handoff/types/handoff.rs:28-46`](../../src/boot/handoff/types/handoff.rs#L28-L46 "BootHandoffV1"), [`nonos-bootloader/src/handoff/types/handoff.rs:28-47`](../../nonos-bootloader/src/handoff/types/handoff.rs#L28-L47 "BootHandoffV1")). Its first fields are `magic`, `version` and `size`. The constants file holds the magic value `0x4E4F4E4F`, the layout version 2 and `MAX_CMDLINE_LEN` ([`src/boot/handoff/types/constants.rs:23-25`](../../src/boot/handoff/types/constants.rs#L23-L25 "MAX_CMDLINE_LEN")).

| Field | What it carries |
|---|---|
| `magic`, `version`, `size` | the identity of the layout; the kernel compares all three |
| `flags` | the bits in the next table |
| `entry_point` | the kernel entry address the loader jumped to |
| `fb` | the UEFI GOP framebuffer: base, size, width, height, stride in bytes, pixel format, panel size in millimetres |
| `mmap` | pointer, entry size and count of the UEFI memory map copy. The kernel reads it through the direct map and refuses a handoff whose map the direct map does not hold whole or whose count is over 65,536 (`src/boot/handoff/types/map_window.rs`, `map_window`) |
| `acpi`, `smbios` | the ACPI RSDP and the SMBIOS entry point |
| `modules` | pointer and count of loaded modules |
| `timing` | the loader TSC rate estimate and the UEFI time in Unix milliseconds |
| `meas`, `zk`, `policy` | the boot measurements and verification results the loader recorded |
| `rng` | a 32-byte seed for the kernel random generator |
| `firmware` | device firmware blobs read from the boot medium |
| `cmdline_ptr` | an optional kernel command line |

The `flags` word uses these bits, as listed in the `flags` module ([`src/boot/handoff/types/constants.rs:37-61`](../../src/boot/handoff/types/constants.rs#L37-L61 "flags")):

| Bit | Name | Meaning |
|---|---|---|
| 0, 1 | `WX`, `NXE` | always set by the loader |
| 2 to 4 | `SMEP`, `SMAP`, `UMIP` | the CPU has this protection, as the loader detected it |
| 5 | `IDMAP_PRESERVED` | always set: the low identity map is present at entry |
| 6 | `FB_AVAILABLE` | `fb` is valid |
| 7 | `ACPI_AVAILABLE` | `acpi` is valid |
| 8 | `TPM_MEASURED` | the loader found [TPM](../overview/glossary-stark-proof.md#tpm) measured boot active; a failed [PCR](../overview/glossary-linux-personality.md#pcr) 9 extend does not clear it |
| 9 | `SECURE_BOOT` | the loader reports UEFI [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) as on |
| 10 | `ZK_ATTESTED` | the loader reports the [attestation](../overview/glossary-amnesic-boot.md#attestation) proof as verified |
| 11 | `INSTALL_REQUESTED` | the person chose the install entry of the boot menu |
| 12 to 15 | `PROFILE_HARDENED`, `PROFILE_SAFE`, `PROFILE_AIR_GAPPED`, `PROFILE_RECOVERY` | the [boot profile](../overview/glossary-amnesic-boot.md#boot-profile); Standard sets none |
| 16 | `FB_REFUSED` | no framebuffer, and `fb.pixel_format` says why (below); never with `FB_AVAILABLE` |
| 17 | `DMA_CONSENT` | the person chose No DMA protection in the boot menu, or the loader is the development emulation build `dev-qemu`: with no IOMMU in service, one storage and one display controller may reach all memory and every other claim is refused; without it such a boot stops (`src/memory/iommu/no_iommu.rs`) |
| 18 | `RNG_FIRMWARE` | the handed-over `rng.seed32` holds the firmware EFI_RNG_PROTOCOL output: the loader collection that made the seed had the firmware generator answer. Without it the kernel mixes the seed in and never counts it toward a seed (`src/crypto/util/rng/entropy/vouched.rs`) |

The loader `build_handoff_flags` sets the framebuffer, ACPI, Secure Boot, attestation, TPM, SMEP, SMAP and UMIP bits from what it found, and sets `WX`, `NXE` and `IDMAP_PRESERVED` on every boot ([`nonos-bootloader/src/handoff/prepare/flags.rs:20-57`](../../nonos-bootloader/src/handoff/prepare/flags.rs#L20-L57 "build_handoff_flags")). The install bit and the profile bits come from the boot menu: `handoff_flag` adds `INSTALL_REQUESTED` ([`nonos-bootloader/src/handoff/types/constants.rs:37-38`](../../nonos-bootloader/src/handoff/types/constants.rs#L37-L38 "INSTALL_REQUESTED")), and the chosen mode adds its `PROFILE_*` bit ([`nonos-bootloader/src/menu/types/mode.rs:61-64`](../../nonos-bootloader/src/menu/types/mode.rs#L61-L64 "handoff_flag")). `DMA_CONSENT` comes from the No DMA protection setting of the menu, which the loader keeps in a boot-service-only firmware variable and reads at handoff (`nonos-bootloader/src/boot_entry/vars.rs`, `nonos-bootloader/src/handoff/exit/gather.rs`); an emulation build sets it itself. Like `FB_REFUSED` it is additive in handoff version 2, and other loaders must leave bit 17 clear. `RNG_FIRMWARE` is additive in the same way: the loader keeps whether EFI_RNG_PROTOCOL answered in the collection that made the seed (`nonos-bootloader/src/entropy/vouch.rs`), and a loader that predates it leaves bit 18 clear, which the kernel reads as a seed no device vouched for.

`FB_REFUSED` is additive in handoff version 2: the layout and `HANDOFF_VERSION` are unchanged, and a loader that predates it leaves it clear. The loader sets it whenever it hands over no framebuffer, and puts its reason in the otherwise empty `fb.pixel_format`: bits 0 to 7 a code (0 no Graphics Output Protocol, 1 PixelBltOnly only, 2 only PixelBitMask modes that are not 32-bit RGB or BGR, 3 a framebuffer that does not cover its mode), bits 8 to 15 the bits per pixel of the deepest refused PixelBitMask mode with code 2 and 0 otherwise, and the rest 0 (`nonos-bootloader/src/display/gop/refusal_word.rs`). The kernel decodes it in `src/boot/handoff/types/refusal.rs`: a handoff with `FB_AVAILABLE` and `FB_REFUSED` both is refused like any other contradiction in the framebuffer check; a code or a bit it does not know is `Unknown`, said and never trusted; with neither bit set the loader gave no reason. It says the reason once at boot (`[GOP] no framebuffer handed over: ...`) and hands it to userland through `nonos_display_refusal` (the fifth argument of GDIM). Other loaders that build this handoff, the aarch64 ones among them, must leave bit 16 clear.

A few sizes are fixed by the code:

- Each memory map entry is a `MemoryMapEntry`: type, padding, physical start, virtual start, page count and attributes, 40 bytes in all ([`src/boot/handoff/types/memory.rs:46-53`](../../src/boot/handoff/types/memory.rs#L46-L53 "MemoryMapEntry")). Only entries of type `CONVENTIONAL`, 7, count as usable RAM ([`src/boot/handoff/types/memory.rs:29`](../../src/boot/handoff/types/memory.rs#L29 "CONVENTIONAL")).
- The `AttestPolicy` block is asserted at build time to be 176 bytes ([`nonos-bootloader/src/handoff/types/security.rs:52`](../../nonos-bootloader/src/handoff/types/security.rs#L52 "AttestPolicy")).
- The firmware table holds at most `MAX_FIRMWARE_ENTRIES`, 64 ([`src/boot/handoff/types/firmware.rs:17`](../../src/boot/handoff/types/firmware.rs#L17 "MAX_FIRMWARE_ENTRIES")).
- The command line is read up to `MAX_CMDLINE_LEN`, 4096 bytes ([`src/boot/handoff/types/constants.rs:23`](../../src/boot/handoff/types/constants.rs#L23 "MAX_CMDLINE_LEN")). The `cmdline` reader returns nothing for a pointer above 48 bits or for a control byte other than tab, line feed or carriage return ([`src/boot/handoff/types/handoff.rs:79-112`](../../src/boot/handoff/types/handoff.rs#L79-L112 "cmdline")).

## What the kernel checks

`init_handoff` accepts the handoff once and checks it in this order ([`src/boot/handoff/api/init.rs:51-83`](../../src/boot/handoff/api/init.rs#L51-L83 "init_handoff")):

1. The pointer is non-zero, 8-byte aligned and canonical.
2. `magic`, `version` and `size` match this kernel `BootHandoffV1` exactly.
3. Three pointers fit in 48 bits, the `MAX_PHYS_PTR` limit ([`src/boot/handoff/api/init.rs:32`](../../src/boot/handoff/api/init.rs#L32 "MAX_PHYS_PTR")): the framebuffer when `FB_AVAILABLE` is set, the memory map, and the RSDP when `ACPI_AVAILABLE` is set. Otherwise the result is `InvalidData` ([`src/boot/handoff/api/init.rs:89-99`](../../src/boot/handoff/api/init.rs#L89-L99 "FB_AVAILABLE")).
4. `validate_security` runs four checks ([`src/boot/handoff/api/security/orchestrator.rs:25-31`](../../src/boot/handoff/api/security/orchestrator.rs#L25-L31 "validate_security")). The random seed must not be all zero, or the result is `WeakEntropy` ([`src/boot/handoff/api/security/entropy.rs:25-28`](../../src/boot/handoff/api/security/entropy.rs#L25-L28 "WeakEntropy")). When a memory map is present, its entry size must equal the entry size the kernel uses, or the result is `MemoryMapEntrySize` ([`src/boot/handoff/api/security/orchestrator.rs:25-27`](../../src/boot/handoff/api/security/orchestrator.rs#L25-L27 "validate_security")). When `FB_AVAILABLE` is set, the framebuffer needs a non-zero width, height and stride, a stride of at least one row of pixels, and a frame that fits its size, or the result is `FramebufferGeometry` ([`src/boot/handoff/api/security/framebuffer.rs:28-54`](../../src/boot/handoff/api/security/framebuffer.rs#L28-L54 "FB_AVAILABLE")). The entry point must lie inside the 256 MiB `KERNEL_IMAGE_WINDOW` above `KERNEL_BASE`, or in the low half above 1 MiB ([`src/boot/handoff/api/security/entry_point.rs:26-38`](../../src/boot/handoff/api/security/entry_point.rs#L26-L38 "KERNEL_BASE")).
5. A second call fails with `AlreadyInitialized`.

Each failure is one `HandoffError` with a fixed text, such as `Invalid handoff magic value` or `Bootloader entropy seed is all zero` ([`src/boot/handoff/api/error/handoff_error.rs:24-51`](../../src/boot/handoff/api/error/handoff_error.rs#L24-L51 "HandoffError")). A version or size mismatch is a refusal, so a loader and a kernel built for different handoff versions do not boot together.

On failure `kernel_entry` prints `[NONOS] Handoff FAIL` and `[NONOS] Handoff ERR:` with the error text on the [serial console](../overview/glossary-rollback-index.md#serial-console), then calls `vga_fallback` ([`src/entry/fallback.rs:17-26`](../../src/entry/fallback.rs#L17-L26 "vga_fallback")). `vga_fallback` writes `NONOS <version> <channel> - No framebuffer available` into the legacy VGA text buffer at `0xB8000` and halts ([`src/entry/fallback.rs:17-46`](../../src/entry/fallback.rs#L17-L46 "vga_fallback")). The comment of the panic handler says the VGA text buffer is invisible on UEFI machines, which is why the handler also calls `panic_screen` ([`src/sys/boot_log/mod.rs:26-29`](../../src/sys/boot_log/mod.rs#L26-L29 "panic_screen")). A refused handoff has no such step: its only mark on the framebuffer is the breadcrumb segment described below. What a given panel shows here was not tested on hardware in this release. See [panic and boot stop](panic-and-boot-stop.md).

## Kernel entry

```mermaid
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

`kernel_entry` ([`src/nonos_main.rs:56-99`](../../src/nonos_main.rs#L56-L99 "kernel_entry")) paints the first breadcrumb, writes `R` to COM1, starts the serial console, validates the handoff, runs `init_core_systems`, prints the security status and enters the microkernel.

The breadcrumbs are a strip of segments along the top of the framebuffer, each 180 pixels wide and 10 pixels tall with 20 pixels between them, written by `paint` straight to the framebuffer through the loader mapping ([`src/boot/entry_marker.rs:35-45`](../../src/boot/entry_marker.rs#L35-L45 "paint")). The module header says what `paint` is for: a machine with no serial console, where the strip records how far the kernel got before any other output exists ([`src/boot/entry_marker.rs:35-53`](../../src/boot/entry_marker.rs#L35-L53 "paint")). `paint` checks every geometry field first, since it may be handed the raw, unchecked handoff ([`src/boot/entry_marker.rs:35-45`](../../src/boot/entry_marker.rs#L35-L45 "paint")).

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

`microkernel_init` is an ordered list of stages, each in its own file with the reason for its place ([`src/kernel_core/init/entry/microkernel_init.rs:33-89`](../../src/kernel_core/init/entry/microkernel_init.rs#L33-L89 "microkernel_init")):

| Stage | What it does |
|---|---|
| `init_boot_entropy` ([`src/kernel_core/init/entry/microkernel_init.rs:38`](../../src/kernel_core/init/entry/microkernel_init.rs#L38 "init_boot_entropy")) | draws the per-boot nonce; [memory and paging](memory-and-paging.md) says what reads it |
| `init_arch_memory_and_framebuffer` ([`src/kernel_core/init/entry/microkernel_init.rs:39`](../../src/kernel_core/init/entry/microkernel_init.rs#L39 "init_arch_memory_and_framebuffer")) | builds the physical allocator from the memory map; see [frame allocator](frame-allocator.md) |
| `init_arch_firmware` ([`src/kernel_core/init/entry/microkernel_init.rs:44`](../../src/kernel_core/init/entry/microkernel_init.rs#L44 "init_arch_firmware")) | takes the firmware blob table from the handoff |
| `init_core_services` ([`src/kernel_core/init/entry/microkernel_init.rs:45`](../../src/kernel_core/init/entry/microkernel_init.rs#L45 "init_core_services")) | speculation mitigations, the random generator, the [IPC](ipc.md) secret, the boot CPU SMP record, the scheduler and the clocks |
| `init_vm_and_protection` ([`src/kernel_core/init/entry/microkernel_init.rs:46`](../../src/kernel_core/init/entry/microkernel_init.rs#L46 "init_vm_and_protection")) | the paging manager, removal of the low identity map, SMEP, SMAP, UMIP, NX, write protect and stack guards; see [memory and paging](memory-and-paging.md) |
| `init_extended_state` ([`src/kernel_core/init/entry/microkernel_init.rs:47`](../../src/kernel_core/init/entry/microkernel_init.rs#L47 "init_extended_state")) | CPUID, and the SSE and AVX state the kernel owns from here on |
| `init_dma_protection` ([`src/kernel_core/init/entry/microkernel_init.rs:52`](../../src/kernel_core/init/entry/microkernel_init.rs#L52 "init_dma_protection")) | the IOMMU, in kernels built with `nonos-arch-iommu`; see [IOMMU](iommu.md) |
| `run_selftest` ([`src/kernel_core/init/entry/microkernel_init.rs:58`](../../src/kernel_core/init/entry/microkernel_init.rs#L58 "run_selftest")) | checks SHA3-256, BLAKE3, ChaCha20-Poly1305 and Ed25519 against known answers |
| `init_platform_baseline` ([`src/kernel_core/init/entry/microkernel_init.rs:64`](../../src/kernel_core/init/entry/microkernel_init.rs#L64 "init_platform_baseline")) | already done on x86_64, so it returns at once |
| `init_arch_framebuffer` ([`src/kernel_core/init/entry/microkernel_init.rs:74`](../../src/kernel_core/init/entry/microkernel_init.rs#L74 "init_arch_framebuffer")) | maps the framebuffer now that the paging manager exists |
| `register_boot_framebuffer` ([`src/kernel_core/init/entry/microkernel_init.rs:78`](../../src/kernel_core/init/entry/microkernel_init.rs#L78 "register_boot_framebuffer")) | publishes the boot framebuffer to the [hardware broker](hardware-broker.md) and names the GPU whose claim takes its scanout; its window is known only once the framebuffer is mapped |
| `init_device_routing`, `init_process_runtime` ([`src/kernel_core/init/entry/microkernel_init.rs:81-82`](../../src/kernel_core/init/entry/microkernel_init.rs#L81-L82 "init_process_runtime")) | device interrupt routing, then the process tables and the ELF loader |
| `start_secondary_cpus` ([`src/kernel_core/init/entry/microkernel_init.rs:98`](../../src/kernel_core/init/entry/microkernel_init.rs#L98 "start_secondary_cpus")) | starts every other CPU; see [scheduler and SMP](scheduler-and-smp.md) |

Not every stage stops the boot. `init_core_services`, `init_vm_and_protection` and `init_extended_state` stop it on failure through `fatal`, which calls `boot::stop` for a [boot stop](../overview/glossary-amnesic-boot.md#boot-stop) ([`src/kernel_core/init/entry/fatal.rs:22-25`](../../src/kernel_core/init/entry/fatal.rs#L22-L25 "fatal")). A missing boot nonce, an unarmed stack guard and a failed device routing step each print a warning and the boot goes on. A failed self test prints `[CRYPTO-POST] FAIL` with the name of the primitive and the boot also goes on: `run_selftest` returns whether all four passed ([`src/crypto/application/certification/selftest.rs:43-61`](../../src/crypto/application/certification/selftest.rs#L43-L61 "run_selftest")), and `microkernel_init` discards that answer ([`src/kernel_core/init/entry/microkernel_init.rs:58`](../../src/kernel_core/init/entry/microkernel_init.rs#L58 "run_selftest")). The full list of steps that stop the boot is on [panic and boot stop](panic-and-boot-stop.md).

## From init to the first capsule

`microkernel_main` runs two refusals first ([`src/kernel_core/init/entry/microkernel_main.rs:26-65`](../../src/kernel_core/init/entry/microkernel_main.rs#L26-L65 "microkernel_main")). If the person asked to install and the image has no installer, the boot stops with a notice. If the kernel check of the bootloader refused it or had nothing to check, the boot stops with a notice. Both are on [panic and boot stop](panic-and-boot-stop.md).

It then waits 2500 ms by `uptime_ms` so the boot log can be read ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init")), creates the `init` process at `High` priority, gives it an address space and a kernel stack, and calls `run_init`.

`run_init` applies the boot profile and spawns the capsules in a fixed order: the RAM file system, the core services that need it, the display core, the drivers, the virtual file system, the network, the desktop, the marketplace and the apps ([`src/userspace/init/entry.rs:21-49`](../../src/userspace/init/entry.rs#L21-L49 "run_init")). Afterwards `init` lowers itself to `Low` priority and stays as the supervisor. Spawning is described on [processes and spawn](processes-and-spawn.md).

The boot profile changes what starts. `network` is true only for Standard and Hardened, `minimal` only for Safe Mode, which then starts no audio driver and no optional app, and `skips_setup` only for Recovery ([`src/boot/handoff/api/profile.rs:55-68`](../../src/boot/handoff/api/profile.rs#L55-L68 "skips_setup")). The profiles themselves are on [boot modes](../install/boot-modes.md).

## Limits

- The handoff is x86_64 and UEFI only. The aarch64 `kernel_entry` takes a device tree pointer instead ([`src/arch/aarch64/boot/entry.rs:33-34`](../../src/arch/aarch64/boot/entry.rs#L33-L34 "kernel_entry")); see [aarch64](../architectures/aarch64.md).
- The CPU count in the summary of the kernel itself of the handoff is fixed at one by `cpus` ([`src/boot/handoff/kernel_handoff/x86_64/builders.rs:47-49`](../../src/boot/handoff/kernel_handoff/x86_64/builders.rs#L47-L49 "cpus")). The real count comes from the ACPI MADT during SMP bring-up.
- The checks above are about structure. Whether the kernel image was signed and attested is decided by the loader, which also measures it into PCR 9 when it finds a TPM measuring; the kernel later check covers the loader, not the kernel. See [boot chain and signatures](../security/boot-chain-and-signatures.md).

## See also

- [Memory and paging](memory-and-paging.md)
- [Frame allocator](frame-allocator.md)
- [Scheduler and SMP](scheduler-and-smp.md)
- [Timers](timers.md)
- [Logging](logging.md)
- [Panic and boot stop](panic-and-boot-stop.md)
- [PCI and ACPI](pci-and-acpi.md)
- [Boot modes](../install/boot-modes.md)
- [Boot chain and signatures](../security/boot-chain-and-signatures.md)
- [x86_64](../architectures/x86_64.md)
