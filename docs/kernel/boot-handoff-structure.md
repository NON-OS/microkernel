# Boot handoff: the bootloader and the handoff structure

This page covers the last steps of the bootloader, the handoff structure it passes, and what the kernel checks in it.

## The last steps of the bootloader

The loader `exit_and_jump` does the transfer. While UEFI boot services can still hand out page-table frames, it builds the kernel page tables with `build_kernel_pml4` ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:75`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L75 "build_kernel_pml4")). Those tables hold an identity map of low physical memory and of the framebuffer, a linear map of physical memory at `PML4[256]` (the [directmap](../overview/glossary-claim-epoch.md#directmap)), and the kernel image in the upper half, in the order `build_kernel_pml4` adds them ([`nonos-bootloader/src/paging/build.rs:45-62`](../../nonos-bootloader/src/paging/build.rs#L45-L62 "build_kernel_pml4")). The identity window is `IDENTITY_LOW_BYTES`, 64 GiB ([`nonos-bootloader/src/paging/constants.rs:43`](../../nonos-bootloader/src/paging/constants.rs#L43 "IDENTITY_LOW_BYTES")).

The boot stack and the handoff structure are passed as directmap addresses, not physical ones, through `phys_to_directmap_virt` ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:89-96`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L89-L96 "phys_to_directmap_virt")). The kernel later removes the identity window, and a directmap address stays valid on both sides of that change.

The loader sizes the memory map buffer from the map of the firmware itself before it exits boot services, with room for 256 more descriptors and never fewer than 1024 entries (`nonos-bootloader/src/handoff/jump/mmap_copy.rs`, `mmap_capacity`). It then calls `exit_boot_services`, copies the final UEFI memory map with `copy_memory_map` and records it in the handoff ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:110-119`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L110-L119 "copy_memory_map")). A map that does not fit is not cut short: the loader writes `MMAPX` to COM1 and halts with POST code `0xE4` (`nonos-bootloader/src/handoff/exit/validate.rs`, `halt_map_overflow`). It loads the new page tables with `switch_to_kernel_pml4` ([`nonos-bootloader/src/handoff/exit/orchestrate.rs:127`](../../nonos-bootloader/src/handoff/exit/orchestrate.rs#L127 "switch_to_kernel_pml4")). Before the jump, `validate_and_jump` checks the entry, stack and handoff addresses ([`nonos-bootloader/src/handoff/exit/validate.rs:29-47`](../../nonos-bootloader/src/handoff/exit/validate.rs#L29-L47 "validate_and_jump")). `validate_handoff_address` refuses one that is zero, below 1 MiB, not 8-byte aligned or not canonical ([`nonos-bootloader/src/handoff/jump/validate.rs:47-55`](../../nonos-bootloader/src/handoff/jump/validate.rs#L47-L55 "validate_handoff_address")), and the loader then halts with code `0xE3` instead of jumping ([`nonos-bootloader/src/handoff/exit/validate.rs:39-42`](../../nonos-bootloader/src/handoff/exit/validate.rs#L39-L42 "validate_handoff_address")).

The jump itself is `nonos_arch_handoff_jump` ([`nonos-bootloader/src/arch/x86_64/asm/handoff_jump.S:11-31`](../../nonos-bootloader/src/arch/x86_64/asm/handoff_jump.S#L11-L31 "nonos_arch_handoff_jump")). It masks interrupts, loads the stack pointer, moves the handoff address into `rdi` and the entry address into `rax`, clears every other general register and jumps through `rax`. There is no way back to the loader.

## The handoff structure

The [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff) is one `#[repr(C)]` structure, `BootHandoffV1`, defined identically on both sides ([`src/boot/handoff/types/handoff.rs:29-48`](../../src/boot/handoff/types/handoff.rs#L29-L48 "BootHandoffV1"), [`nonos-bootloader/src/handoff/types/handoff.rs:29-49`](../../nonos-bootloader/src/handoff/types/handoff.rs#L29-L49 "BootHandoffV1")). Its first fields are `magic`, `version` and `size`. The constants file holds the magic value `0x4E4F4E4F`, the layout version 3 and `MAX_CMDLINE_LEN` ([`src/boot/handoff/types/constants.rs:21-23`](../../src/boot/handoff/types/constants.rs#L21-L23 "MAX_CMDLINE_LEN")).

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
| `dma` | the DMA state at the jump, read only when `DMA_HANDOFF` is set: the PCI endpoints left with Bus Master on and why, the range the framebuffer scans out of, and whether the firmware had DMA protection on ([`src/boot/handoff/types/dma.rs:57-66`](../../src/boot/handoff/types/dma.rs#L57-L66 "DmaHandoff")) |

The `flags` word uses these bits, as listed in the `flags` module ([`src/boot/handoff/types/constants.rs:37-72`](../../src/boot/handoff/types/constants.rs#L37-L72 "flags")):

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
| 19 | `DMA_HANDOFF` | `dma` holds the DMA state at the jump. The loader of this release does not set it: the record is all zero and the kernel reads nothing from it |

The loader `build_handoff_flags` sets the framebuffer, ACPI, Secure Boot, attestation, TPM, SMEP, SMAP and UMIP bits from what it found, and sets `WX`, `NXE` and `IDMAP_PRESERVED` on every boot ([`nonos-bootloader/src/handoff/prepare/flags.rs:20-57`](../../nonos-bootloader/src/handoff/prepare/flags.rs#L20-L57 "build_handoff_flags")). The install bit and the profile bits come from the boot menu: `handoff_flag` adds `INSTALL_REQUESTED` ([`nonos-bootloader/src/handoff/types/constants.rs:37-38`](../../nonos-bootloader/src/handoff/types/constants.rs#L37-L38 "INSTALL_REQUESTED")), and the chosen mode adds its `PROFILE_*` bit ([`nonos-bootloader/src/menu/types/mode.rs:61-64`](../../nonos-bootloader/src/menu/types/mode.rs#L61-L64 "handoff_flag")). `DMA_CONSENT` comes from the No DMA protection setting of the menu, which the loader keeps in a boot-service-only firmware variable and reads at handoff (`nonos-bootloader/src/boot_entry/vars.rs`, `nonos-bootloader/src/handoff/exit/gather.rs`); an emulation build sets it itself. Like `FB_REFUSED` it was added without a change of the handoff version, and other loaders must leave bit 17 clear. `RNG_FIRMWARE` was added in the same way: the loader keeps whether EFI_RNG_PROTOCOL answered in the collection that made the seed (`nonos-bootloader/src/entropy/vouch.rs`), and a loader that predates it leaves bit 18 clear, which the kernel reads as a seed no device vouched for.

`FB_REFUSED` was added without a change of the layout or of `HANDOFF_VERSION`, and a loader that predates it leaves it clear. The loader sets it whenever it hands over no framebuffer, and puts its reason in the otherwise empty `fb.pixel_format`: bits 0 to 7 a code (0 no Graphics Output Protocol, 1 PixelBltOnly only, 2 only PixelBitMask modes that are not 32-bit RGB or BGR, 3 a framebuffer that does not cover its mode), bits 8 to 15 the bits per pixel of the deepest refused PixelBitMask mode with code 2 and 0 otherwise, and the rest 0 (`nonos-bootloader/src/display/gop/refusal_word.rs`). The kernel decodes it in `src/boot/handoff/types/refusal.rs`: a handoff with `FB_AVAILABLE` and `FB_REFUSED` both is refused like any other contradiction in the framebuffer check; a code or a bit it does not know is `Unknown`, said and never trusted; with neither bit set the loader gave no reason. It says the reason once at boot (`[GOP] no framebuffer handed over: ...`) and hands it to userland through `nonos_display_refusal` (the fifth argument of GDIM). Other loaders that build this handoff, the aarch64 ones among them, must leave bit 16 clear.

A few sizes are fixed by the code:

- Each memory map entry is a `MemoryMapEntry`: type, padding, physical start, virtual start, page count and attributes, 40 bytes in all ([`src/boot/handoff/types/memory.rs:46-53`](../../src/boot/handoff/types/memory.rs#L46-L53 "MemoryMapEntry")). Only entries of type `CONVENTIONAL`, 7, count as usable RAM ([`src/boot/handoff/types/memory.rs:29`](../../src/boot/handoff/types/memory.rs#L29 "CONVENTIONAL")).
- The `AttestPolicy` block is asserted at build time to be 176 bytes ([`nonos-bootloader/src/handoff/types/security.rs:52`](../../nonos-bootloader/src/handoff/types/security.rs#L52 "AttestPolicy")).
- The DMA record is 152 bytes and names at most `MAX_DMA_MASTERS`, 16, endpoints ([`src/boot/handoff/types/dma.rs:24`](../../src/boot/handoff/types/dma.rs#L24 "MAX_DMA_MASTERS")); both sides assert its layout and the 2160 bytes of the whole structure at build time ([`src/boot/handoff/types/layout.rs:25`](../../src/boot/handoff/types/layout.rs#L25 "BootHandoffV1")).
- The firmware table holds at most `MAX_FIRMWARE_ENTRIES`, 64 ([`src/boot/handoff/types/firmware.rs:17`](../../src/boot/handoff/types/firmware.rs#L17 "MAX_FIRMWARE_ENTRIES")).
- The command line is read up to `MAX_CMDLINE_LEN`, 4096 bytes ([`src/boot/handoff/types/constants.rs:23`](../../src/boot/handoff/types/constants.rs#L23 "MAX_CMDLINE_LEN")). The `cmdline` reader returns nothing for a pointer above 48 bits or for a control byte other than tab, line feed or carriage return ([`src/boot/handoff/types/handoff.rs:81-114`](../../src/boot/handoff/types/handoff.rs#L81-L114 "cmdline")).

## What the kernel checks

`init_handoff` accepts the handoff once and checks it in this order ([`src/boot/handoff/api/init.rs:51-83`](../../src/boot/handoff/api/init.rs#L51-L83 "init_handoff")):

1. The pointer is non-zero, 8-byte aligned and canonical.
2. `magic`, `version` and `size` match this kernel `BootHandoffV1` exactly.
3. Three pointers fit in 48 bits, the `MAX_PHYS_PTR` limit ([`src/boot/handoff/api/init.rs:32`](../../src/boot/handoff/api/init.rs#L32 "MAX_PHYS_PTR")): the framebuffer when `FB_AVAILABLE` is set, the memory map, and the RSDP when `ACPI_AVAILABLE` is set. Otherwise the result is `InvalidData` ([`src/boot/handoff/api/init.rs:89-99`](../../src/boot/handoff/api/init.rs#L89-L99 "FB_AVAILABLE")).
4. `validate_security` runs four checks ([`src/boot/handoff/api/security/orchestrator.rs:25-31`](../../src/boot/handoff/api/security/orchestrator.rs#L25-L31 "validate_security")). The random seed must not be all zero, or the result is `WeakEntropy` ([`src/boot/handoff/api/security/entropy.rs:25-28`](../../src/boot/handoff/api/security/entropy.rs#L25-L28 "WeakEntropy")). When a memory map is present, its entry size must equal the entry size the kernel uses, or the result is `MemoryMapEntrySize` ([`src/boot/handoff/api/security/orchestrator.rs:25-27`](../../src/boot/handoff/api/security/orchestrator.rs#L25-L27 "validate_security")). When `FB_AVAILABLE` is set, the framebuffer needs a non-zero width, height and stride, a stride of at least one row of pixels, and a frame that fits its size, or the result is `FramebufferGeometry` ([`src/boot/handoff/api/security/framebuffer.rs:28-54`](../../src/boot/handoff/api/security/framebuffer.rs#L28-L54 "FB_AVAILABLE")). The entry point must lie inside the 256 MiB `KERNEL_IMAGE_WINDOW` above `KERNEL_BASE`, or in the low half above 1 MiB ([`src/boot/handoff/api/security/entry_point.rs:26-38`](../../src/boot/handoff/api/security/entry_point.rs#L26-L38 "KERNEL_BASE")).
5. A second call fails with `AlreadyInitialized`.

Each failure is one `HandoffError` with a fixed text, such as `Invalid handoff magic value` or `Bootloader entropy seed is all zero` ([`src/boot/handoff/api/error/handoff_error.rs:24-51`](../../src/boot/handoff/api/error/handoff_error.rs#L24-L51 "HandoffError")). A version or size mismatch is a refusal, so a loader and a kernel built for different handoff versions do not boot together.

On failure `kernel_entry` prints `[NONOS] Handoff FAIL` and `[NONOS] Handoff ERR:` with the error text on the [serial console](../overview/glossary-rollback-index.md#serial-console), then calls `vga_fallback` ([`src/entry/fallback.rs:17-26`](../../src/entry/fallback.rs#L17-L26 "vga_fallback")). `vga_fallback` writes `NONOS <version> <channel> - No framebuffer available` into the legacy VGA text buffer at `0xB8000` and halts ([`src/entry/fallback.rs:17-46`](../../src/entry/fallback.rs#L17-L46 "vga_fallback")). The comment of the panic handler says the VGA text buffer is invisible on UEFI machines, which is why the handler also calls `panic_screen` ([`src/sys/boot_log/mod.rs:26-29`](../../src/sys/boot_log/mod.rs#L26-L29 "panic_screen")). A refused handoff has no such step: its only mark on the framebuffer is the breadcrumb segment described under [kernel entry](boot-handoff-init.md#kernel-entry). What a given panel shows here was not tested on hardware in this release. See [panic and boot stop](panic-and-boot-stop.md).
