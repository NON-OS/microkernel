# Process accounting

This page covers what each process costs the kernel, counted where it happens: the per-process event counters, the system totals, idle time, the user and kernel split of ticks and CPU time charged at each switch; part of [The kernel](README.md).

## What it is for

`src/process/accounting` counts syscalls, messages, page faults, switches and ticks per pid in fixed slots, so a hot path pays one relaxed atomic add and never a lock. System totals sit beside them, with the interrupt count and the idle ticks. `MkProcStat` reads all of it ([`src/process/accounting/mod.rs:17-26`](../../src/process/accounting/mod.rs#L17-L26 "MkProcStat")). CPU time is kept apart: it is measured at each switch and charged to the process block itself.

## The per-process counters

`Kind` names the six counted events; its discriminant is the column index ([`src/process/accounting/kind.rs:19-37`](../../src/process/accounting/kind.rs#L19-L37 "Kind")):

| Kind | Column | Counted at |
|---|---|---|
| `Syscall` | 0 | syscall entry ([`src/syscall/entry.rs:41`](../../src/syscall/entry.rs#L41 "Syscall"), [`src/arch/x86_64/syscall/manager/entry.rs:64-68`](../../src/arch/x86_64/syscall/manager/entry.rs#L64-L68 "Syscall")) |
| `IpcTx` | 1 | send, call and reply ([`src/syscall/microkernel/ipc/send.rs:36`](../../src/syscall/microkernel/ipc/send.rs#L36 "IpcTx"), [`src/syscall/microkernel/ipc/call/sys_ipc_call.rs:70`](../../src/syscall/microkernel/ipc/call/sys_ipc_call.rs#L70 "IpcTx")) |
| `IpcRx` | 2 | a message copied out ([`src/syscall/microkernel/ipc/recv_take.rs:39`](../../src/syscall/microkernel/ipc/recv_take.rs#L39 "IpcRx")) |
| `Fault` | 3 | the fault trampoline shim ([`src/interrupts/isr/trampolines/shims/errors.rs:56-60`](../../src/interrupts/isr/trampolines/shims/errors.rs#L56-L60 "Fault")) |
| `Switch` | 4 | the hand-off to the next process ([`src/process/scheduler/preemption/hand_off.rs:63-64`](../../src/process/scheduler/preemption/hand_off.rs#L63-L64 "Switch")) |
| `UserTick` | 5 | a tick that landed in user code (`tick_charge`, below) |

The table `COUNTS` is 256 slots of six `AtomicU64` columns, and `OWNERS` says which pid holds each slot ([`src/process/accounting/counters.rs:26-30`](../../src/process/accounting/counters.rs#L26-L30 "SLOTS")). A pid maps to slot `pid % 256` ([`src/process/accounting/owner.rs:35-37`](../../src/process/accounting/owner.rs#L35-L37 "slot")).

| Call | What it does |
|---|---|
| `bump(pid, kind)` | adds 1 with a relaxed add, only when `pid` holds its slot ([`src/process/accounting/counters.rs:55-60`](../../src/process/accounting/counters.rs#L55-L60 "bump")) |
| `snapshot(pid)` | reads the six columns into a `Snapshot`, then asks `still_holds`; zeros when the pid does not hold the slot before or after ([`src/process/accounting/counters.rs:64-83`](../../src/process/accounting/counters.rs#L64-L83 "snapshot")) |
| `claim(pid, taken)` | gives `pid` its slot from zero when the id is handed out ([`src/process/accounting/counters.rs:87-89`](../../src/process/accounting/counters.rs#L87-L89 "claim")) |
| `clear(pid)` | frees and zeroes the slot at teardown, when `pid` holds it ([`src/process/accounting/counters.rs:92-94`](../../src/process/accounting/counters.rs#L92-L94 "clear")) |

The pid allocator calls `claim` with `pid_taken` as it hands each id out, under its own lock ([`src/process/core/table/pid.rs:43`](../../src/process/core/table/pid.rs#L43 "claim")), and `finalize` calls `clear` ([`src/process/exit/finalize.rs:62`](../../src/process/exit/finalize.rs#L62 "clear")). `MkProcStat` fills each process row from `snapshot` ([`src/syscall/microkernel/procstat_fill.rs:29`](../../src/syscall/microkernel/procstat_fill.rs#L29 "snapshot")).

## Slot owners

Processes and threads draw ids from one allocator, so two live ids can map to one slot. `Owners<N>` keeps one `AtomicU32` owner per slot, 0 when free; id 0 is the kernel before any process exists and never owns one ([`src/process/accounting/owner.rs:25-32`](../../src/process/accounting/owner.rs#L25-L32 "Owners")).

- `holds(pid)`: `pid` is not 0 and the owner word equals it, acquire load ([`src/process/accounting/owner.rs:40-43`](../../src/process/accounting/owner.rs#L40-L43 "holds")).
- `still_holds(pid)`: an acquire fence, then `holds`, so a count read after another id claimed the slot answers false ([`src/process/accounting/owner.rs:47-51`](../../src/process/accounting/owner.rs#L47-L51 "still_holds")).
- `claim(pid, taken, zero)`: refuses id 0, and refuses when another id holds the slot and `taken` says it is still live. Otherwise it stores 0 as owner, fences with release, zeroes the counts, and stores `pid` with release ([`src/process/accounting/owner.rs:57-75`](../../src/process/accounting/owner.rs#L57-L75 "claim")).
- `release(pid, zero)`: only for the holder; zeroes first, then compare-exchanges the owner back to 0, so no claim can take the slot between ([`src/process/accounting/owner.rs:79-87`](../../src/process/accounting/owner.rs#L79-L87 "release")).

The scheduler tick table uses the same `Owners` type ([`src/process/scheduler/preemption/proc_ticks.rs:23`](../../src/process/scheduler/preemption/proc_ticks.rs#L23 "Owners")).

## System totals

`Total` names seven counters in one array of `AtomicU64` ([`src/process/accounting/totals.rs:22-38`](../../src/process/accounting/totals.rs#L22-L38 "Total")): `Syscalls`, `IpcMessages`, `Faults`, `Interrupts`, `Switches`, `UserTicks` and `KernelTicks`. `bump_total` is one relaxed add ([`src/process/accounting/totals.rs:51-54`](../../src/process/accounting/totals.rs#L51-L54 "bump_total")); `totals` reads all seven into `Totals` ([`src/process/accounting/totals.rs:56-67`](../../src/process/accounting/totals.rs#L56-L67 "totals")). The interrupt count is bumped by both APIC EOI paths ([`src/interrupts/apic/eoi.rs:22`](../../src/interrupts/apic/eoi.rs#L22 "bump_total"), [`src/arch/x86_64/interrupt/apic/ops_core.rs:71`](../../src/arch/x86_64/interrupt/apic/ops_core.rs#L71 "bump_total")) and, on aarch64, as each interrupt is served ([`src/arch/aarch64/exceptions/handlers/irq.rs:77`](../../src/arch/aarch64/exceptions/handlers/irq.rs#L77 "bump_total")). The `MkProcStat` header carries the totals and the idle ticks ([`src/syscall/microkernel/procstat_header_fill.rs:24-33`](../../src/syscall/microkernel/procstat_header_fill.rs#L24-L33 "totals")).

## Ticks: idle, user and kernel

When nothing is runnable the scheduler halts the CPU. Before idle time had its own account, the waking tick was charged to whichever process ran last ([`src/process/accounting/idle.rs:19-24`](../../src/process/accounting/idle.rs#L19-L24 "idle")). Now:

1. The timer trampoline records where the tick landed with `set_tick_origin`, from the privilege of the interrupted frame, in the per-CPU `tick_from_user` flag ([`src/process/accounting/split.rs:30-32`](../../src/process/accounting/split.rs#L30-L32 "set_tick_origin"), [`src/interrupts/isr/timer_trampoline/handler.rs:101`](../../src/interrupts/isr/timer_trampoline/handler.rs#L101 "set_tick_origin")).
2. The scheduler tick asks `is_idle`. When the per-CPU `accounting_idle` flag is up it calls `tick_idle`, else `tick_charge(pid)` ([`src/process/scheduler/preemption/tick.rs:52-57`](../../src/process/scheduler/preemption/tick.rs#L52-L57 "tick_idle")).
3. `tick_idle` adds 1 to `IDLE_TICKS` ([`src/process/accounting/idle.rs:51-53`](../../src/process/accounting/idle.rs#L51-L53 "tick_idle")). `tick_charge` adds a `UserTick` to the pid and `UserTicks` to the totals for a user tick, and `KernelTicks` only otherwise ([`src/process/accounting/split.rs:37-44`](../../src/process/accounting/split.rs#L37-L44 "tick_charge")).

`idle_enter` settles the CPU time of the current pid, raises `accounting_idle` and arms the wake timer backstop; `idle_leave` restarts the clock and lowers the flag ([`src/process/accounting/idle.rs:31-42`](../../src/process/accounting/idle.rs#L31-L42 "idle_enter")). The scheduler idle loop, the AP idle loop, the yield idle path and the exit park loop each wrap their halt in these two calls ([`src/process/scheduler/core.rs:86-88`](../../src/process/scheduler/core.rs#L86-L88 "idle_enter"), [`src/smp/ap/idle_steps.rs:52-57`](../../src/smp/ap/idle_steps.rs#L52-L57 "idle_enter"), [`src/process/exit/park.rs:74-76`](../../src/process/exit/park.rs#L74-L76 "idle_enter")). Both flags are per-CPU fields ([`src/smp/percpu/types.rs:67-70`](../../src/smp/percpu/types.rs#L67-L70 "accounting_idle")).

## CPU time

`RECORDS` holds one `CpuRecord` per CPU, `MAX_CPUS` of them, each naming the pid the CPU charges and since when; only the CPU itself writes its record ([`src/process/accounting/cpu_clock.rs:42-46`](../../src/process/accounting/cpu_clock.rs#L42-L46 "RECORDS"), [`src/process/accounting/cpu_clock.rs:17-22`](../../src/process/accounting/cpu_clock.rs#L17-L22 "record")).

- `cpu_hand_to(pid)` charges the recorded pid up to `now_ns` through `PROCESS_TABLE.charge_cpu`, records `pid` from now, and answers the pid before; 0 records no one ([`src/process/accounting/cpu_clock.rs:50-57`](../../src/process/accounting/cpu_clock.rs#L50-L57 "cpu_hand_to")).
- `cpu_hand_back(pid)` puts the record back when the switch did not happen ([`src/process/accounting/cpu_clock.rs:61-65`](../../src/process/accounting/cpu_clock.rs#L61-L65 "cpu_hand_back")).
- `cpu_settle` charges up to now and keeps charging the same pid ([`src/process/accounting/cpu_clock.rs:68-72`](../../src/process/accounting/cpu_clock.rs#L68-L72 "cpu_settle")); `restart` restarts the clock after a halt, without the table ([`src/process/accounting/cpu_clock.rs:75-79`](../../src/process/accounting/cpu_clock.rs#L75-L79 "restart")).

`switch_to_process` hands the CPU to the new pid, and hands back on return or when the pid died after the claim ([`src/process/scheduler/selection/switching.rs:30-51`](../../src/process/scheduler/selection/switching.rs#L30-L51 "cpu_hand_to")). A CPU leaving a dead process charges its last slice with `cpu_hand_to(0)` before it leaves the tables ([`src/process/exit/park.rs:38`](../../src/process/exit/park.rs#L38 "cpu_hand_to")), and the first process started by hand is handed to at init ([`src/kernel_core/init/entry/microkernel_main.rs:75`](../../src/kernel_core/init/entry/microkernel_main.rs#L75 "cpu_hand_to")). Charging takes the read lock of the process table; the drain that removes blocks takes the write lock only at a tick from user mode or with `is_idle` up, so a CPU never spins on its own write lock ([`src/process/accounting/cpu_clock.rs:32-36`](../../src/process/accounting/cpu_clock.rs#L32-L36 "cpu_settle")). At worst the last slice of a pid that left finds no block and is dropped.

## Failure behaviour

Nothing here returns an error. A CPU with no record, an index past `MAX_CPUS`, charges nothing.

## Tests

`userland/kernel_proofs/src/process` mounts `owner.rs` by `#[path]` as `counter_owner` ([`userland/kernel_proofs/src/process/mod.rs:114-118`](../../userland/kernel_proofs/src/process/mod.rs#L114-L118 "counter_owner")). `counter_owner_tests.rs` holds the owner rule: two live ids on one slot never share counts, the teardown of one leaves the counts of the holder, a slot whose holder ended is claimed again from zero, and id 0 never owns one ([`userland/kernel_proofs/src/process/counter_owner_tests.rs:62`](../../userland/kernel_proofs/src/process/counter_owner_tests.rs#L62 "two_live_ids_on_one_slot_never_share_counts"), [`userland/kernel_proofs/src/process/counter_owner_tests.rs:118`](../../userland/kernel_proofs/src/process/counter_owner_tests.rs#L118 "id_zero_is_never_an_owner")). `counter_owner_wiring_tests.rs` reads the kernel source to check that every charge and read asks the owner, and that ids claim at hand-out and free at teardown ([`userland/kernel_proofs/src/process/counter_owner_wiring_tests.rs:25`](../../userland/kernel_proofs/src/process/counter_owner_wiring_tests.rs#L25 "every_charge_and_read_of_the_kernel_tables_asks_the_owner")). The same crate mounts `process/core/cpu_time.rs`, and `cpu_time_sites_tests.rs` checks the charge sites above: the switch and its hand-back, the dead process, the halt ([`userland/kernel_proofs/src/process/cpu_time_sites_tests.rs:20`](../../userland/kernel_proofs/src/process/cpu_time_sites_tests.rs#L20 "a_switch_charges_the_pid_left_and_puts_the_record_back_when_it_returns")).
