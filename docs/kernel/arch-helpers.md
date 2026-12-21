# Architecture helpers

The small functions in `src/arch` that give the rest of the kernel one call for a CPU step each architecture does differently, with their callers; part of [The kernel](README.md).

## Parts

- This page: the console, cache flushes, interrupt masking, idling, halting, the stack pointer, the outgoing task state, the wake timer and the page-table root.
- [Boot and platform helpers](arch-boot-and-platform.md): what the firmware handed over, PCI interrupt sources, memory types and the boot checks.
- [Power and ACPI helpers](arch-power-and-acpi.md): leaving the machine, and the ACPI capsule calls every target compiles.
- [CPU shims, user entry context and DMA coherence](arch-cpu-and-context.md): `arch::cpu`, `arch::context` and the DMA snoop answers.
- [Guest register files, hypervisor detection and VMBus](arch-guest-and-hyperv.md): `arch::guest`, the `[PLATFORM]` line and the SynIC calls.

Each helper is a free function with one `cfg(target_arch)` arm per architecture, so a caller never names an architecture type. `src/arch/mod.rs` declares the files and re-exports the helpers, as it does `run_without_interrupts` and `stack_pointer` ([`src/arch/mod.rs:67-68`](../../src/arch/mod.rs#L67-L68 "stack_pointer")).

## Console bytes

The debug console is the one byte sink every architecture brings up first; x86_64 drives the PC 16550 at I/O port 0x3F8, aarch64 and riscv64 the UART their device tree names ([`src/arch/console.rs:17-24`](../../src/arch/console.rs#L17-L24 "0x3F8")). Framing, locking and formatting stay in `sys::serial` above it.

| Function | What it does | Called from |
|---|---|---|
| `init` | Configures the UART; safe to call more than once ([`src/arch/console.rs:31-39`](../../src/arch/console.rs#L31-L39 "init")) | `sys::serial` init ([`src/sys/serial/core.rs:59-60`](../../src/sys/serial/core.rs#L59-L60 "console::init")) |
| `is_available` | True once the console accepts bytes; false on an architecture without one ([`src/arch/console.rs:41-51`](../../src/arch/console.rs#L41-L51 "is_available")) | `sys::serial` ([`src/sys/serial/core.rs:104-105`](../../src/sys/serial/core.rs#L104-L105 "is_available")) |
| `write_byte` | Sends one byte, waiting a bounded time for room; aarch64 writes the boot panel first, then the UART ([`src/arch/console.rs:53-68`](../../src/arch/console.rs#L53-L68 "write_byte")) | `sys::serial` ([`src/sys/serial/core.rs:78-80`](../../src/sys/serial/core.rs#L78-L80 "write_byte_unkept")) and the development attestation dump ([`src/userspace/init/dev_attest.rs:60`](../../src/userspace/init/dev_attest.rs#L60 "write_byte")) |

## Cache flush

`flush_and_fence(va, len)` writes the span out of the data caches, drops it there and then fences, so the flush is ordered before a mapping change or a doorbell ([`src/arch/cache_flush.rs:17-18`](../../src/arch/cache_flush.rs#L17-L18 "doorbell")). An empty span flushes nothing and still fences ([`src/arch/cache_flush.rs:28-36`](../../src/arch/cache_flush.rs#L28-L36 "flush_and_fence")). The lines come from `cache_span::lines`, which returns nothing for an empty span, a span that wraps or a line size that is not a power of two ([`src/arch/cache_span.rs:27-38`](../../src/arch/cache_span.rs#L27-L38 "lines")).

| Architecture | Line size | Flush, then fence |
|---|---|---|
| x86_64 | 64 bytes ([`src/arch/cache_flush.rs:38-41`](../../src/arch/cache_flush.rs#L38-L41 "line_bytes")) | `clflush` per line, then `mfence` ([`src/arch/cache_line_ops.rs:23-26`](../../src/arch/cache_line_ops.rs#L23-L26 "clflush"), [`src/arch/cache_line_ops.rs:39-42`](../../src/arch/cache_line_ops.rs#L39-L42 "mfence")) |
| aarch64 | 4 bytes times 2 to the power of `CTR_EL0.DminLine` ([`src/arch/cache_flush.rs:43-49`](../../src/arch/cache_flush.rs#L43-L49 "ctr_el0")) | `dc civac` per line, then `dsb sy` ([`src/arch/cache_line_ops.rs:29-32`](../../src/arch/cache_line_ops.rs#L29-L32 "dc civac"), [`src/arch/cache_line_ops.rs:43-47`](../../src/arch/cache_line_ops.rs#L43-L47 "dsb sy")) |
| other | 64 bytes ([`src/arch/cache_flush.rs:51-54`](../../src/arch/cache_flush.rs#L51-L54 "line_bytes")) | no flush, then a sequentially consistent fence ([`src/arch/cache_line_ops.rs:48-49`](../../src/arch/cache_line_ops.rs#L48-L49 "SeqCst")) |

The hardware broker flushes a DMA range through the direct map with it ([`src/hardware/broker/dma/cache.rs:24-27`](../../src/hardware/broker/dma/cache.rs#L24-L27 "flush_and_fence")), and the aarch64 boot flushes the spin-table words it writes for a secondary CPU ([`src/arch/aarch64/boot/multicore/spin_table.rs:51`](../../src/arch/aarch64/boot/multicore/spin_table.rs#L51 "flush_and_fence")).

## Masking interrupts around a closure

`run_without_interrupts(f)` reads whether interrupts are on, masks them only if they were, runs `f` and unmasks only what it masked, so a nested scope keeps the mask of the outer one ([`src/arch/run_without_interrupts.rs:27-48`](../../src/arch/run_without_interrupts.rs#L27-L48 "run_without_interrupts")). It goes through `ArchOps`, which every architecture implements ([`src/arch/run_without_interrupts.rs:20-24`](../../src/arch/run_without_interrupts.rs#L20-L24 "ArchOps")). The CPU time call uses it to charge the running slice before it reads the record ([`src/syscall/microkernel/time/cpu_time.rs:32-34`](../../src/syscall/microkernel/time/cpu_time.rs#L32-L34 "run_without_interrupts")); the aarch64 FP/SIMD code uses it around its slot ([`src/arch/aarch64/fpu/held.rs:61`](../../src/arch/aarch64/fpu/held.rs#L61 "run_without_interrupts")).

## Idling and halting

`idle::wait_for_interrupt` opens interrupts, waits for one and closes them again, using the one instruction pairing each architecture has that cannot lose a wake already pending ([`src/arch/idle.rs:19-26`](../../src/arch/idle.rs#L19-L26 "pending")). x86_64 calls its own idle routine; aarch64 enters a PSCI standby state where the device tree offers one, else `wfi`; any other target spins once ([`src/arch/idle.rs:28-46`](../../src/arch/idle.rs#L28-L46 "wait_for_interrupt")). The scheduler idle path calls it between its accounting marks ([`src/process/scheduler/preemption/yield_body/idle.rs:33-35`](../../src/process/scheduler/preemption/yield_body/idle.rs#L33-L35 "wait_for_interrupt")).

`halt_loop` never returns: it calls `halt` of the active `ArchOps` backend ([`src/arch/halt.rs:24-27`](../../src/arch/halt.rs#L24-L27 "halt_loop"), [`src/arch/abi.rs:38`](../../src/arch/abi.rs#L38 "halt")). The boot stop screen ([`src/boot/stop.rs:52`](../../src/boot/stop.rs#L52 "halt_loop")), the panic path when it parks ([`src/boot/panic/end.rs:53`](../../src/boot/panic/end.rs#L53 "halt_loop")) and the early platform checks that cannot continue ([`src/kernel_core/init/platform/entropy.rs:43`](../../src/kernel_core/init/platform/entropy.rs#L43 "halt_loop")) end in it.

## The stack pointer

`stack_pointer` returns the stack pointer of the calling frame: `rsp` on x86_64, `sp` on aarch64, 0 elsewhere ([`src/arch/stack_pointer.rs:23-49`](../../src/arch/stack_pointer.rs#L23-L49 "stack_pointer")). It is read for entropy and stack-depth checks and never turned into a pointer ([`src/arch/stack_pointer.rs:19-21`](../../src/arch/stack_pointer.rs#L19-L21 "entropy")). The entropy pool mixes it in ([`src/crypto/util/rng/entropy/collect/pool.rs:73`](../../src/crypto/util/rng/entropy/collect/pool.rs#L73 "stack_pointer")).

## The outgoing task state

| Function | What it does | Called from |
|---|---|---|
| `keep_outgoing_user_state` | On aarch64, saves the FP/SIMD registers of the current task into its slot, leaving the unit trapping, and its TPIDR_EL0 in its PCB, before the task is requeued; x86_64 keeps its registers through `save_fpu_state` ([`src/arch/outgoing.rs:19-31`](../../src/arch/outgoing.rs#L19-L31 "keep_outgoing_user_state")) | the context switch, right after `save_fpu_state` ([`src/process/scheduler/preemption/switch.rs:39-40`](../../src/process/scheduler/preemption/switch.rs#L39-L40 "keep_outgoing_user_state")) |
| `resume_own_user_state` | On aarch64, loads the SME state back when the switch picks the same task, since in streaming mode its next instruction need not trap ([`src/arch/outgoing.rs:33-41`](../../src/arch/outgoing.rs#L33-L41 "resume_own_user_state")) | the switch, when it returns to the same task ([`src/process/scheduler/preemption/switch.rs:69-70`](../../src/process/scheduler/preemption/switch.rs#L69-L70 "resume_own_user_state")) |

## The wake timer

On x86_64 each CPU timer is one-shot, so a timed sleep ends at its own deadline; `backstop`, `fired` and `sleeper` are those of the local APIC ([`src/arch/wake_timer.rs:17-24`](../../src/arch/wake_timer.rs#L17-L24 "backstop")). aarch64 and riscv64 keep a periodic tick: `fired` returns `None`, `backstop` and `sleeper` do nothing ([`src/arch/wake_timer.rs:26-38`](../../src/arch/wake_timer.rs#L26-L38 "sleeper")).

| Function | Called from |
|---|---|
| `fired` | the timer interrupt, which handles a firing that is only a sleeper deadline apart from the tick ([`src/interrupts/timer/tick.rs:85-89`](../../src/interrupts/timer/tick.rs#L85-L89 "fired")) |
| `backstop` | idle entry, so a CPU about to halt has a timer coming ([`src/process/accounting/idle.rs:34-35`](../../src/process/accounting/idle.rs#L34-L35 "backstop")) |
| `sleeper` | the sleep path, to arm the timer sooner for a deadline before the next firing ([`src/process/scheduler/dispatch/sleep_enter.rs:71-73`](../../src/process/scheduler/dispatch/sleep_enter.rs#L71-L73 "sleeper")) |

## The page-table root

`active_page_table_root` returns the root the paging hardware holds now, read through `arch::paging::read_root` on every architecture ([`src/arch/active_page_table_root.rs:20-25`](../../src/arch/active_page_table_root.rs#L20-L25 "read_root")). The user copy walk masks it to the table address ([`src/usercopy/walk/root.rs:32-34`](../../src/usercopy/walk/root.rs#L32-L34 "active_page_table_root")).

## Kernel helpers outside the arch layer

One small helper in `src/memory` has no page of its own.

| Helper | What it does |
|---|---|
| `read_process_memory` | Lets a process read its own memory: a pid other than the caller is `-1`, an empty buffer reads 0 bytes, and the copy is cut at the end of the VMA holding the address, `-14` when none holds it ([`src/memory/api.rs:23-45`](../../src/memory/api.rs#L23-L45 "read_process_memory")). The copy runs after the VMA lock is dropped, since it can fault a page in ([`src/memory/api.rs:31-34`](../../src/memory/api.rs#L31-L34 "VMA lock")). `crate::memory` re-exports it ([`src/memory/mod.rs:60`](../../src/memory/mod.rs#L60 "read_process_memory")). |
