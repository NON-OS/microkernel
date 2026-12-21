# Lock waits that never end

Part of [scheduler and SMP](scheduler-and-smp.md).

Kernel code takes its scheduler, paging and registry locks with interrupts masked, through `lock_responsive` ([`src/smp/responsive.rs:53-55`](../../src/smp/responsive.rs#L53-L55 "lock_responsive"), [`src/smp/responsive.rs:19-22`](../../src/smp/responsive.rs#L19-L22 "interrupts")). A wait for one of them that never ends stops its CPU without a sound: no tick arrives to say so, and on a machine with one CPU nothing at all runs again. A lock taken twice on one exit path stops the boot at the first process to exit.

So every wait through `lock_responsive` that lasts `REPORT_MS`, 1000 ms, prints two short lines on serial, and a third for a re-take, and keeps waiting ([`src/smp/spin_watch.rs:25`](../../src/smp/spin_watch.rs#L25 "REPORT_MS"), [`src/smp/spin_wait.rs:46-66`](../../src/smp/spin_wait.rs#L46-L66 "wait")). It is printed once per wait, never once per spin ([`src/smp/spin_watch.rs:40-41`](../../src/smp/spin_watch.rs#L40-L41 "due")):

```text
[LOCK] cpu=0 waiting ms=1000 pid=0x0000000000000008 at src/kernel_core/surface_registry/pin/dma_held.rs:34
[LOCK] cpu=0 held from src/kernel_core/surface_registry/pin/orphans.rs:41
[FATAL] cpu=0 lock re-taken by its own holder, cannot go on
```

These are the lines a lock taken twice on one exit path prints on a boot with one CPU.

- `at` is where this wait called `lock_responsive`; each line names its CPU, since the lines of another CPU may fall between them ([`src/smp/spin_report.rs:31-39`](../../src/smp/spin_report.rs#L31-L39 "report")).
- `pid` is the process the waiting CPU runs for ([`src/smp/spin_report.rs:38`](../../src/smp/spin_report.rs#L38 "current_pid")).
- `held from` is where the lock was last taken. A lock somebody waits on is held, so its last taker is its holder. When another lock has used the same slot in the meantime, the line says `holder unknown` ([`src/smp/spin_holders.rs:64-72`](../../src/smp/spin_holders.rs#L64-L72 "taker"), [`src/smp/spin_report.rs:49`](../../src/smp/spin_report.rs#L49 "holder")).

## A lock taken again by its own holder

When the frame of the holder lies on the kernel stack of the waiting CPU itself, the thread of the waiter itself holds the lock, and the wait can never end. Only that thread runs on that stack. Which of the two frames is higher is not asked: inlining can fold the holder and the waiter into one frame, as it folded `reclaim_dma` into `orphans::reclaim`. The third line then says so ([`src/smp/spin_verdict.rs:43-62`](../../src/smp/spin_verdict.rs#L43-L62 "judge"), [`src/smp/spin_report.rs:54-58`](../../src/smp/spin_report.rs#L54-L58 "FATAL")):

```text
[FATAL] cpu=0 lock re-taken by its own holder, cannot go on
```

The waiter knows its own stack exactly on x86_64: the per-CPU block holds the top of the 32 KiB kernel stack of the running process (`kernel_stack_top`), and stacks that are in use never overlap, so a lock held on any other CPU is never judged this way ([`src/smp/spin_report.rs:61-66`](../../src/smp/spin_report.rs#L61-L66 "stack"), [`src/smp/spin_verdict.rs:35-36`](../../src/smp/spin_verdict.rs#L35-L36 "ReTaken")). Two cases add only `, likely re-taken by its own holder` to the `held from` line, when the frame of the holder is within 32 KiB of that of the waiter:

- the stack bounds of the waiter are not known: a boot stack, or any waiter on aarch64 or riscv64, where nothing writes `kernel_stack_top`;
- the last take was by a reader. Another reader may still hold the lock after that one let go, so a take by a reader is never judged a re-take.

Neither changes what the CPU does: it goes on waiting.

## What it costs

Each successful take writes the address of the lock, its call site, a stack address and whether it was a reader into one of 64 slots ([`src/smp/spin_watch.rs:28`](../../src/smp/spin_watch.rs#L28 "SLOTS"), [`src/smp/spin_holders.rs:53-60`](../../src/smp/spin_holders.rs#L53-L60 "note")): four plain stores and a release store, with no read of the interrupt controller. Nothing is cleared on release ([`src/smp/spin_holders.rs:19-21`](../../src/smp/spin_holders.rs#L19-L21 "release")). The report itself runs only on a wait of a second and allocates nothing. It is bounded, and takes only the serial lock: nothing takes the serial lock through `lock_responsive`, and its holders only write bytes ([`src/smp/spin_report.rs:29-31`](../../src/smp/spin_report.rs#L29-L31 "serial")).

## Limits

- Only locks taken through `lock_responsive` are watched. The `PENDING` of the cryptoblock and the `LIVE` of the import stream are among them ([`src/fs/cryptoblock/pending.rs:52`](../../src/fs/cryptoblock/pending.rs#L52 "PENDING"), [`src/fs/blockfs_volume/import_feed/finish.rs:34`](../../src/fs/blockfs_volume/import_feed/finish.rs#L34 "LIVE")). The `VOLUME` of the /data volume is a trip lock ([`src/fs/blockfs_volume/state.rs:35`](../../src/fs/blockfs_volume/state.rs#L35 "VOLUME"), [`src/services/lifecycle/trip_lock.rs:17`](../../src/services/lifecycle/trip_lock.rs#L17 "trip")), which a holder may keep across the round trips of the disk, whose waiters rest instead of spinning, and whose holder, killed asleep, is swept by the next caller ([`src/fs/blockfs_volume/state.rs:46`](../../src/fs/blockfs_volume/state.rs#L46 "forget")). A plain `.lock()` or `RwLock::write()` that never ends is still silent.
- A wait shorter than a second is not reported. A held lock that is slow but finishes, under emulation for example, can print a line and carry on.
- The site of the holder is the call site of `lock_responsive`. A helper that takes the lock for its callers names itself, not them.

## The lock of the paging manager

The capability check of every system call and every context switch looks an
address space up, so the lock of the paging manager is the most contended lock in
the kernel. It is held to three rules:

- `PAGING_MANAGER` is a `TicketMutex` ([`src/memory/paging/manager/api/globals.rs:26`](../../src/memory/paging/manager/api/globals.rs#L26 "PAGING_MANAGER"), [`src/smp/ticket.rs:32-35`](../../src/smp/ticket.rs#L32-L35 "TicketMutex")): each taker draws a number and is served when it comes up, so none waits behind more than the takers that asked first. A mapping loop that lets go and takes again page by page cannot starve a CPU spinning from further away. `lock_responsive` takes it as it takes a spin mutex ([`src/smp/responsive_lock.rs:47-55`](../../src/smp/responsive_lock.rs#L47-L55 "TicketMutex")), with the same shootdown service and the same report.
- Who owns which address space is kept in a directory read without the lock ([`src/memory/paging/manager/directory/mod.rs:17-23`](../../src/memory/paging/manager/directory/mod.rs#L17-L23 "lock")): 1024 slots, each a sequence lock whose only writer is the holder of the manager lock ([`src/memory/paging/manager/directory/table.rs:24`](../../src/memory/paging/manager/directory/table.rs#L24 "SLOTS"), [`src/memory/paging/manager/directory/slot.rs:19-20`](../../src/memory/paging/manager/directory/slot.rs#L19-L20 "sequence")). Switches, capability checks and the asid lookups read it; only if it ever runs out of room does a miss ask the manager.
- Every holder of the manager lock masks interrupts. A number drawn by code an interrupt has stopped would hold up every CPU behind it.

There is no manager-wide "active table": on more than one CPU it would name whichever CPU switched last. Walks of the running space read the root register ([`src/arch/active_page_table_root.rs:23-25`](../../src/arch/active_page_table_root.rs#L23-L25 "active_page_table_root")). The boot that showed the contention is in the [release evidence](../release-evidence/0.9.3/regression-paging-lock/README.md).

`userland/kernel_proofs/src/ticket_lock` compiles `src/smp/ticket.rs` ([`userland/kernel_proofs/src/ticket_lock/mod.rs:29`](../../userland/kernel_proofs/src/ticket_lock/mod.rs#L29 "path")) and proves the order ([`userland/kernel_proofs/src/ticket_lock/tests.rs:21`](../../userland/kernel_proofs/src/ticket_lock/tests.rs#L21 "numbers_are_served_in_the_order_drawn"), [`userland/kernel_proofs/src/ticket_lock/race_tests.rs:24`](../../userland/kernel_proofs/src/ticket_lock/race_tests.rs#L24 "one_holder_at_a_time_across_threads")): numbers served as drawn, a holder taking again comes after a waiter, a try never jumps the line or leaves a number behind, one holder at a time across four threads, and a waiter behind three hogs gets in within three holds. `userland/kernel_proofs/src/asid_directory` compiles the directory ([`userland/kernel_proofs/src/asid_directory/mod.rs:27-29`](../../userland/kernel_proofs/src/asid_directory/mod.rs#L27-L29 "path")) and proves it: found by asid, pid and root until withdrawn, the lowest asid answers as the table of the manager would, slots are reused, an overflow is known, and readers on three threads never see half of the change of a writer across 20,000 of them ([`userland/kernel_proofs/src/asid_directory/race_tests.rs:56`](../../userland/kernel_proofs/src/asid_directory/race_tests.rs#L56 "asid")).

## The static check

`nonos-ci/check-lock-retake.py`, run by the static checks ([`nonos-ci/run-static-checks.sh:5599`](../../nonos-ci/run-static-checks.sh#L5599 "retake_check")), reads `src/` ([`nonos-ci/check-lock-retake.py:40-47`](../../nonos-ci/check-lock-retake.py#L40-L47 "main")) and fails when a lock is held across its own take: taken again in the same function, or held across a call to a function that takes it, directly or through further calls. It reads by name. A lock is a `static` `Mutex` or `RwLock` whose name no other static has. A call is followed when it names, as `f(` or `a::b::f(`, a function no other function shares a name with. A guard is held as Rust 2021 holds it: a `let` of the take itself to the end of its block or its `drop`, a `match`, `if let` or `while let` on a take through its body, any other take to the end of its statement or of a plain `if` condition. Method calls, function values, trait calls and `Drop` are not followed; a re-take through one of those is left to the runtime report above. Its fixtures (`nonos-ci/lock_retake/fixtures/`) run first ([`nonos-ci/check-lock-retake.py:26-28`](../../nonos-ci/check-lock-retake.py#L26-L28 "fixture")), and every rule in it has a fixture that fails without it.

## Proofs

`userland/kernel_proofs/src/spin_watch` compiles `src/smp/spin_watch.rs` and `src/smp/spin_verdict.rs` ([`userland/kernel_proofs/src/spin_watch/mod.rs:40-42`](../../userland/kernel_proofs/src/spin_watch/mod.rs#L40-L42 "path")) and checks: the report comes once and only at the mark, a clock read behind the start is no wait, a holder anywhere on the stack of the waiter itself is a re-take whichever frame is higher, a hold on any other stack never is, the take of a reader is at most "likely", a waiter off its known stack says only "likely", the window is one process kernel stack, and neighbouring locks get their own slots.

## See also

- [Scheduler and SMP](scheduler-and-smp.md)
- [Panic and boot stop](panic-and-boot-stop.md)
