# boot and entry

`src/boot/` is the bridge from the loader to the running kernel: it takes the handoff the UEFI loader passes, checks it, brings up the pre-kernel systems, and owns the lowest-level output: the VGA text surface, the serial print macros, and the kernel panic handler. `src/entry/` is the handful of last-resort handlers the boot path installs: out of memory, no framebuffer, and the one-time security-status log.

Neither module is the first instruction of the program. That is `kernel_entry` in [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry"), the function the x86_64 `_start` trampoline in `src/arch/x86_64/asm/start.S` jumps to with the handoff pointer in `rdi`. `kernel_entry` drives boot, then entry, then hands the running system to [kernel_core](kernel-core.md). (aarch64 arrives elsewhere, at `kernel_entry` in `arch::aarch64::boot`, with a device tree instead of a handoff; [`src/nonos_main.rs:56-63`](../../src/nonos_main.rs#L56-L63 "kernel_entry") notes the two entries.)

## The boot sequence

```mermaid
flowchart TB
    start["_start (arch/x86_64/asm/start.S)"] --> ke["kernel_entry<br/>nonos_main.rs:52"]
    ke --> ih["init_handoff(ptr)<br/>boot/handoff/api/init.rs:44"]
    ih -->|invalid| fb["vga_fallback()<br/>entry/fallback.rs:17"]
    ih -->|valid| iv["is_valid()<br/>boot/handoff/types/handoff.rs:50"]
    iv --> ics["init_core_systems<br/>boot/main/core_init"]
    ics --> sec["log_security_status<br/>entry/security.rs:17"]
    ics --> kh["KernelHandoff::from_x86_64<br/>boot/handoff/kernel_handoff/x86_64/from.rs:29"]
    kh --> mi["kernel_core::microkernel_init<br/>init/entry/microkernel_init.rs:33"]
    mi --> mm["kernel_core::microkernel_main<br/>init/entry/microkernel_main.rs:26"]
    mm --> ri["userspace::run_init()"]

    panic["any panic"] --> ph["#[panic_handler]<br/>boot/panic/handler.rs:46"]
    oom["alloc failure"] --> oh["handle_oom<br/>entry/oom.rs:46"]
```

The loader passes a `BootHandoffV1` by pointer. `init_handoff` stores it after `is_valid` checks its magic, version and size; an invalid or missing handoff ends at `vga_fallback`, which writes to the VGA text buffer and halts. `init_core_systems` brings up the pre-kernel systems (ACPI tables, the CPU tables, the syscall MSRs and memory encryption) and then the `BootHandoffV1` is turned into the arch-neutral `KernelHandoff` the core consumes. From there control passes to `kernel_core`.

## The subtree

```
src/boot/
  mod.rs              module root
  stop.rs             fatal boot stop
  entry_marker.rs     paint a boot breadcrumb to the framebuffer
  firmware.rs         firmware blob lookup
  handoff/            the loader -> kernel contract
    types/            BootHandoffV1 and the framebuffer/memory/security/firmware views
    api/              init_handoff, query, profile, cleanup, the security orchestrator
    kernel_handoff/   KernelHandoff<'a> and the per-arch conversion into it
  main/               (x86_64) pre-kernel bring-up
    core_init/        init_core_systems: ACPI tables, CPU tables, syscall MSRs
    init_memory_encryption.rs
  panic/              #[panic_handler], halt, IRQ control
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `kernel_entry` | [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry") | The C entry the loader jumps to; drives boot then entry then core. |
| `struct BootHandoffV1` | [`src/boot/handoff/types/handoff.rs:28`](../../src/boot/handoff/types/handoff.rs#L28 "BootHandoffV1") | The loader/kernel contract: memory map, framebuffer, security, entropy. |
| `BootHandoffV1::is_valid` | [`src/boot/handoff/types/handoff.rs:50`](../../src/boot/handoff/types/handoff.rs#L50 "is_valid") | Checks the magic of the handoff, version and size. |
| `init_handoff` | [`src/boot/handoff/api/init.rs:51`](../../src/boot/handoff/api/init.rs#L51 "init_handoff") | Validates and stores the handoff for the rest of boot to read. |
| `get_handoff` | [`src/boot/handoff/api/query.rs:28`](../../src/boot/handoff/api/query.rs#L28 "get_handoff") | Returns the stored handoff. |
| `struct KernelHandoff<'a>` | [`src/boot/handoff/kernel_handoff/handoff.rs:30`](../../src/boot/handoff/kernel_handoff/handoff.rs#L30 "KernelHandoff") | The arch-neutral view the core consumes. |
| `from_x86_64` | [`src/boot/handoff/kernel_handoff/x86_64/from.rs:29`](../../src/boot/handoff/kernel_handoff/x86_64/from.rs#L29 "from_x86_64") | Turns a `BootHandoffV1` into a `KernelHandoff`. |
| `init_core_systems` | `src/boot/main/` (via `main/mod.rs`) | Pre-kernel ACPI/CPU-table/syscall-MSR bring-up. |
| `#[panic_handler] panic` | `src/boot/panic/handler.rs:46` | Serial + VGA panic, panic IPI to the other cores, then halt. |
| `halt_loop` | [`src/boot/panic/interrupts.rs:21`](../../src/boot/panic/interrupts.rs#L21 "halt_loop") | The final halt the panic and fallback paths end in. |
| `stop` | [`src/boot/stop.rs:28`](../../src/boot/stop.rs#L28 "stop") | Fatal boot stop with a step and a detail. |

## entry

`src/entry/` is flat: four files, each a handler the boot path installs.

| Item | Where | What it does |
|---|---|---|
| `handle_oom` | [`src/entry/oom.rs:28`](../../src/entry/oom.rs#L28 "handle_oom") | The alloc-error handler: dumps the memory map and surface accounting, then halts. |
| wired as `#[alloc_error_handler]` | [`src/lib.rs:77-78`](../../src/lib.rs#L77-L78 "handle_oom") | The crate global allocation-failure handler calls `entry::handle_oom`. |
| `vga_fallback` | [`src/entry/fallback.rs:17`](../../src/entry/fallback.rs#L17 "vga_fallback") | Writes to the VGA buffer and halts when there is no usable framebuffer. |
| `log_security_status` | [`src/entry/security.rs:17`](../../src/entry/security.rs#L17 "log_security_status") | Logs the secure-boot of the boot and signature status. |
| `apply_boot_seed` | [`src/entry/security.rs:36`](../../src/entry/security.rs#L36 "apply_boot_seed") | Applies the loader RNG seed, from `init_core_systems`, before the baseline draws. |

`handle_oom` reaches back into the core `dump_surface_accounting` (`src/kernel_core/surface_registry/`) and into `crate::syscall::microkernel::memory` for the memory map, so the out-of-memory report names what was mapped when the allocation failed. `apply_boot_seed` applies the loader `rng.seed32` through `crate::crypto::rng` and then wipes the boot seed.

## Wiring

- **Called by:** the `_start` trampoline (through `kernel_entry`), the global alloc handler ([`src/lib.rs:76`](../../src/lib.rs#L76 "alloc_error_handler")), and every panic.
- **Calls into:** [kernel_core](kernel-core.md) (hands it the `KernelHandoff`, and `microkernel_main` calls `boot::stop` on a refusal), [crypto](crypto.md) (the RNG seed), [memory](memory.md) and the surface registry (the OOM report), and `src/sys/` serial for output.

## See also

- [Boot handoff](../kernel/boot-handoff.md): the handoff record from the behavior side.
- [kernel_core](kernel-core.md): what runs after the handoff is accepted.
- [Panic and boot stop](../kernel/panic-and-boot-stop.md): what a panic and a stop do.
- [Boot chain and signatures](../security/boot-chain-and-signatures.md): the checks the loader runs before any of this.
