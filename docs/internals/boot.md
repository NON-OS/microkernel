# boot and entry

`src/boot/` takes the handoff the UEFI loader passes, refuses one whose shape, magic, version, pointers or content checks fail, brings up the x86_64 pre-kernel systems, and owns the two ways a boot ends early: `boot::stop` for a step that cannot go on and the kernel panic handler. `src/entry/` holds the last-resort handlers the boot path installs: out of memory, no framebuffer, the boot seed and the security-status log. A handoff is accepted once, and nothing after `init_handoff` reads a handoff that has not passed every check ([`src/boot/handoff/api/init.rs:52`](../../src/boot/handoff/api/init.rs#L52 "init_handoff")).

Neither module holds the first instruction. On x86_64 that is `_start` in `src/arch/x86_64/asm/start.S`, which jumps to `kernel_entry` with the handoff pointer in `rdi` ([`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry")).

## The boot sequence

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    loader["UEFI loader"] -->|rdi handoff pointer| ke["kernel_entry"]
    ke -->|plausible pointer| ih["init_handoff"]
    ih -->|any check fails| fb["vga_fallback halt"]
    ih -->|accepted once| ics["init_core_systems"]
    ics -->|preemption timer fails| stop["boot::stop"]
    ics -->|baseline up| kh["KernelHandoff::from_x86_64"]
    kh -->|arch-neutral view| core["kernel_core::microkernel_init"]
    core -->|any panic| panic["panic handler: stop CPUs, wipe, off"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class loader trusted
    class ke,ih,ics,kh,core ring0
    class fb,stop,panic refused
```

## Accepting the handoff

`kernel_entry` first writes, in a build with `nonos-bringup-trace`, a breadcrumb bar from the raw handoff if the pointer is `plausible` (non-null, 8-byte aligned, canonical), writes `R` to COM1, and then calls `init_handoff` ([`src/boot/handoff/api/init.rs:48`](../../src/boot/handoff/api/init.rs#L48 "plausible")). `init_handoff` checks, in order, and returns the first `HandoffError` ([`src/boot/handoff/api/error/handoff_error.rs:25`](../../src/boot/handoff/api/error/handoff_error.rs#L25 "HandoffError")):

1. the pointer is plausible (`NullPointer`);
2. `magic` is `HANDOFF_MAGIC` and `version` is `HANDOFF_VERSION` (3), and `size` is the size of `BootHandoffV1` ([`src/boot/handoff/types/constants.rs:22`](../../src/boot/handoff/types/constants.rs#L22 "HANDOFF_VERSION"));
3. the framebuffer, memory map and RSDP addresses are below 2^48 (`InvalidData`);
4. `validate_security`: the RNG seed is not all zero (`WeakEntropy`), then the memory map, framebuffer geometry and entry point ([`src/boot/handoff/api/security/orchestrator.rs:25`](../../src/boot/handoff/api/security/orchestrator.rs#L25 "validate_security"), [`src/boot/handoff/api/security/entropy.rs:25`](../../src/boot/handoff/api/security/entropy.rs#L25 "WeakEntropy"));
5. with `DMA_HANDOFF` set, the DMA record holds every rule of `dma_rule::check` (`DmaRecord`); a loader leaves the flag clear on aarch64 and on a machine with more than one PCI segment ([`src/boot/handoff/types/dma_rule.rs:35`](../../src/boot/handoff/types/dma_rule.rs#L35 "check"));
6. no handoff was accepted before (`AlreadyInitialized`).

A null pointer or any refusal ends in `vga_fallback`, which writes the legacy text buffer at `0xB8000` and halts ([`src/entry/fallback.rs:17`](../../src/entry/fallback.rs#L17 "vga_fallback")).

## Pre-kernel bring-up (x86_64)

`init_core_systems` runs serial, the time anchor, the CPU tables (which load the IDT) and ACPI tables, the APIC, the idle timer and the preemption timer, enables interrupts, then memory encryption, PCI, the loader boot seed and the platform baseline ([`src/boot/main/core_init/init_core_systems.rs:27`](../../src/boot/main/core_init/init_core_systems.rs#L27 "init_core_systems")). The order of the last two is load-bearing: the baseline draws the boot nonce and the token signing key, which fail closed on an unseeded RNG ([`src/boot/main/core_init/init_core_systems.rs:71`](../../src/boot/main/core_init/init_core_systems.rs#L71 "apply_boot_seed")). A preemption timer that will not install stops the boot ([`src/boot/main/core_init/init_core_systems.rs:46`](../../src/boot/main/core_init/init_core_systems.rs#L46 "stop")). The IOMMU probe does not run here; it runs after paging, from `microkernel_init`.

Then `kernel_entry` logs the security status, converts the handoff with `KernelHandoff::from_x86_64` and calls `microkernel_init` and `microkernel_main` ([`src/nonos_main.rs:121`](../../src/nonos_main.rs#L121 "from_x86_64")).

## Ending a boot

- `boot::stop(step, detail)` prints `[FATAL] <step>: <detail>` on serial and a notice band on the panel, since most laptops have no serial port ([`src/boot/stop.rs:28`](../../src/boot/stop.rs#L28 "stop")).
- The panic handler formats the message into a 1 KiB stack buffer, written through the fatal serial writer that takes no lock, paints the location on the GOP framebuffer, then takes `end`: stop every other CPU, wipe and power off ([`src/boot/panic/handler.rs:60`](../../src/boot/panic/handler.rs#L60 "panic_handler"), [`src/boot/panic/end.rs:30`](../../src/boot/panic/end.rs#L30 "end")). It draws no VGA text banner. A fault taken before the wipe goes straight to the wipe; one taken after it parks ([`src/boot/panic/end.rs:17`](../../src/boot/panic/end.rs#L17 "panic")).

## entry

| Item | Where | What it does |
|---|---|---|
| `handle_oom` | [`src/entry/oom.rs:28`](../../src/entry/oom.rs#L28 "handle_oom") | Without allocating, reports the failed layout and the mmap and surface accounting, then takes the panic path: wipe, power off ([`src/entry/oom.rs:41`](../../src/entry/oom.rs#L41 "fatal")). |
| `#[alloc_error_handler]` | [`src/lib.rs:80`](../../src/lib.rs#L80 "alloc_error_handler") | Routes allocation failure to `handle_oom`. |
| `vga_fallback` | [`src/entry/fallback.rs:17`](../../src/entry/fallback.rs#L17 "vga_fallback") | No usable handoff: text at `0xB8000`, then halt. |
| `log_security_status` | [`src/entry/security.rs:21`](../../src/entry/security.rs#L21 "log_security_status") | Logs the signature, the proof the loader checked and Secure Boot. |
| `apply_boot_seed` | [`src/entry/security.rs:41`](../../src/entry/security.rs#L41 "apply_boot_seed") | Applies the loader `rng.seed32` before the baseline draws, then wipes it. |

## Key types

| Item | Where |
|---|---|
| `BootHandoffV1`, `is_valid` | [`src/boot/handoff/types/handoff.rs:29`](../../src/boot/handoff/types/handoff.rs#L29 "BootHandoffV1"), [`src/boot/handoff/types/handoff.rs:52`](../../src/boot/handoff/types/handoff.rs#L52 "is_valid") |
| `get_handoff` | [`api/query.rs:28`](../../src/boot/handoff/api/query.rs#L28 "get_handoff") |
| `KernelHandoff<'a>` | [`kernel_handoff/handoff.rs:30`](../../src/boot/handoff/kernel_handoff/handoff.rs#L30 "KernelHandoff") |
| `from_x86_64` | [`kernel_handoff/x86_64/from.rs:29`](../../src/boot/handoff/kernel_handoff/x86_64/from.rs#L29 "from_x86_64") |

Paths are under `src/boot/handoff/`. `is_valid` repeats the magic, version and size checks for later readers; `init_handoff` does not call it.

## Limits

- `vga_fallback` writes a buffer that no UEFI machine shows; on such a machine only the red bar of a refused handoff and serial say why the boot stopped.
- aarch64 and riscv64 enter elsewhere, with a device tree, and are preview targets ([`src/lib.rs:34`](../../src/lib.rs#L34 "compile_error")).

## Check it yourself

```sh
cargo test --manifest-path userland/loader_handoff_proofs/Cargo.toml
grep -n 'HANDOFF_MAGIC\|HANDOFF_VERSION' src/boot/handoff/types/constants.rs
```

See also: [Boot handoff](../kernel/boot-handoff.md), [Panic and boot stop](../kernel/panic-and-boot-stop.md), [kernel_core](kernel-core.md), [Boot chain and signatures](../security/boot-chain-and-signatures.md).
