# Lock waits that never end

Part of [scheduler and SMP](scheduler-and-smp.md).

Kernel code takes its scheduler, paging and registry locks with interrupts masked, through `lock_responsive` (`src/smp/responsive.rs`). A wait for one of them that never ends stops its CPU without a sound: no tick arrives to say so, and on a machine with one CPU nothing at all runs again. A lock taken twice on one exit path stops the boot at the first process to exit.

So every wait through `lock_responsive` that lasts `REPORT_MS`, 1000 ms, prints two short lines on serial, and a third for a re-take, and keeps waiting (`src/smp/spin_watch.rs`, `src/smp/spin_wait.rs`). It is printed once per wait, never once per spin:

```text
[LOCK] cpu=0 waiting ms=1000 pid=0x0000000000000008 at src/kernel_core/surface_registry/pin/dma_held.rs:34
[LOCK] cpu=0 held from src/kernel_core/surface_registry/pin/orphans.rs:41
[FATAL] cpu=0 lock re-taken by its own holder, cannot go on
```

These are the lines a lock taken twice on one exit path prints on a boot with one CPU.

- `at` is where this wait called `lock_responsive`; each line names its CPU, since the lines of another CPU may fall between them.
- `pid` is the process the waiting CPU runs for.
- `held from` is where the lock was last taken. A lock somebody waits on is held, so its last taker is its holder. When another lock has used the same slot in the meantime, the line says `holder unknown`.

## A lock taken again by its own holder

When the frame of the holder lies on the kernel stack of the waiting CPU itself, the thread of the waiter itself holds the lock, and the wait can never end. Only that thread runs on that stack. Which of the two frames is higher is not asked: inlining can fold the holder and the waiter into one frame, as it folded `reclaim_dma` into `orphans::reclaim`. The third line then says so:

```text
[FATAL] cpu=0 lock re-taken by its own holder, cannot go on
```

The waiter knows its own stack exactly on x86_64: the per-CPU block holds the top of the 32 KiB kernel stack of the running process (`kernel_stack_top`), and stacks that are in use never overlap, so a lock held on any other CPU is never judged this way (`src/smp/spin_verdict.rs`). Two cases add only `, likely re-taken by its own holder` to the `held from` line, when the frame of the holder is within 32 KiB of that of the waiter:

- the stack bounds of the waiter are not known: a boot stack, or any waiter on aarch64 or riscv64, where nothing writes `kernel_stack_top`;
- the last take was by a reader. Another reader may still hold the lock after that one let go, so a take by a reader is never judged a re-take.

Neither changes what the CPU does: it goes on waiting.

## What it costs

Each successful take writes the address of the lock, its call site, a stack address and whether it was a reader into one of 64 slots (`src/smp/spin_holders.rs`, `fn note`): four plain stores and a release store, with no read of the interrupt controller. Nothing is cleared on release. The report itself runs only on a wait of a second and allocates nothing. It is bounded, and takes only the serial lock: nothing takes the serial lock through `lock_responsive`, and its holders only write bytes.

Measured on the host, an uncontended take and release, 11 runs of 50 million each: median 8.63 ns with the note and 8.94 ns without it, inside the spread between runs (8.3 to 11.9 ns).

## Limits

- Only locks taken through `lock_responsive` are watched. The `PENDING` of the cryptoblock and the `LIVE` of the import stream are among them. The `VOLUME` of the /data volume is a trip lock (`src/services/lifecycle/trip_lock.rs`), which a holder may keep across the round trips of the disk, whose waiters rest instead of spinning, and whose holder, killed asleep, is swept by the next caller (`src/fs/blockfs_volume/state.rs`). A plain `.lock()` or `RwLock::write()` that never ends is still silent.
- A wait shorter than a second is not reported. A held lock that is slow but finishes, under emulation for example, can print a line and carry on.
- The site of the holder is the call site of `lock_responsive`. A helper that takes the lock for its callers names itself, not them.

## The lock of the paging manager

The capability check of every system call and every context switch looks an
address space up, so the lock of the paging manager is the most contended lock in
the kernel. It is held to three rules:

- `PAGING_MANAGER` is a `TicketMutex` (`src/smp/ticket.rs`): each taker draws a number and is served when it comes up, so none waits behind more than the takers that asked first. A mapping loop that lets go and takes again page by page cannot starve a CPU spinning from further away. `lock_responsive` takes it as it takes a spin mutex (`src/smp/responsive_lock.rs`), with the same shootdown service and the same report.
- Who owns which address space is kept in a directory read without the lock (`src/memory/paging/manager/directory/`): 1024 slots, each a sequence lock whose only writer is the holder of the manager lock. Switches, capability checks and the asid lookups read it; only if it ever runs out of room does a miss ask the manager.
- Every holder of the manager lock masks interrupts. A number drawn by code an interrupt has stopped would hold up every CPU behind it.

There is no manager-wide "active table": on more than one CPU it would name whichever CPU switched last. Walks of the running space read the root register. The boot that showed the contention is in the [release evidence](../release-evidence/0.9.3/regression-paging-lock/README.md).

`userland/kernel_proofs/src/ticket_lock` proves the order: numbers served as drawn, a holder taking again comes after a waiter, a try never jumps the line or leaves a number behind, one holder at a time across four threads, and a waiter behind three hogs gets in within three holds. `userland/kernel_proofs/src/asid_directory` proves the directory: found by asid, pid and root until withdrawn, the lowest asid answers as the table of the manager would, slots are reused, an overflow is known, and readers on three threads never see half of the change of a writer across 20,000 of them.

## The static check

`nonos-ci/check-lock-retake.py`, run by the static checks, reads `src/` and fails when a lock is held across its own take: taken again in the same function, or held across a call to a function that takes it, directly or through further calls. It reads by name. A lock is a `static` `Mutex` or `RwLock` whose name no other static has. A call is followed when it names, as `f(` or `a::b::f(`, a function no other function shares a name with. A guard is held as Rust 2021 holds it: a `let` of the take itself to the end of its block or its `drop`, a `match`, `if let` or `while let` on a take through its body, any other take to the end of its statement or of a plain `if` condition. Method calls, function values, trait calls and `Drop` are not followed; a re-take through one of those is left to the runtime report above. Its fixtures (`nonos-ci/lock_retake/fixtures/`) run first, and every rule in it has a fixture that fails without it.

## Proofs

`userland/kernel_proofs/src/spin_watch` compiles `src/smp/spin_watch.rs` and `src/smp/spin_verdict.rs` and checks: the report comes once and only at the mark, a clock read behind the start is no wait, a holder anywhere on the stack of the waiter itself is a re-take whichever frame is higher, a hold on any other stack never is, the take of a reader is at most "likely", a waiter off its known stack says only "likely", the window is one process kernel stack, and neighbouring locks get their own slots.

## See also

- [Scheduler and SMP](scheduler-and-smp.md)
- [Panic and boot stop](panic-and-boot-stop.md)
