# interrupts

`src/interrupts/` turns a hardware event into a kernel action on x86_64: it builds the one IDT every CPU loads, holds the ISR trampolines and exception handlers, hands out device vectors, and runs the timer tick that drives the scheduler and the liveness heartbeat. It guarantees that every CPU, an application processor included, finds the IPI and APIC LVT gates present from the moment it loads the table, that a timer interrupt switches tasks only when it came from user mode, and that a user fault ends the faulting process while a kernel fault ends the machine ([`src/interrupts/mod.rs:17`](../../src/interrupts/mod.rs#L17 "allocation")).

The vector allocator, the stats, the guards and the timer counters build on every architecture; the IDT, ISR, handler, APIC and PIC modules are x86_64 only ([`src/interrupts/mod.rs:18-27`](../../src/interrupts/mod.rs#L18-L27 "x86_64")).

## A vector to an action

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    hw["timer or device line"] -->|vector| idt["IDT"]
    cpu["CPU exception"] -->|vector| idt
    idt -->|timer| tick["on_timer_fire"]
    tick -->|sched::tick, wake sleepers| sched["scheduler"]
    tick -->|from user and due| switch["contract::switch Preempt"]
    idt -->|page fault| pf["page_fault::handle"]
    pf -->|resolved| paging["paging::handle_page_fault"]
    pf -->|user fault| endg["end_group_on_exception"]
    pf -->|kernel fault| fatal["panic path"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class hw,cpu,idt,tick,sched,switch,pf,paging ring0
    class endg,fatal refused
```

## The table

`IDT` is a `lazy_static` built once from three groups: vectors that need only a swapgs trampoline, those that also need a stack of their own, and the device and syscall lines ([`src/interrupts/idt/table.rs:26`](../../src/interrupts/idt/table.rs#L26 "IDT")). The IPI gates and the APIC spurious and error gates are installed while the table is built, because an AP loads it before the boot CPU finishes starting the others ([`src/interrupts/idt/table.rs:44`](../../src/interrupts/idt/table.rs#L44 "install_ipi_gates"), [`src/interrupts/idt/table.rs:47`](../../src/interrupts/idt/table.rs#L47 "install_lvt_gates")). `init` only loads it; the boot path calls it from the CPU-table stage ([`src/boot/main/core_init/cpu_tables.rs:48`](../../src/boot/main/core_init/cpu_tables.rs#L48 "init_idt")).

#DB, NMI, #DF, #GP, #PF and #MC run on IST stacks, since each can arrive when the current stack cannot be trusted ([`src/interrupts/idt/table_ist.rs:17`](../../src/interrupts/idt/table_ist.rs#L17 "stack")).

## The tick

`on_timer_fire` is the entry. Each CPU timer is one-shot and re-armed here; a firing that is only the deadline of a sleeper sweeps the sleepers and counts no tick ([`src/interrupts/timer/tick.rs:85`](../../src/interrupts/timer/tick.rs#L85 "on_timer_fire")). A full tick stamps the per-CPU `last_tick_tsc`, advances the clock on CPU 0 alone, calls `sched::tick`, wakes due sleepers and drains deferred wakes ([`src/interrupts/timer/tick.rs:21`](../../src/interrupts/timer/tick.rs#L21 "on_timer_interrupt")).

The no-switch-in-kernel invariant is enforced in `switch_if_due`: kernel code holds plain spin locks with interrupts open, and a switch inside one could hand the CPU to a task that spins on the same lock forever ([`src/interrupts/timer/tick.rs:63-74`](../../src/interrupts/timer/tick.rs#L63-L74 "switch_if_due")):

```rust
fn switch_if_due() {
    let from_user =
        crate::smp::percpu::current().tick_from_user.load(core::sync::atomic::Ordering::Relaxed);
    if from_user
        && crate::smp::preempt_enabled()
        && crate::sched::scheduler::preemption::need_reschedule()
    {
        crate::sched::scheduler::preemption::clear_reschedule();
        let _ = crate::process::scheduler::contract::switch(
            crate::process::scheduler::contract::SwitchIntent::Preempt,
        );
    }
```

## Faults

The page fault handler first refuses a kernel guard page and a process guard page, then asks the paging manager to resolve the fault ([`src/interrupts/handlers/exceptions/page_fault.rs:55`](../../src/interrupts/handlers/exceptions/page_fault.rs#L55 "try_handle_fault")). An unresolved user fault drops the interrupt-context guard (it would never drop, NKA-2026-152) and ends the whole thread group with SIGSEGV; a kernel fault names a kernel stack overflow if the address is in the guard page, then takes the fatal path ([`src/interrupts/handlers/exceptions/page_fault.rs:49`](../../src/interrupts/handlers/exceptions/page_fault.rs#L49 "terminate_user_process")). Divide, overflow, bound, opcode, segment, stack, alignment, breakpoint and #GP end a user process the same way, through `end_group_on_exception` with their signal ([`src/process/exit/group_exit.rs:32`](../../src/process/exit/group_exit.rs#L32 "end_group_on_exception")).

## Vectors and locks

`allocate_vector` takes the first free vector from `RESERVED_VECTORS_END` (32) to 255 under the `REGISTRY` write lock; `free_vector` refuses a reserved vector or one never allocated ([`src/interrupts/allocation/allocator.rs:24`](../../src/interrupts/allocation/allocator.rs#L24 "allocate_vector"), [`src/interrupts/allocation/registry.rs:35`](../../src/interrupts/allocation/registry.rs#L35 "REGISTRY")). `InterruptGuard` masks interrupts if they were on and restores them on drop, through the arch backend ([`src/interrupts/safety/guard.rs:32`](../../src/interrupts/safety/guard.rs#L32 "InterruptGuard")).

| Constant | Value | Where |
|---|---|---|
| `VECTOR_COUNT` | 256 | [`allocation/types.rs:34`](../../src/interrupts/allocation/types.rs#L34 "VECTOR_COUNT") |
| `TIMER_VECTOR` | 32 | [`allocation/types.rs:36`](../../src/interrupts/allocation/types.rs#L36 "TIMER_VECTOR") |
| `KEYBOARD_VECTOR` | 33 | [`allocation/types.rs:37`](../../src/interrupts/allocation/types.rs#L37 "KEYBOARD_VECTOR") |
| `SYSCALL_VECTOR` | `0x80` | [`allocation/types.rs:38`](../../src/interrupts/allocation/types.rs#L38 "SYSCALL_VECTOR") |

Paths in the table are under `src/interrupts/`. The heartbeat under `timer/heartbeat/` is a bring-up diagnostic, compiled only under `NONOS_FBCONSOLE`: a square painted from the timer ISR that stops when ticks stop ([`src/interrupts/timer/heartbeat/mod.rs:17`](../../src/interrupts/timer/heartbeat/mod.rs#L17 "heartbeat")).

## Limits

- The syscall fast path does not come through here; it enters through `syscall`/`sysret` in [arch](arch.md).
- `set_tick_hook` holds one hook ([`src/interrupts/timer/hooks.rs:27`](../../src/interrupts/timer/hooks.rs#L27 "set_tick_hook")).

## Check it yourself

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml idt_vectors
grep -n 'end_group_on_exception' -r src/interrupts/handlers/exceptions
```

See also: [Scheduler and SMP](../kernel/scheduler-and-smp.md), [Timers](../kernel/timers.md), [process](process.md), [arch](arch.md).
