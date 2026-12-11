# Scheduler and SMP

How the NONOS kernel starts every CPU in the machine, what it keeps per CPU, and how each CPU decides which process to run next.

## How many CPUs run

NONOS runs [SMP](../overview/glossary-rollback-index.md#smp): it starts every CPU the firmware enables in the ACPI MADT, up to `MAX_CPUS`, 256 ([`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")). `secondaries` keeps every enabled processor entry and drops duplicates, placeholders, entries past the limit, and APIC ids above `0xFE` while the APIC is in xAPIC mode ([`src/smp/topology/detection/probe_x86_64/mod.rs:71-111`](../../src/smp/topology/detection/probe_x86_64/mod.rs#L71-L111 "secondaries")). The CPUID count is used only on a machine with no MADT. It prints one line, for example `[SMP] madt aps=3 disabled=0 duplicate=0 invalid=0 unaddressable=0 over_limit=0`.

This needs the `nonos-smp` kernel feature. The build configuration sets `smp` to true in `nonos.toml:20`, which is also the default in [`tools/nix/config.nix:127`](../../tools/nix/config.nix#L127 "about"), and that adds `nonos-smp` to the image `features` ([`tools/nix/config.nix:144`](../../tools/nix/config.nix#L144 "for")). None of the six `profiles` drops it, so every image built from the shipped `nonos.toml` starts every core ([`tools/nix/config.nix:109-158`](../../tools/nix/config.nix#L109-L158 "profiles")). On x86_64 a kernel built without the feature runs everything on the boot CPU, because `start_secondary_cpus` then does nothing ([`src/kernel_core/init/start_secondary.rs:21-31`](../../src/kernel_core/init/start_secondary.rs#L21-L31 "start_secondary_cpus")). A `nonos.toml` with `smp = false` builds one, and so does an `mk/` lane run with `NONOS_SMP=0`; otherwise `nonos_kernel_build` adds `nonos-smp` to every lane (`mk/05-smp.mk`), and every `mk/` QEMU lane boots `QEMU_SMP` CPUs, 4 by default. `nonos-ci/check-smp-default.py`, run by the static checks, fails when any of that drops back to one CPU.

The boot CPU registers itself first. `init_bsp` records its APIC id, marks descriptor 0 online, runs the topology detection and fills per-CPU block 0 ([`src/smp/init/bsp.rs:28-58`](../../src/smp/init/bsp.rs#L28-L58 "init_bsp")).

## Starting the other CPUs

Each [application processor](../overview/glossary-amnesic-boot.md#application-processor) (AP) is started by the boot CPU (BSP) in `start_aps`, the last stage of kernel init ([`src/smp/init/ap_start.rs:29-91`](../../src/smp/init/ap_start.rs#L29-L91 "start_aps")).

```mermaid
sequenceDiagram
    participant BSP
    participant AP
    BSP->>BSP: map the trampoline at 0x8000
    BSP->>BSP: map a 64 KiB stack, descriptor Starting
    BSP->>AP: INIT, STARTUP, STARTUP
    AP->>AP: ap_entry claims its start
    AP->>AP: LAPIC, GDT, IDT, protections, timer
    AP->>AP: sti, then publish Online
    BSP->>BSP: next AP, then remove the trampoline map
```

1. The real-mode trampoline sits at physical `AP_TRAMPOLINE_ADDR`, `0x8000` ([`src/smp/constants.rs:24`](../../src/smp/constants.rs#L24 "AP_TRAMPOLINE_ADDR")). The low half of the kernel tables is empty by now, so `install` maps 16 pages there read and execute for the duration ([`src/smp/init/ap_identity.rs:49-70`](../../src/smp/init/ap_identity.rs#L49-L70 "install")).
2. For each AP, `allocate` maps a 64 KiB stack at `PERCPU_STACKS_BASE` plus the CPU number times 64 KiB ([`src/smp/init/stack.rs:26-36`](../../src/smp/init/stack.rs#L26-L36 "PERCPU_STACKS_BASE")), and `configure_descriptor` marks the CPU descriptor `Starting` ([`src/smp/init/ap_unit/prepare.rs:26-33`](../../src/smp/init/ap_unit/prepare.rs#L26-L33 "configure_descriptor")). `write_per_ap_context` patches the page-table root, stack, entry point and CPU number into the trampoline, and refuses a page-table root above 4 GiB ([`src/smp/trampoline/install.rs:69-72`](../../src/smp/trampoline/install.rs#L69-L72 "write_per_ap_context")).
3. `start_ap` sends INIT and two STARTUP interrupts. The boot CPU waits `AP_ENTRY_TIMEOUT_MS`, 1000 ms, for the AP to enter, then `AP_ONLINE_TIMEOUT_MS`, 1000 ms, for it to come online ([`src/smp/init/ap_unit.rs:42-43`](../../src/smp/init/ap_unit.rs#L42-L43 "allocate")). An AP that never entered is parked with INIT by `abandon` (`src/smp/init/ap_unit.rs`). One that entered and missed the online deadline is asked to park, below.
4. CPU numbers come from `next_cpu_id` and are never reused, even for an AP that failed, so the numbers of live CPUs can have gaps ([`src/smp/init/ap_start.rs:50-68`](../../src/smp/init/ap_start.rs#L50-L68 "next_cpu_id")).

On the AP, `ap_entry` first claims its start, so an AP the boot CPU gave up on never runs as that CPU number ([`src/smp/ap/entry.rs:29-50`](../../src/smp/ap/entry.rs#L29-L50 "ap_entry")). `bring_up` then sets up its local APIC, its per-CPU block, its GDT and TSS, its extended state, its stack guards, the shared IDT, its syscall registers and CPU protections, and its own 100 Hz timer, all with interrupts masked ([`src/smp/ap/bring_up.rs:28-69`](../../src/smp/ap/bring_up.rs#L28-L69 "bring_up")). `go_live` enables interrupts and only then calls `publish`, because an online CPU takes [TLB shootdowns](../overview/glossary-stark-proof.md#tlb-shootdown) by interrupt. It then serves any shootdown that marked it while it was still starting (`src/smp/ap/go_live.rs`, `src/smp/ap/online.rs`).

For each AP the boot CPU prints `[SMP] ap=N apic=M` followed by `online`, `no response, parked`, `timeout after entry`, or `startup failed:` with the reason the IPIs could not be sent (`src/smp/init/ap_unit.rs`).

### An AP that misses its online deadline

An AP that entered runs kernel code on the kernel tables, so it cannot simply be reset: INIT landing inside a step of `bring_up` that holds the paging manager or the allocator would leave that lock held for good. It is parked in three steps (`src/smp/init/ap_unit.rs`, `src/smp/ap/park.rs`, `src/smp/boot_claim.rs`):

1. The boot CPU moves the claim word of the AP from `ENTERED` to `PARK_ASKED`.
2. The AP, at the `checkpoint` that follows every step of `bring_up`, where it holds no lock, moves it to `PARKED` and halts with interrupts masked. `scripts/check_ap_checkpoints.py` holds `bring_up` to that shape.
3. Only after seeing `PARKED`, within `AP_PARK_TIMEOUT_MS`, 100 ms, does the boot CPU send INIT. Then the descriptor goes back to `Offline` and the line is `[SMP] cpu N abandoned at bring-up: missed its online deadline; parked and reset by INIT`.

An AP that does not park in time, or whose INIT fails, prints `[SMP] cpu N stuck at bring-up: ...` and stays `Starting`, a shootdown target, so the deadline of the next kernel shootdown stops the machine instead of leaving it unflushed. One that passed its last checkpoint before the request goes online and prints `online, late`. After the last one, `start_aps` reads `cpus_online` and prints `[SMP] answered=N online=M` (`src/smp/init/ap_start.rs:82-87`), and `start_secondary_cpus` prints one summary, such as `[SMP-PROOF] cpu_count=4 PASS` when any AP came up, `UP` when none did, or `FAIL` with a reason ([`src/kernel_core/init/start_secondary.rs:21-51`](../../src/kernel_core/init/start_secondary.rs#L21-L51 "start_secondary_cpus")). The count is the number of CPUs online, the boot CPU included.

An AP runs user processes only if its syscall registers were set and its CPU protections match those of the boot CPU. Otherwise `finish` prints `[SMP] cpu=N runs no user code` and the CPU only takes interrupts and shootdowns ([`src/smp/ap/user_setup.rs:48-61`](../../src/smp/ap/user_setup.rs#L48-L61 "finish")).

## Per-CPU state

Each CPU has one 4096-byte `PerCpuData` block in a static array of `MAX_CPUS` blocks ([`src/smp/percpu/types.rs:33-73`](../../src/smp/percpu/types.rs#L33-L73 "PerCpuData"), [`src/smp/percpu/operations/storage.rs:23`](../../src/smp/percpu/operations/storage.rs#L23 "MAX_CPUS")). The syscall entry stub and some inline assembly address the block by fixed offsets, so the offsets of four fields are asserted at build time: a change that moves `SELF_PTR` or its neighbours fails the build rather than the stub ([`src/smp/percpu/layout.rs:24-28`](../../src/smp/percpu/layout.rs#L24-L28 "SELF_PTR")).

| Offset | Field | Use |
|---|---|---|
| `0x00` | `self_ptr` | address of this block |
| `0x08` | `cpu_id` | CPU number |
| `0x20` | `kernel_stack_top` | the stack the syscall entry switches to |
| `0x28` | `user_stack_saved` | the user stack saved on syscall entry |

The other fields are read from Rust only: the current process, the time slice and reschedule flag, whether the current tick came from user mode, the active address-space id for shootdown targeting, and the time of the last tick. In kernel mode the GS base points at the block, and in user mode it is zero, as `init_bsp` and the entry paths arrange ([`src/smp/percpu/operations/storage.rs:36-66`](../../src/smp/percpu/operations/storage.rs#L36-L66 "init_bsp")).

Not every entry path swaps the base yet. The NMI, `#NM`, `#MF` and `#VE` vectors, the keyboard and mouse vectors and `int 0x80` can arrive from user mode without a `swapgs`, so kernel code there runs on the user GS base. That is why `cpu_id` finds the current CPU from its local APIC id, not from GS, and halts a CPU whose id is in no descriptor rather than guess ([`src/smp/cpu_id.rs:40-59`](../../src/smp/cpu_id.rs#L40-L59 "cpu_id")). Guessing 0 would let it act as the boot CPU with that CPU current process and [capabilities](../overview/glossary-boot-root-record.md#capability).

## Choosing what runs

Every process is in one of five priority bands, `RealTime`, `High`, `Normal`, `Low` and `Idle`, counted by `BANDS` ([`src/process/scheduler/selection/band_choice.rs:21-22`](../../src/process/scheduler/selection/band_choice.rs#L21-L22 "BANDS"), [`src/process/scheduler/selection/band_scan.rs:61-70`](../../src/process/scheduler/selection/band_scan.rs#L61-L70 "BANDS")).

Runnable processes wait in one queue for the whole machine, `PID_RUN_QUEUE` ([`src/process/scheduler/dispatch/run_queue.rs:39`](../../src/process/scheduler/dispatch/run_queue.rs#L39 "PID_RUN_QUEUE")). `insert` refuses a pid already queued ([`src/process/scheduler/dispatch/run_queue.rs:54-66`](../../src/process/scheduler/dispatch/run_queue.rs#L54-L66 "insert")). The order in the queue does not decide who runs: `pick` sorts the queued pids before it chooses ([`src/process/scheduler/selection/pick.rs:28-37`](../../src/process/scheduler/selection/pick.rs#L28-L37 "pick")).

The candidates are the queued processes in `Ready`, less the one this CPU is switching away from and any that another CPU still holds ([`src/process/scheduler/selection/band_scan.rs:26-44`](../../src/process/scheduler/selection/band_scan.rs#L26-L44 "Ready")). The process a CPU was running is picked again only when nothing else is ready, through `select_fallback` ([`src/process/scheduler/selection/band_scan.rs:64-76`](../../src/process/scheduler/selection/band_scan.rs#L64-L76 "select_fallback")).

To pick, `choose` takes the highest band that has a candidate and, within it, the lowest pid above the last pick of that band, or the lowest pid once every pid had a turn: round robin by pid ([`src/process/scheduler/selection/band_choice.rs:26-44`](../../src/process/scheduler/selection/band_choice.rs#L26-L44 "choose")). `select_next_process` then claims the pick, trying at most `CLAIM_ATTEMPTS`, 8 times ([`src/process/scheduler/selection/select.rs:37-49`](../../src/process/scheduler/selection/select.rs#L37-L49 "CLAIM_ATTEMPTS")). `claim` moves the process from `Ready` to `Running` under its state lock, and only if no other CPU still runs it or is still leaving it ([`src/process/scheduler/selection/claim.rs:27-39`](../../src/process/scheduler/selection/claim.rs#L27-L39 "Running")). Each CPU names the pid it runs in `OWNED` and the pid it is switching away from in `LEAVING`, so two CPUs never resume one process on the same kernel stack ([`src/process/scheduler/selection/on_cpu.rs:44-64`](../../src/process/scheduler/selection/on_cpu.rs#L44-L64 "LEAVING")).

The band a [capsule](../overview/glossary-boot-root-record.md#capsule) starts in comes from `for_capsule` ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/priority.rs:72-81`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/priority.rs#L72-L81 "for_capsule")). These start in `High`, and everything else in `Normal`:

- the input and display path: `driver.ps2_kbd0`, `input_router`, `compositor` and `driver.virtio_gpu0`;
- the packet path: the virtio-net, e1000, RTL8169, RTL8139, iwlwifi and RTL8821CE [driver capsules](../overview/glossary-dma-pool.md#driver-capsule) and `net.core`;
- the storage drivers: virtio-blk, AHCI, NVMe and USB mass storage.

`net.sockets` and `net.tcp` stay in `Normal` on purpose: they wait for a connection by yielding in a loop, and two of them in `High` could hold the band for a whole connect timeout (`src/kernel_core/process_spawn/capsule_spawn/runner/install/priority.rs:43-45`).

The `init` process starts in `High` and drops to `Low` with `lower_init_priority` once it has spawned the system ([`src/userspace/init/entry.rs:186-195`](../../src/userspace/init/entry.rs#L186-L195 "lower_init_priority")).

`band_choice` is compiled into the `kernel_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate), which holds it to the band-by-band scan it replaced ([`userland/kernel_proofs/src/sched_pick/mod.rs:23-24`](../../userland/kernel_proofs/src/sched_pick/mod.rs#L23-L24 "band_choice")). That crate passes on this commit.

## How work spreads across CPUs

There are no per-CPU run queues and there is no separate balancer. Every CPU takes work from the same queue, so an idle CPU picks up whatever is runnable. The threads of a Linux program are kernel processes too and spread the same way, although the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) tells most programs they have one CPU.

When a pid is queued, `wake_for` tells the CPU that still holds it with a reschedule interrupt, or, if no CPU holds it, wakes one idle CPU ([`src/process/scheduler/selection/on_cpu_wake.rs:38-65`](../../src/process/scheduler/selection/on_cpu_wake.rs#L38-L65 "wake_for")). `wake_idle_cpu` wakes at most one, not all ([`src/smp/ipi_handler.rs:43-62`](../../src/smp/ipi_handler.rs#L43-L62 "wake_idle_cpu")). On a hybrid Intel part, `wake_pass` offers the work to an idle performance core before an efficiency core ([`src/smp/topology/core_kind.rs:50-56`](../../src/smp/topology/core_kind.rs#L50-L56 "wake_pass")).

An idle AP runs `ap_idle_loop`: with interrupts masked it marks itself idle, checks the queue and halts only if it is empty, so work queued in between is never missed ([`src/smp/ap/idle.rs:33-64`](../../src/smp/ap/idle.rs#L33-L64 "ap_idle_loop")). `take_work` claims a pid and switches to it ([`src/smp/ap/idle_steps.rs:35-47`](../../src/smp/ap/idle_steps.rs#L35-L47 "take_work")). From then on that CPU schedules the same way the boot CPU does.

## Time slices and preemption

Each CPU local APIC timer fires at `TICK_HZ`, 100 Hz ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:29`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L29 "TICK_HZ")). A slice is `DEFAULT_TIME_SLICE`, 10 ticks, so 100 ms ([`src/process/scheduler/preemption/state.rs:23`](../../src/process/scheduler/preemption/state.rs#L23 "DEFAULT_TIME_SLICE")). See [timers](timers.md) for how the timer is calibrated.

On each tick, `tick` charges the tick to the running process or to idle and spends one tick of the slice (`src/process/scheduler/preemption/tick.rs:27-76`). It asks for a reschedule when:

- the slice runs out and kernel preemption is on, which `KERNEL_PREEMPT` makes the default ([`src/sys/policy/kernel_preempt.rs:22`](../../src/sys/policy/kernel_preempt.rs#L22 "KERNEL_PREEMPT"));
- a `High` or `RealTime` process was just woken while this CPU runs a lower band, through one of eight `SLOTS` read by `give_way` ([`src/process/scheduler/preemption/band_wake.rs:53-75`](../../src/process/scheduler/preemption/band_wake.rs#L53-L75 "give_way"));
- a kernel task waits in the real-time task queue, as `has_realtime_tasks` reports ([`src/process/scheduler/realtime/core.rs:51-53`](../../src/process/scheduler/realtime/core.rs#L51-L53 "has_realtime_tasks"));
- the running process was killed from another CPU, which `is_dead` reports, checked only when the tick interrupted user mode ([`src/process/scheduler/preemption/tick.rs:73-79`](../../src/process/scheduler/preemption/tick.rs#L73-L79 "has_realtime_tasks")).

The switch happens only when the tick interrupted user mode, preemption is not disabled on this CPU, and `need_reschedule` is set ([`src/interrupts/timer/tick.rs:68-89`](../../src/interrupts/timer/tick.rs#L68-L89 "need_reschedule")). Kernel code holds plain spin locks with interrupts open, and a switch inside one could hand the CPU to a task that spins on the same lock. Kernel code gives up the CPU by calling `yield_now` ([`src/process/scheduler/preemption/yield_impl.rs:25-30`](../../src/process/scheduler/preemption/yield_impl.rs#L25-L30 "yield_now")). A reschedule interrupt from another CPU only sets the flag; `reschedule` does not switch inside the handler ([`src/arch/interrupt_controller/ipi_dispatch/handlers.rs:35-42`](../../src/arch/interrupt_controller/ipi_dispatch/handlers.rs#L35-L42 "reschedule")).

## Sleep and wake

A process sleeps until a deadline in milliseconds of elapsed time. `enter_sleep` takes the state lock of the process, leaves the run queue, marks it sleeping and records the deadline, unless a wake arrived after the caller read its wake token ([`src/process/scheduler/dispatch/sleep_enter.rs:49-62`](../../src/process/scheduler/dispatch/sleep_enter.rs#L49-L62 "enter_sleep")). The tokens are `WAKE_SLOTS`, 1024 counters indexed by pid modulo 1024 ([`src/process/scheduler/dispatch/wake_gen.rs:37-48`](../../src/process/scheduler/dispatch/wake_gen.rs#L37-L48 "WAKE_SLOTS")). Two pids that share a slot can only make a sleep end early; they never let one sleep through a wake. Every tick, `check_sleeping_processes` wakes up to 64 sleepers whose deadline has passed ([`src/process/scheduler/dispatch/sweep.rs:23-51`](../../src/process/scheduler/dispatch/sweep.rs#L23-L51 "check_sleeping_processes")). The [futex](futex.md) is built on this.

## Shootdowns and stopping the other CPUs

A TLB shootdown is how a CPU that changed a page table makes the others drop the old translation. `select` sends a round to every other online CPU for a kernel mapping, and for the mapping of a process only to the CPUs running that address space (`src/memory/paging/manager/shootdown/select.rs`).

A kernel round also marks every CPU whose descriptor reads `Starting`. An AP runs kernel code on the kernel tables from its trampoline on, long before it is `Online`, and can cache an entry the round is about to free; targeting `Online` alone let a round return past it. The boot CPU stores `Starting` before it sends INIT, with a fence between (`src/smp/init/ap_unit.rs`), and INIT empties the TLB of the AP, so a CPU read as `Offline` holds nothing from before the write of the round. A `Starting` target gets no vector, since its interrupts are masked and the APIC id in its per-CPU block is not yet its own; it serves its mark at its spin points and right after it publishes `Online`. The waiter answers for a target the boot CPU abandoned and reset (`src/memory/paging/manager/shootdown/wait.rs`). `userland/shootdown_proofs` searches every interleaving of a round with APs that come up, park or are abandoned during it, with a mutant for each rule. A CPU spinning for a scheduler lock with interrupts masked still answers, because `lock_responsive` serves pending shootdowns while it waits (`src/smp/spin_wait.rs`, `fn wait`), and a wait of a second or more is reported on serial ([lock waits](smp-lock-waits.md)). A round that is still unanswered after `SHOOTDOWN_WARN_MS`, 50 ms, is sent again as an NMI; after `SHOOTDOWN_TIMEOUT_MS`, 2000 ms, the machine stops ([`src/memory/paging/manager/shootdown/request.rs:32-35`](../../src/memory/paging/manager/shootdown/request.rs#L32-L35 "SHOOTDOWN_TIMEOUT_MS")). A stale translation could reach freed memory, so the kernel does not carry on past that point.

A syscall runs with interrupts masked, and a device interrupt is bound to one CPU, so a long syscall holds that device interrupts off. `MkMmap` backs up to a gigabyte, allocating, zeroing and mapping each page, which took up to 1.5 s masked. So `map_loop` opens an interrupt window before every `WINDOW_PAGES`, 16 pages (64 KiB, the `SERVE_UNIT`), but never before the first page ([`src/syscall/microkernel/memory/va/map_loop.rs:31-67`](../../src/syscall/microkernel/memory/va/map_loop.rs#L31-L67 "WINDOW_PAGES"), [`src/smp/serve.rs:48`](../../src/smp/serve.rs#L48 "SERVE_UNIT")). The window enables interrupts for one `pause` and masks them again, and only on a CPU that came in masked ([`src/syscall/microkernel/memory/va/map_kernel.rs:52-63`](../../src/syscall/microkernel/memory/va/map_kernel.rs#L52-L63 "map_loop")). On x86_64 `sti` holds interrupts off for one more instruction, so a bare `sti; cli` would let nothing in. Nothing is held across a window: the busy mark on the range is a ticket, not a lock, and the frame allocator and the page tables take and drop their own locks for each page. Every frame is still zeroed before it is mapped. A tick taken in the window does not switch threads, since only a tick from user mode may ([`src/smp/serve.rs:48-61`](../../src/smp/serve.rs#L48-L61 "SERVE_UNIT")). So the masked span is bounded by construction at 16 pages, and the window bounds how long an interrupt waits. The CPU itself is still held for the whole call, with no switch: the longest call at desktop spawn held it about 2.4 s under the QEMU TCG, so a driver thread the interrupt wakes onto this CPU queue still waits for the syscall to return. `userland/kernel_proofs` (`mmap_masked`) holds the order, the windows and the rollback, and `verification/host_mutants/mmap-masked.json` has a mutant for each rule.

To stop the machine for a panic, `send_panic_ipi` sends every other CPU an NMI, which reaches a CPU even while it spins with interrupts masked ([`src/smp/panic_ipi.rs:31-36`](../../src/smp/panic_ipi.rs#L31-L36 "send_panic_ipi")). See [panic and boot stop](panic-and-boot-stop.md).

## Limits

- There is no CPU affinity for processes. Any CPU may run any ready process that no other CPU holds.
- There is no aging. A busy process gives way at each switch, since the pick skips it, but a band that keeps more processes ready than there are CPUs starves the bands below it.
- The tick preempts only user code. A process looping inside the kernel without yielding keeps its CPU.
- A woken `Normal` process does not preempt: only a woken `High` or `RealTime` one does (`band_wake.rs`). On one CPU, a `Normal` IPC server that shares the CPU with a thread that never blocks waits out the slice of that thread on each hop, so 100 ms per hop is the latency bound; measured, a round trip took about 50 ms on average and about 300 ms at most behind a spinning thread (NKA-2026-165). A capsule whose replies must be prompt goes in the `High` list in `priority.rs`; a shorter slice or a slice bound for a woken server is a scheduling decision not taken.
- A CPU is started once, at boot. Nothing starts it again after it halts.
- Secondary CPU stacks are mapped back to back by `allocate`, with no guard page between them ([`src/smp/init/stack.rs:25-35`](../../src/smp/init/stack.rs#L25-L35 "allocate")).

## See also

- [Timers](timers.md)
- [Futex](futex.md)
- [Memory and paging](memory-and-paging.md)
- [Processes and spawn](processes-and-spawn.md)
- [Panic and boot stop](panic-and-boot-stop.md)
- [Linux personality](../userland/linux-personality.md)
- [x86_64](../architectures/x86_64.md)
