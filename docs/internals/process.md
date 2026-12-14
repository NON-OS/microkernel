# Process, sched and smp

`src/process/` owns every process: the control block and table, address spaces, signals, the Linux guests in `foreign/`, exit and teardown, and the scheduler in `process/scheduler/`. `src/sched/` is a frozen forwarding shim onto that scheduler, and `src/smp/` starts the other CPUs and keeps them answering each other. The guarantees: a process is torn down exactly once, and its devices and frames go back only after it is a zombie and no CPU still runs it ([`src/process/exit/teardown.rs:33-36`](../../src/process/exit/teardown.rs#L33-L36 "teardown_claimed")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    spawn["kernel_core spawn"]:::ring0
    create["create_process"]:::ring0
    queue["PID_RUN_QUEUE"]:::ring0
    pick["selection::pick"]:::ring0
    user["capsule in ring 3"]:::ring3
    tick["timer tick"]:::ring0
    fault["user fault"]:::refused
    eay["exit_and_yield"]:::ring0
    td["teardown"]:::ring0
    broker["broker drains"]:::ring0
    spawn -->|new pid| create
    create -->|add_to_run_queue| queue
    queue -->|runnable pids| pick
    pick -->|switch, iretq or sysret| user
    tick -->|sched::tick, reschedule| pick
    user -->|MkExit| eay
    fault -->|end_group_on_fault| eay
    eay -->|once per pid| td
    td -->|last thread of group| broker
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The process

| Item | Where | What it does |
|---|---|---|
| `struct ProcessControlBlock` | [`src/process/core/pcb.rs:29`](../../src/process/core/pcb.rs#L29 "ProcessControlBlock") | One process: ids, state, memory, token, allowlist, workbench. |
| `PROCESS_TABLE` | [`src/process/core/table/types.rs:36`](../../src/process/core/table/types.rs#L36 "PROCESS_TABLE") | Every PCB, behind an `RwLock`. |
| `create_process` | [`src/process/core/table/create.rs:32`](../../src/process/core/table/create.rs#L32 "create_process") | Allocate a pid and add a PCB. |
| `jump_to_usermode` / `return_to_usermode` | [`src/process/userspace/asm.rs:25`](../../src/process/userspace/asm.rs#L25 "jump_to_usermode") / [`:72`](../../src/process/userspace/asm.rs#L72 "return_to_usermode") | Enter user mode first, and return after a trap. |
| `teardown` | [`src/process/exit/teardown.rs:25`](../../src/process/exit/teardown.rs#L25 "teardown") | End a process once. |
| `exit_and_yield` | [`src/process/exit/exit_and_yield.rs:26`](../../src/process/exit/exit_and_yield.rs#L26 "exit_and_yield") | Tear the caller down and park; never returns. |
| `end_group_on_fault` | [`src/process/exit/group_exit.rs:24`](../../src/process/exit/group_exit.rs#L24 "end_group_on_fault") | A user fault ends the whole thread group with `128 + signo`. |
| `struct ForeignFrame` / `is_foreign` | [`src/process/foreign/frame.rs:37`](../../src/process/foreign/frame.rs#L37 "ForeignFrame") / [`registry.rs:44`](../../src/process/foreign/registry.rs#L44 "is_foreign") | A parked Linux-guest frame; whether a pid is a guest. |

`state` is an `IrqMutex`, so it masks interrupts while held: the IRQ path takes it to wake a waiter ([`src/process/core/pcb.rs:44-46`](../../src/process/core/pcb.rs#L44-L46 "IrqMutex")). Faults reach exit from the arch trap contract, which calls `terminate_process_on_fault` ([`src/arch/trap/contract/policy.rs:26-33`](../../src/arch/trap/contract/policy.rs#L26-L33 "terminate_process_on_fault")).

## Teardown

`teardown` returns at once for a zombie, and the `teardown_claimed` swap lets only the first of several racing callers go on. It then marks the process a zombie, gives back its devices, releases names, IPC replies and the kernel stack, leaves the run queue and the other CPUs, and queues finalize ([`src/process/exit/teardown.rs:58-93`](../../src/process/exit/teardown.rs#L58-L93 "pending")). Devices go only when the last thread of the group ends; `stop_then_release` first stops any CPU still running the pid ([`src/process/exit/devices.rs:54-60`](../../src/process/exit/devices.rs#L54-L60 "stop_then_release")). `exit_and_yield` spins, answering shootdowns, until another CPU that owns the teardown has made the pid a zombie, so the scheduler cannot pick it again ([`src/process/exit/exit_and_yield.rs:36-45`](../../src/process/exit/exit_and_yield.rs#L36-L45 "fault_group")).

## The scheduler

Two queues exist. The runnable-pid queue is FIFO, refuses duplicates, and is taken with interrupts off through `lock_responsive`, because the timer reaches it through the sleep-wake sweep ([`src/process/scheduler/dispatch/run_queue.rs:27-39`](../../src/process/scheduler/dispatch/run_queue.rs#L27-L39 "PID_RUN_QUEUE")). `pick` takes the highest priority band with a ready process, round robin by pid within it ([`src/process/scheduler/selection/pick.rs:17-18`](../../src/process/scheduler/selection/pick.rs#L17-L18 "band")). The `Task` queue `RUNQUEUE` and the realtime and deadline classes serve kernel tasks in `run`, which pops under the lock and drops it before running a task ([`src/process/scheduler/core.rs:64-90`](../../src/process/scheduler/core.rs#L64-L90 "run")).

| Item | Where | What it does |
|---|---|---|
| `add_to_run_queue` | [`src/process/scheduler/dispatch/run_queue.rs:41`](../../src/process/scheduler/dispatch/run_queue.rs#L41 "add_to_run_queue") | Enqueue a pid, then wake a CPU outside the lock. |
| `tick` / `wake_check` | [`src/process/scheduler/preemption/tick.rs:39`](../../src/process/scheduler/preemption/tick.rs#L39 "tick") / [`:30`](../../src/process/scheduler/preemption/tick.rs#L30 "wake_check") | Charge the tick, spend the slice, ask a reschedule. |
| `yield_now` | [`src/process/scheduler/preemption/yield_impl.rs:25`](../../src/process/scheduler/preemption/yield_impl.rs#L25 "yield_now") | Voluntary yield. |
| `wake_process` / `sleep_until` | [`src/process/scheduler/dispatch/wake.rs:26`](../../src/process/scheduler/dispatch/wake.rs#L26 "wake_process") / [`sleep.rs:19`](../../src/process/scheduler/dispatch/sleep.rs#L19 "sleep_until") | Wake a pid; sleep one until a time. |
| `run` / `init` | [`src/process/scheduler/core.rs:64`](../../src/process/scheduler/core.rs#L64 "run") / [`:43`](../../src/process/scheduler/core.rs#L43 "init") | The kernel task loop; the classes set up once. |
| `load_averages_fixed` | [`src/process/scheduler/loadavg/mod.rs:32`](../../src/process/scheduler/loadavg/mod.rs#L32 "load_averages_fixed") | The 1, 5 and 15 minute averages, 16 extra fixed-point bits. |

## Locks

- `process::caps` MUTATE is taken under the address-space RELEASE lock and takes, while held, the process table read lock, the paging manager and the token write locks; nothing holding those may call `grant`, `revoke`, `install_spawn`, `join_group` or `rebind_address_space` ([`src/process/caps/locked.rs:31-43`](../../src/process/caps/locked.rs#L31-L43 "MUTATE")).
- A lock taken with interrupts off is taken with `smp::lock_responsive`, which answers TLB shootdowns while it spins ([`src/smp/responsive.rs:41-55`](../../src/smp/responsive.rs#L41-L55 "lock_responsive")).

## sched

`src/sched/mod.rs` is marked frozen, shim only: every item is a re-export of `process::scheduler` ([`src/sched/mod.rs:16-21`](../../src/sched/mod.rs#L16-L21 "FROZEN")). The rest of the kernel still calls through it, for example the timer handler calls `crate::sched::tick()` ([`src/interrupts/timer/tick.rs:40`](../../src/interrupts/timer/tick.rs#L40 "tick")).

## smp

| Item | Where | What it does |
|---|---|---|
| `init_bsp` / `start_aps` | [`src/smp/init/bsp.rs:28`](../../src/smp/init/bsp.rs#L28 "init_bsp") / [`start.rs:31`](../../src/smp/init/start.rs#L31 "start_aps") | Boot-CPU setup; bring the other CPUs up. |
| `ap_entry` | [`src/smp/ap/entry.rs:29`](../../src/smp/ap/entry.rs#L29 "ap_entry") | Where an application processor lands. |
| `call_on_cpu` / `call_on_all` | [`src/smp/ipi/operations/call.rs:28`](../../src/smp/ipi/operations/call.rs#L28 "call_on_cpu") / [`:57`](../../src/smp/ipi/operations/call.rs#L57 "call_on_all") | Targeted and broadcast IPIs. |
| `preempt_enabled` | [`src/smp/preempt.rs:24`](../../src/smp/preempt.rs#L24 "preempt_enabled") | Whether this CPU may switch now. |

`init_bsp` is called from the core-services stage and `start_aps` from `start_secondary` ([`src/kernel_core/init/entry/init_core_services.rs:51`](../../src/kernel_core/init/entry/init_core_services.rs#L51 "init_bsp"), [`src/kernel_core/init/start_secondary.rs:31`](../../src/kernel_core/init/start_secondary.rs#L31 "start_aps")).

## Limits

O-K5 (context switch time against Linux) and O-K10 (a kernel fault writes a crash record and reboots to the last good slot) are open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml caps_lock_order
cargo test --manifest-path userland/kernel_proofs/Cargo.toml terminate_once
cargo test --manifest-path userland/kernel_proofs/Cargo.toml sched_pick
```

See also [Scheduler and SMP](../kernel/scheduler-and-smp.md), [Processes and capsule spawn](../kernel/processes-and-spawn.md) and [Linux personality](../userland/linux-personality.md).
