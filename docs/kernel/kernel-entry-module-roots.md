# Kernel entry helpers and module roots

This page covers the `mod.rs` roots of `boot`, `entry`, `elf`, `syscall`, `sched` and the `log` compatibility paths, the entry helpers, and the read-only views in `capabilities::watch`: what each declares, what it re-exports, and who reaches the kernel through it; part of [The kernel](README.md).

## boot

`src/boot/mod.rs` declares the boot layer ([`src/boot/mod.rs:21-29`](../../src/boot/mod.rs#L21-L29 "entry_marker")):

| Module | Visibility | Content |
|---|---|---|
| `entry_marker`, `firmware`, `handoff` | public | the entry marker, firmware blobs and the loader handoff |
| `main` | public, x86_64 only | the bring-up sequence, `init_core_systems` among it |
| `panic` | crate | the panic path |
| `stop` | private | `stop` and `stop_with` |

It re-exports the handoff queries `get_handoff`, `is_initialized` and `total_memory`, the handoff types and constants, six interrupt and halt helpers from `panic`, and `stop` and `stop_with` ([`src/boot/mod.rs:31-36`](../../src/boot/mod.rs#L31-L36 "stop")). `crate::boot::stop` is how the bring-up ends on a failed step, for example a failed GDT install ([`src/boot/main/core_init/cpu_tables.rs:27-29`](../../src/boot/main/core_init/cpu_tables.rs#L27-L29 "stop")). The handoff is described in [Boot handoff](boot-handoff.md) and the stop in [Panic and boot stop](panic-and-boot-stop.md).

## entry

`src/entry/mod.rs` declares `fallback`, `oom` and `security`, and re-exports `handle_oom` ([`src/entry/mod.rs:20-24`](../../src/entry/mod.rs#L20-L24 "handle_oom")). The three are reached from these places:

| Function | Caller | What it does |
|---|---|---|
| `vga_fallback` | `kernel_entry`, when the loader passed no handoff or the handoff fails its checks ([`src/nonos_main.rs:79-81`](../../src/nonos_main.rs#L79-L81 "vga_fallback"), [`src/nonos_main.rs:101`](../../src/nonos_main.rs#L101 "vga_fallback")) | on x86_64, fills the 80 by 25 text buffer at `0xB8000` and writes one line, then halts on every architecture ([`src/entry/fallback.rs:17-46`](../../src/entry/fallback.rs#L17-L46 "vga_fallback")) |
| `handle_oom` | the `alloc_error_handler` of the crate ([`src/lib.rs:74-78`](../../src/lib.rs#L74-L78 "handle_oom")) | prints the size and alignment asked, the mmap and surface accounting, then takes the panic path: wipe, power off ([`src/entry/oom.rs:28-42`](../../src/entry/oom.rs#L28-L42 "handle_oom")) |
| `log_security_status` | `kernel_entry` ([`src/nonos_main.rs:106`](../../src/nonos_main.rs#L106 "log_security_status")) | prints whether the kernel signature was verified and whether Secure Boot is on ([`src/entry/security.rs:17-29`](../../src/entry/security.rs#L17-L29 "log_security_status")) |
| `apply_boot_seed` | `init_core_systems` ([`src/boot/main/core_init/init_core_systems.rs:71`](../../src/boot/main/core_init/init_core_systems.rs#L71 "apply_boot_seed")) | hands the loader seed to the kernel CSPRNG, reporting only whether it arrived ([`src/entry/security.rs:36-41`](../../src/entry/security.rs#L36-L41 "apply_boot_seed")) |

`handle_oom` allocates nothing: it writes through the serial `Line`, which needs no allocator ([`src/entry/oom.rs:17-22`](../../src/entry/oom.rs#L17-L22 "allocate")).

## elf

`src/elf/mod.rs` declares `aslr`, `errors`, `loader` and `types` ([`src/elf/mod.rs:20-23`](../../src/elf/mod.rs#L20-L23 "loader")) and re-exports at its root the ELF structures `ElfHeader`, `ProgramHeader`, `SectionHeader`, `DynamicEntry`, `RelaEntry` and `Symbol`, the constant modules and `ELF_MAGIC` ([`src/elf/mod.rs:25-30`](../../src/elf/mod.rs#L25-L30 "ELF_MAGIC")), `ElfError` and `ElfResult` ([`src/elf/mod.rs:32`](../../src/elf/mod.rs#L32 "ElfError")), the loader entry points ([`src/elf/mod.rs:34`](../../src/elf/mod.rs#L34 "load_elf_entry_into")) and `AslrManager` ([`src/elf/mod.rs:36`](../../src/elf/mod.rs#L36 "AslrManager")). How a capsule image is loaded is in [Processes and capsule spawn: install](processes-and-spawn-install.md).

`userland/kernel_proofs/src/elf` and `userland/elf_loader_proofs/src/elf` mount `src/elf/errors` and `src/elf/types` by `#[path]`, not this root ([`userland/kernel_proofs/src/elf/mod.rs:19-22`](../../userland/kernel_proofs/src/elf/mod.rs#L19-L22 "types")).

## syscall

`src/syscall/mod.rs` declares the nine modules of the syscall layer: `abi`, `caps`, `contract`, `dispatch`, `entry`, `microkernel`, `numbers`, `types` and `validation` ([`src/syscall/mod.rs:23-31`](../../src/syscall/mod.rs#L23-L31 "validation")). It re-exports `caps` again as `capabilities`, `current_caps`, the contract `dispatch` as `contract_dispatch` with `Capability` and `SyscallArgs`, `handle_syscall`, `SyscallNumber`, and `errno`, `errnos` and `SyscallResult` ([`src/syscall/mod.rs:33-38`](../../src/syscall/mod.rs#L33-L38 "contract_dispatch")). The `capabilities` name is what the process block uses for its token type ([`src/process/core/pcb_ops.rs:21`](../../src/process/core/pcb_ops.rs#L21 "capabilities")). The entry and dispatch are in [System calls](syscalls.md).

`src/syscall/validation/mod.rs` holds no code and re-exports nothing. It names the one usercopy implementation, `crate::usercopy`, which syscall handlers call directly, so no second validator duplicates its page walk ([`src/syscall/validation/mod.rs:17-22`](../../src/syscall/validation/mod.rs#L17-L22 "usercopy")). Those functions are `validate_user_read` and `validate_user_write` ([`src/usercopy/validate.rs:26-30`](../../src/usercopy/validate.rs#L26-L30 "validate_user_read")), `copy_from_user` and `copy_to_user` ([`src/usercopy/copy.rs:27-34`](../../src/usercopy/copy.rs#L27-L34 "copy_from_user")) and `read_user_string` ([`src/usercopy/string.rs:26`](../../src/usercopy/string.rs#L26 "read_user_string")).

## sched

`src/sched` is a forwarding layer over `src/process/scheduler`; its root says no code, export or state may be added to it ([`src/sched/mod.rs:17-22`](../../src/sched/mod.rs#L17-L22 "FROZEN")). `sched/mod.rs` re-exports six scheduler modules and their items, and the context type ([`src/sched/mod.rs:24-48`](../../src/sched/mod.rs#L24-L48 "yield_now")). `sched/scheduler/mod.rs` aliases six more and their entry points, `dispatch` under the old name `process` ([`src/sched/scheduler/mod.rs:21-36`](../../src/sched/scheduler/mod.rs#L21-L36 "process")), so older `crate::sched::scheduler::*` paths still resolve ([`src/sched/scheduler/mod.rs:17-19`](../../src/sched/scheduler/mod.rs#L17-L19 "Forwarding")).

Callers still use both paths. The timer tick wakes sleepers and clears the reschedule flag through `crate::sched::scheduler` ([`src/interrupts/timer/tick.rs:47`](../../src/interrupts/timer/tick.rs#L47 "check_sleeping_processes"), [`src/interrupts/timer/tick.rs:68-70`](../../src/interrupts/timer/tick.rs#L68-L70 "need_reschedule")), the wake timer asks it for the next wake ([`src/arch/x86_64/interrupt/apic/preemption/wake_timer.rs:78`](../../src/arch/x86_64/interrupt/apic/preemption/wake_timer.rs#L78 "next_wake")), and capability waits sleep and wake through `crate::sched` ([`src/capabilities/calls.rs:95-96`](../../src/capabilities/calls.rs#L95-L96 "sleep_until_unless_woken"), [`src/capabilities/held.rs:113-117`](../../src/capabilities/held.rs#L113-L117 "wake_process")). How the scheduler works is in [Scheduler and SMP](scheduler-and-smp.md).

## log compatibility paths

`src/log/compat.rs` keeps three older module names for the log API: `logger` re-exports the manager, `log`, `log_critical`, `try_get_logger`, `Severity` and the log macros ([`src/log/compat.rs:20-28`](../../src/log/compat.rs#L20-L28 "logger")); `nonos_logger` re-exports the manager, backends, entry type, `LOGGER`, `PANIC_MODE` and `RAM_BUF_SIZE` ([`src/log/compat.rs:30-35`](../../src/log/compat.rs#L30-L35 "nonos_logger")); `simple_logger` is all of `nonos_logger` ([`src/log/compat.rs:37-39`](../../src/log/compat.rs#L37-L39 "simple_logger")). `log` keeps `compat` private and re-exports the three names ([`src/log/mod.rs:53-55`](../../src/log/mod.rs#L53-L55 "compat")).

They are still in use: the APIC id latch, the I/O APIC init, the HPET and timer init and the alignment and bound exception handlers log through `crate::log::logger` ([`src/arch/x86_64/interrupt/apic/boot_id.rs:44`](../../src/arch/x86_64/interrupt/apic/boot_id.rs#L44 "logger"), [`src/arch/x86_64/time/timer/init.rs:48-51`](../../src/arch/x86_64/time/timer/init.rs#L48-L51 "nonos_logger"), [`src/interrupts/handlers/exceptions/alignment.rs:43`](../../src/interrupts/handlers/exceptions/alignment.rs#L43 "logger")). The log itself is in [Logging](logging.md).

## capabilities::watch

`src/capabilities/watch.rs` gives read-only views of the capability core; each takes the core lock for one read through `with`, which answers `None` before any table opened ([`src/capabilities/watch.rs:16-18`](../../src/capabilities/watch.rs#L16-L18 "lock"), [`src/capabilities/held.rs:106-111`](../../src/capabilities/held.rs#L106-L111 "with")):

- `members(pid)`: the pids of the process whose table is at `pid`, the leader first, or an empty vector when no live table is open there ([`src/capabilities/watch.rs:25-33`](../../src/capabilities/watch.rs#L25-L33 "members")).
- `in_call(pid)`: whether a thread of that process is inside an endpoint call; false when no live table is open ([`src/capabilities/watch.rs:35-42`](../../src/capabilities/watch.rs#L35-L42 "in_call")).

`capabilities` exports the module ([`src/capabilities/mod.rs:30`](../../src/capabilities/mod.rs#L30 "watch")). Its one caller is the `life` case of the attack suite, built only with the `nonos-capsule-attack` feature and never in a release ([`src/userspace/mod.rs:44-45`](../../src/userspace/mod.rs#L44-L45 "capsule_attack"), [`src/userspace/capsule_attack/mod.rs:22-23`](../../src/userspace/capsule_attack/mod.rs#L22-L23 "compile_error")): it waits until a spawned process shows all its threads, and for the kill case one of them in a call, before it ends the process ([`src/userspace/capsule_attack/life.rs:55-58`](../../src/userspace/capsule_attack/life.rs#L55-L58 "members")).

## Tests

None of these roots is mounted by a proof crate. `kernel_proofs` mounts parts below some of them: `src/elf/errors` and `src/elf/types` (above), and `src/syscall/abi`, `src/syscall/numbers` and `src/syscall/types/result.rs` ([`userland/kernel_proofs/src/syscall/mod.rs:3-17`](../../userland/kernel_proofs/src/syscall/mod.rs#L3-L17 "result")).
