# process, sched and smp

`src/process/` owns process lifecycle and all per-process state: the process control block and table, address spaces, signals, the foreign (Linux) guests, exit and teardown: and, as a submodule, the canonical scheduler. `src/sched/` and `src/smp/` sit beside it: `sched` is a thin forwarding shim onto the real scheduler, and `smp` starts and coordinates the other CPUs.

## How a process runs, preempts and exits

```mermaid
flowchart TB
    spawn["kernel_core spawn_verified"] --> cp["create_process<br/>process/core/table/create.rs:31"]
    cp --> arq["sched::add_to_run_queue<br/>(shim -> scheduler/dispatch/run_queue.rs:41)"]
    arq --> run["scheduler::run()<br/>process/scheduler/core.rs:64"]
    run --> exec["exec_process -> user mode<br/>process/userspace/transitions.rs:32"]
    timer["timer IRQ"] --> tick["interrupts::timer::on_timer_interrupt<br/>interrupts/timer/tick.rs:21"]
    tick -->|sched::tick| preempt["preemption::tick<br/>scheduler/preemption/mod.rs:37"]
    fault["CPU exception"] --> eay["exit_and_yield<br/>process/exit/exit_and_yield.rs:26"]
    exec -->|exit or fault| td["teardown<br/>process/exit/teardown.rs:25"]
    eay --> td
    td -->|release claims| broker["hardware::broker::release_all_for_pid"]
```

A process is created by the spawn path, made runnable through the `sched` shim, and picked up by the dispatch loop of the scheduler, which enters user mode. The timer interrupt drives preemption through the same shim. When a process exits (deliberately or because an exception killed it) `teardown` runs, and it is teardown that gives back every hardware claim the process held, by calling into the [hardware](hardware.md) broker.

## process

```
src/process/
  core/            pcb.rs (ProcessControlBlock), table/ (create), api (context_switch), isolation
  address_space/   fork, ops, pcid, pte, tlb
  context/         the saved CPU register context and its install
  exit/            teardown, exit_and_yield, finalize, postmortem, reap
  foreign/         (x86_64) the Linux-guest frames, exec, trap, signal (~55 files)
  scheduler/       THE canonical scheduler (see below)
  signal/          signal frames and queues
  userspace/       the user-mode transition and its asm
  accounting/, manager.rs, alarm.rs, caps.rs
```

| Item | Where | What it does |
|---|---|---|
| `struct ProcessControlBlock` | [`src/process/core/pcb.rs:29`](../../src/process/core/pcb.rs#L29 "ProcessControlBlock") | The PCB: the whole state of one process. |
| `create_process` | [`src/process/core/table/create.rs:32`](../../src/process/core/table/create.rs#L32 "create_process") | Allocate a new process in the table. |
| `context_switch` | [`src/process/core/table/create.rs:32`](../../src/process/core/table/create.rs#L32 "create_process") | Switch the CPU to a given pid. |
| `update_load_averages` / `load_averages_fixed` | `src/process/scheduler/loadavg/mod.rs` | Fold the runnable count into the 1, 5 and 15 minute load averages on the timer tick; read them for `MkProcStat`. |
| `teardown` | [`src/process/exit/teardown.rs:25`](../../src/process/exit/teardown.rs#L25 "teardown") | Tear a process down; releases its hardware claims at `:48-51`. |
| `exit_and_yield` | [`src/process/exit/exit_and_yield.rs:26`](../../src/process/exit/exit_and_yield.rs#L26 "exit_and_yield") | Exit the current process and reschedule; never returns. |
| `jump_to_usermode` / `return_to_usermode` | [`src/process/userspace/transitions.rs:20`](../../src/process/userspace/transitions.rs#L20 "jump_to_usermode") | Enter user mode, and return to it after a trap. |
| `struct ForeignFrame` | [`src/process/foreign/frame.rs:37`](../../src/process/foreign/frame.rs#L37 "ForeignFrame") | A parked Linux-guest register frame. |
| `is_foreign` | [`src/process/foreign/registry.rs:44`](../../src/process/foreign/registry.rs#L44 "is_foreign") | Whether a pid is a Linux guest. |

### The canonical scheduler

`src/process/scheduler/` is the real scheduler: the dispatcher loop, the pid run queue, the realtime and deadline tiers, preemption and time-slicing, and the policy/affinity registry the syscall layer uses.

| Item | Where | What it does |
|---|---|---|
| `run` | [`src/process/scheduler/core.rs:64`](../../src/process/scheduler/core.rs#L64 "run") | The main dispatcher loop; never returns. |
| `enter` | [`src/process/scheduler/core.rs:101`](../../src/process/scheduler/core.rs#L101 "enter") | Enter the scheduler. |
| `init` | [`src/process/scheduler/core.rs:43`](../../src/process/scheduler/core.rs#L43 "init") | Initialize scheduler state. |
| `add_to_run_queue` | [`src/process/scheduler/dispatch/run_queue.rs:41`](../../src/process/scheduler/dispatch/run_queue.rs#L41 "add_to_run_queue") | Make a pid runnable. |
| `sleep_until` | [`src/process/scheduler/dispatch/sleep.rs:19`](../../src/process/scheduler/dispatch/sleep.rs#L19 "sleep_until") | Sleep a pid until a wake time. |
| `tick` / `yield_now` | [`src/process/scheduler/dispatch/sleep.rs:19`](../../src/process/scheduler/dispatch/sleep.rs#L19 "sleep_until") / `:35` | The preemption tick and voluntary yield. |
| `struct RunQueue` | [`src/process/scheduler/runqueue/types.rs:23`](../../src/process/scheduler/runqueue/types.rs#L23 "RunQueue") | The run queue itself. |

## sched

`src/sched/` is **a forwarding shim only**: frozen, no new code ([`src/sched/mod.rs:30-35`](../../src/sched/mod.rs#L30-L35 "scheduler") names it the Phase-1 kill list and points at `src/process/scheduler` as the canonical authority). Every item in it is a `pub use crate::process::scheduler::…` re-export. Despite that, `crate::sched::*` is the path the rest of the kernel actually calls: `crate::sched::tick()`, `add_to_run_queue`, `yield_now`, `wake_process`: so external callers go through `sched`, which forwards into `process::scheduler`. When reading the tree, treat `sched` as the public name and `process::scheduler` as the implementation.

## smp

`src/smp/` brings up and coordinates the other CPUs: boot-CPU init, application-processor (AP) bring-up, per-CPU data, inter-processor interrupts, topology, TLB-shootdown service, and preemption signalling.

| Item | Where | What it does |
|---|---|---|
| `init_bsp` | [`src/smp/init/bsp.rs:28`](../../src/smp/init/bsp.rs#L28 "init_bsp") | Boot-CPU SMP init. |
| `start_aps` | [`src/smp/init/start.rs:31`](../../src/smp/init/start.rs#L31 "start_aps") | Bring every application processor online. |
| `ap_entry` | [`src/smp/ap/entry.rs:29`](../../src/smp/ap/entry.rs#L29 "ap_entry") | The AP trampoline entry point. |
| `current_cpu` / `is_bsp` | [`src/smp/cpu.rs:33`](../../src/smp/cpu.rs#L33 "current_cpu") / `:43` | The current CPU descriptor; whether it is the boot CPU. |
| `call_on_cpu` / `call_on_all` | [`src/smp/ipi/operations/call.rs:28`](../../src/smp/ipi/operations/call.rs#L28 "call_on_cpu") / `:75` | Targeted and broadcast IPIs. |
| `install_ipi_gates` | [`src/smp/mod.rs:58`](../../src/smp/mod.rs#L58 "ipi") | Install the IPI vectors into the IDT. |

`init_bsp` is called from the core-services init stage and `start_aps` from `start_secondary.rs`. `smp` injects its IPI vectors **into** [interrupts](interrupts.md) ([`src/smp/preempt.rs:24`](../../src/smp/preempt.rs#L24 "preempt_enabled")), and the scheduler asks `preempt_enabled` ([`src/smp/preempt.rs:24`](../../src/smp/preempt.rs#L24 "preempt_enabled")) whether this CPU may switch.

## Wiring

- **process** is reached from [kernel_core](kernel-core.md) spawn, from [interrupts](interrupts.md) exception handlers (which call `exit_and_yield` to kill a faulting process), and from the [syscall](syscall.md) layer; it calls out to the [hardware](hardware.md) broker (claim release) and the paging layer in [memory](memory.md).
- **scheduler** is reached almost entirely through the `sched` shim; the timer path in [interrupts](interrupts.md) is its main driver.
- **smp** is called from [kernel_core](kernel-core.md) init, installs gates into [interrupts](interrupts.md), and calls the scheduler to preempt.

## See also

- [Scheduler and SMP](../kernel/scheduler-and-smp.md) and [Processes and capsule spawn](../kernel/processes-and-spawn.md): the behavior side.
- [interrupts](interrupts.md): the timer tick that preempts and the exceptions that kill.
- [hardware](hardware.md): the broker teardown reaches to release claims.
- [Linux personality](../userland/linux-personality.md): what the `foreign/` guests are.
