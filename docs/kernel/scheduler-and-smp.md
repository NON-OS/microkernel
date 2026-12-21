# Scheduler and SMP

How the NONOS kernel starts every CPU in the machine, what it keeps per CPU, and how each CPU decides which process to run next.

## Parts

- [How many CPUs run, starting the other CPUs, and per-CPU state](scheduler-and-smp-cpus.md)
- [Choosing what runs, spreading work, time slices, sleep and shootdowns](scheduler-and-smp-scheduling.md)
- [The saved kernel context of a thread](process-saved-context.md)
- [SMP boot budget and the ticket lock guard](smp-boot-budget-and-ticket-guard.md)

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
- [SMP CPU descriptors](smp-cpu-descriptors.md), [SMP boot claim](smp-boot-claim.md), [SMP long waits](smp-long-wait-report.md) and [Interrupts: legacy PIC, APIC front and early IDT](interrupts-pic-apic-early-idt.md)
