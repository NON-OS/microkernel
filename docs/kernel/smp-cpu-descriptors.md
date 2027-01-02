# SMP CPU descriptors and counts

This page covers the table of CPU descriptors, the CPU counts and flags beside it, the bring-up stage each CPU records, and the stop for a CPU the table does not know; part of [The kernel](README.md), next to [Scheduler and SMP: CPUs and per-CPU state](scheduler-and-smp-cpus.md).

## The table and the counts

`src/smp/state.rs` holds the shared SMP state as statics, every one of them atomic or built from atomics:

| Static | Type | Starts at | Meaning |
|---|---|---|---|
| `CPU_DESCRIPTORS` | `[CpuDescriptor; MAX_CPUS]` | every slot `Offline` | one descriptor per CPU number ([`src/smp/state.rs:24-27`](../../src/smp/state.rs#L24-L27 "CPU_DESCRIPTORS")) |
| `CPU_COUNT` | `AtomicUsize` | 1 | CPUs detected by topology ([`src/smp/state.rs:29`](../../src/smp/state.rs#L29 "CPU_COUNT")) |
| `CPUS_ONLINE` | `AtomicUsize` | 1 | CPUs running ([`src/smp/state.rs:31`](../../src/smp/state.rs#L31 "CPUS_ONLINE")) |
| `BSP_APIC_ID` | `AtomicU32` | 0 | APIC id of the boot CPU ([`src/smp/state.rs:33`](../../src/smp/state.rs#L33 "BSP_APIC_ID")) |
| `SMP_INITIALIZED` | `AtomicBool` | false | `init_bsp` has finished ([`src/smp/state.rs:35`](../../src/smp/state.rs#L35 "SMP_INITIALIZED")) |
| `BSP_INITIALIZING` | `AtomicBool` | false | `init_bsp` has been claimed ([`src/smp/state.rs:37`](../../src/smp/state.rs#L37 "BSP_INITIALIZING")) |

`MAX_CPUS` is 256 ([`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")), so the table has 256 slots and a CPU number is an index below 256.

`cpus_online` is a population count, never an index bound. CPU numbers are handed out once per AP attempted and are not reused when one fails, so the live numbers can be sparse and the largest can be greater than the count ([`src/smp/state.rs:43-51`](../../src/smp/state.rs#L43-L51 "cpus_online")). Code that walks CPUs asks `cpu_is_online` for every slot in `0..MAX_CPUS`: the device interrupt destination does so ([`src/arch/x86_64/interrupt/apic/irq_dest.rs:30-34`](../../src/arch/x86_64/interrupt/apic/irq_dest.rs#L30-L34 "cpu_is_online")), and so does the shootdown target test ([`src/memory/paging/manager/shootdown/eligible.rs:40-42`](../../src/memory/paging/manager/shootdown/eligible.rs#L40-L42 "may_hold_entries")).

The three state queries each bound the index by `MAX_CPUS` first and then read the state of one descriptor:

- `cpu_is_online`: the CPU came up and is running; the one test of whether a CPU number answers an IPI ([`src/smp/state.rs:59-61`](../../src/smp/state.rs#L59-L61 "cpu_is_online")).
- `cpu_is_starting`: woken or about to be, not yet `Online`, possibly running kernel code with interrupts masked ([`src/smp/state.rs:65-67`](../../src/smp/state.rs#L65-L67 "cpu_is_starting")).
- `cpu_is_offline`: never started, abandoned before it claimed its start, or parked and reset by INIT ([`src/smp/state.rs:65-67`](../../src/smp/state.rs#L65-L67 "cpu_is_starting")).

## Who writes the counts

| Write | Where |
|---|---|
| `BSP_APIC_ID`, then `CPU_COUNT`, then `SMP_INITIALIZED`, each a release store, on the boot CPU | `init_bsp` ([`src/smp/init/bsp.rs:37`](../../src/smp/init/bsp.rs#L37 "BSP_APIC_ID"), [`src/smp/init/bsp.rs:48`](../../src/smp/init/bsp.rs#L48 "CPU_COUNT"), [`src/smp/init/bsp.rs:65`](../../src/smp/init/bsp.rs#L65 "SMP_INITIALIZED")) |
| `BSP_INITIALIZING` taken by compare-exchange; a second caller spins until `SMP_INITIALIZED` | [`src/smp/init/bsp.rs:65-73`](../../src/smp/init/bsp.rs#L65-L73 "claim_bsp_init") |
| `CPUS_ONLINE` plus one, after the descriptor reads `Online` (x86_64 AP) | `publish` ([`src/smp/ap/online.rs:41-45`](../../src/smp/ap/online.rs#L41-L45 "publish")) |
| `CPUS_ONLINE` set to the arch count (aarch64) | [`src/smp/init/start.rs:35-39`](../../src/smp/init/start.rs#L35-L39 "CPUS_ONLINE") |
| `CPUS_ONLINE` minus one, on a stop IPI | [`src/smp/ipi_handler.rs:87-94`](../../src/smp/ipi_handler.rs#L87-L94 "handle_stop_ipi") |

## The descriptor

`CpuDescriptor` is `repr(C, align(64))`, one cache line or more per CPU ([`src/smp/types.rs:58-59`](../../src/smp/types.rs#L58-L59 "CpuDescriptor")). `CpuDescriptor::new` is a `const fn`, so the table is built at compile time with every slot `Offline` and stage `Unstarted` ([`src/smp/cpu_descriptor.rs:26-45`](../../src/smp/cpu_descriptor.rs#L26-L45 "new")). Its fields that the bring-up and diagnostics read:

| Field | Written by | Read by |
|---|---|---|
| `cpu_id`, `apic_id`, `stack_size` | `set_identity`, before the AP is released | IPI senders, `apic_to_cpu_id` |
| `state` | `set_state`, release store | `state`, acquire load |
| `stage` | the CPU itself, `set_stage` | any CPU, `stage` |
| `idle` | the idle loop of the CPU | `wake_idle_cpu` ([`src/smp/types.rs:69-74`](../../src/smp/types.rs#L69-L74 "idle")) |
| `in_service_seen` | the CPU itself, from its local APIC | the shootdown report |
| `boot_claim` | the AP and the boot CPU | the bring-up race, [SMP boot claim](smp-boot-claim.md) |

`set_identity` stores `stack_size` and `cpu_id` relaxed and then `apic_id` with release, so a reader that acquires the APIC id also sees the CPU number ([`src/smp/cpu_descriptor.rs:80-84`](../../src/smp/cpu_descriptor.rs#L80-L84 "set_identity")). `state` reads the stored byte through `CpuState::from`, which maps any value above 4 to `Offline` ([`src/smp/types.rs:33-44`](../../src/smp/types.rs#L33-L44 "From")).

`CpuState` has five values: `Offline` 0, `Starting` 1, `Online` 2, `GoingOffline` 3 and `Halted` 4 ([`src/smp/types.rs:25-31`](../../src/smp/types.rs#L25-L31 "CpuState")). A panic IPI moves a CPU to `Halted`, a stop IPI moves it through `GoingOffline` to `Halted` ([`src/smp/ipi_handler.rs:74-85`](../../src/smp/ipi_handler.rs#L74-L85 "handle_panic_ipi")).

`in_service_seen` holds three kinds of value: 0 for never looked, 1 for looked and found nothing, and the lowest in-service vector plus 2 otherwise ([`src/smp/types.rs:103-107`](../../src/smp/types.rs#L103-L107 "in_service_seen")). The local APIC report writes it ([`src/sys/apic/local/report.rs:117`](../../src/sys/apic/local/report.rs#L117 "in_service_seen")) and the shootdown report prints it as `isr=unread`, `isr=none` or `isr=` and the vector ([`src/memory/paging/manager/shootdown/report_cpu.rs:57-60`](../../src/memory/paging/manager/shootdown/report_cpu.rs#L57-L60 "in_service_seen")).

## The stage of a CPU

`Stage` is a `repr(u32)` enum of the points a CPU passes, written as it passes each and never cleared, so another CPU can place one that stopped answering ([`src/smp/types.rs:89-97`](../../src/smp/types.rs#L89-L97 "stage")). `set_stage` is a release store by the owner, `stage` an acquire load by anyone ([`src/smp/cpu_descriptor.rs:55-62`](../../src/smp/cpu_descriptor.rs#L55-L62 "set_stage")). `from_u32` maps an unknown number to `Unstarted` ([`src/smp/cpu_stage.rs:42-56`](../../src/smp/cpu_stage.rs#L42-L56 "from_u32")), and `as_str` gives the word the shootdown report prints after `at=` ([`src/smp/cpu_stage_text.rs:22-36`](../../src/smp/cpu_stage_text.rs#L22-L36 "as_str"), [`src/memory/paging/manager/shootdown/report_cpu.rs:49`](../../src/memory/paging/manager/shootdown/report_cpu.rs#L49 "as_str")).

| Stage | Number | Word | Set by |
|---|---|---|---|
| `Unstarted` | 0 | `unstarted` | `CpuDescriptor::new` |
| `ApEntered` | 1 | `ap-entered` | [`src/smp/ap/bring_up.rs:32`](../../src/smp/ap/bring_up.rs#L32 "ApEntered") |
| `LapicArmed` | 2 | `lapic-armed` | [`src/smp/ap/bring_up.rs:73`](../../src/smp/ap/bring_up.rs#L73 "LapicArmed") |
| `InterruptsOn` | 10 | `interrupts-on` | [`src/smp/ap/go_live.rs:27`](../../src/smp/ap/go_live.rs#L27 "InterruptsOn") |
| `Online` | 3 | `online` | [`src/smp/ap/online.rs:43`](../../src/smp/ap/online.rs#L43 "Online") |
| `Reported` | 11 | `reported` | [`src/smp/ap/go_live.rs:53`](../../src/smp/ap/go_live.rs#L53 "Reported") |
| `IdleLoop` | 4 | `idle-loop` | [`src/smp/ap/idle.rs:35`](../../src/smp/ap/idle.rs#L35 "IdleLoop") |
| `IdleCheckingQueue` | 5 | `idle-checking-queue` | [`src/smp/ap/idle.rs:57`](../../src/smp/ap/idle.rs#L57 "IdleCheckingQueue") |
| `EnteringScheduler` | 6 | `entering-scheduler` | [`src/smp/ap/idle_steps.rs:40`](../../src/smp/ap/idle_steps.rs#L40 "EnteringScheduler") |
| `InScheduler` | 7 | `in-scheduler` | [`src/process/scheduler/core.rs:70`](../../src/process/scheduler/core.rs#L70 "InScheduler") |
| `SchedulerIdle` | 8 | `scheduler-idle` | [`src/process/scheduler/core.rs:85`](../../src/process/scheduler/core.rs#L85 "SchedulerIdle") |

The rows are in the order a CPU passes them ([`src/smp/cpu_stage.rs:21-39`](../../src/smp/cpu_stage.rs#L21-L39 "Stage")). `InterruptsOn` sits after `sti`, so a CPU that never enabled interrupts reads differently from one that enabled them and receives none ([`src/smp/cpu_stage.rs:29-31`](../../src/smp/cpu_stage.rs#L29-L31 "InterruptsOn")). The scheduler records its stages through `mark`, which writes nothing on a CPU with no descriptor yet ([`src/process/scheduler/core.rs:93-99`](../../src/process/scheduler/core.rs#L93-L99 "mark")).

## An unregistered CPU

`cpu_id` resolves the running CPU from its interrupt controller id. When that id is in no descriptor, it calls `unregistered`, which prints `[SMP] FATAL unregistered CPU, APIC id N` as a fatal line and halts the CPU rather than give it a guessed index ([`src/smp/cpu_id.rs:40-45`](../../src/smp/cpu_id.rs#L40-L45 "cpu_id"), [`src/smp/cpu_unregistered.rs:23-27`](../../src/smp/cpu_unregistered.rs#L23-L27 "unregistered")). Callers that can go without an answer, such as a shootdown serve point, use `try_cpu_id`, which returns `None` instead ([`src/smp/cpu_id.rs:55-57`](../../src/smp/cpu_id.rs#L55-L57 "try_cpu_id")).

## aarch64 secondaries

On x86_64 the boot CPU fills the descriptor of each AP before it starts it. On aarch64 the arch layer starts the secondaries, and each fills in its own: `register_secondary` takes the roster index and the packed affinity as hardware id, refuses an index past the table, and marks the slot `Online` ([`src/smp/register_secondary.rs:30-36`](../../src/smp/register_secondary.rs#L30-L36 "register_secondary")). The secondary entry calls it inside its check-in, before it counts as online ([`src/arch/aarch64/boot/multicore/ap_entry.rs:71`](../../src/arch/aarch64/boot/multicore/ap_entry.rs#L71 "register_secondary")). A CPU the boot CPU has gone on without fails that check-in, registers nothing and parks ([`src/arch/aarch64/boot/multicore/roll.rs:46`](../../src/arch/aarch64/boot/multicore/roll.rs#L46 "check_in")). One that stops in the middle of it is given up after the same time again ([`src/arch/aarch64/boot/multicore/roll.rs:65`](../../src/arch/aarch64/boot/multicore/roll.rs#L65 "give_up")) and marked `Halted`, so no shootdown waits for it ([`src/smp/register_secondary.rs:40`](../../src/smp/register_secondary.rs#L40 "retire_secondary")).

A secondary that has checked in goes to the idle loop of the APs and takes processes from there, see [scheduling](scheduler-and-smp-scheduling.md).

## The sole CPU shortcut

`sole_cpu_apic_id` returns the boot CPU APIC id from memory while only the boot CPU can run: `SMP_INITIALIZED` is set and `CPU_COUNT` is 1. Otherwise it returns `None` and the caller asks the hardware ([`src/smp/sole_cpu.rs:32-40`](../../src/smp/sole_cpu.rs#L32-L40 "sole_cpu_apic_id")). The acquire load of the flag orders the two release stores `init_bsp` made before it. The x86_64 `current_cpu_id` uses it, because CPUID is a VM exit under hardware virtualization and sits on the syscall, tick and switch paths ([`src/arch/x86_64/abi.rs:63-73`](../../src/arch/x86_64/abi.rs#L63-L73 "sole_cpu_apic_id")).

## Counter structs

`SmpStats` (CPU count, online count, boot CPU APIC id and a vector of `CpuStats`) and `CpuStats` (CPU number, APIC id, state, idle and total cycles, current pid) are declared with getters only ([`src/smp/cpu_stats.rs:26-41`](../../src/smp/cpu_stats.rs#L26-L41 "SmpStats")). No code in `src/` builds either; the `CpuStats` that `crate::sched` exports is the scheduler one ([`src/sched/mod.rs:34`](../../src/sched/mod.rs#L34 "CpuStats")).

## Tests

`secondary_proofs` mounts the descriptor, its types and its stages under the idle loop (`userland/secondary_proofs/src/smp/mod.rs`). `percpu_proofs` mounts the per-CPU block files beside them (`userland/percpu_proofs/src/percpu/mod.rs`), and `kernel_proofs` mounts the bring-up claim files described in [SMP boot claim](smp-boot-claim.md).
