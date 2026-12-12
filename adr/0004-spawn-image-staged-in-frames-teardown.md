# ADR 0004: who owns a staged run, and how every path gives it back

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after security review, for a second review. A step number names a
step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## Why not `Drop`

The first version of this record released the run when the call returned,
the way `Held` gives back its reservation
([`hold.rs:52`](../src/syscall/microkernel/capsule_load/hold.rs#L52 "Drop")).
A thread killed while it yields never returns: the yield sends a dead pid
to `park_dead`
([`perform.rs:63`](../src/process/scheduler/preemption/yield_body/perform.rs#L63 "park_dead")),
which never comes back
([`park.rs:34`](../src/process/exit/park.rs#L34 "park")), so nothing on its
kernel stack is dropped. The stage yields after every unit (step 9) and
the zeroing yields too, so the run, its counts and its entry would leak
until the machine restarts. Release must not depend on the stack.

## The entry

An entry of the books is keyed by a token, a 64-bit count the books raise
by one per call and never reuse within a boot, and holds: the token; the
pid and tgid of the calling thread while the entry is `Live`; the class;
the record buffers of step 5; the run, its physical start and its page
count; the frames the loader was promised and has not yet taken; how far
the run has been zeroed; and a state, `Live` or `Dying`. The calling
thread keeps the token for the length of the call. The counts of the class
share and of the total are sums over all entries, that of a group a sum
over the `Live` entries of its tgid, kept beside the table under the same
lock.

**One owner.** Whoever holds the entry owns everything recorded in it:
the calling thread while it runs, then the drain once it is dead. Only the
owner reads or writes the run, and the entry leaves the table only after
the run in it is zeroed and freed.

**A pid used again.** A pid is free again once the process table lets it
go ([`pid.rs:31`](../src/process/core/table/pid.rs#L31 "pid_taken")), at
the end of finalize
([`finalize.rs:58`](../src/process/exit/finalize.rs#L58 "terminate_process")).
`orphan` runs before that line and clears the pid and the tgid of the
entry as it marks it `Dying`, so a `Dying` entry names no pid: a new
thread given the same pid or tgid finds none of it, its group share does
not count the dying run, and it cannot free a run the drain still zeroes.
As a second check, `purge_for_new_pid`
([`pid.rs:42`](../src/process/core/table/pid.rs#L42 "purge_for_new_pid"))
asks the books for a `Live` entry under the pid it hands out; none can
exist, and one found is made `Dying` with a `[STAGE] live entry at reuse`
line rather than handed on.

## The two release paths

1. **Return.** Every handler that stages has one exit, `stage::finish`,
   on every return, spawned or refused; a glue test checks that no
   handler returns around it. `finish` drops the record buffers, zeroes
   the whole run, all `pages` frames and not only those copied, one
   `SERVE_UNIT` at a time with a yield after each unit, recording the
   progress in the entry, then frees the run and removes the entry.
2. **Teardown.** Process finalize calls `stage::orphan(pid)`.
   [`finalize_teardown`](../src/process/exit/finalize.rs#L15 "finalize_teardown")
   runs only from the drain of queued teardowns, and the drain takes a
   pid only once no CPU is on its tables
   ([`pending.rs:51`](../src/process/exit/pending.rs#L51 "cpu_on_tables")).
   Every teardown queues its pid there
   ([`teardown.rs:93`](../src/process/exit/teardown.rs#L93 "enqueue")),
   the members of a group the leader ends included
   ([`teardown.rs:95`](../src/process/exit/teardown.rs#L95 "end_members")),
   and a pid that parks in a yield was torn down before it parked. So by
   then the dead thread can never touch the run again. `orphan` finds the
   `Live` entries of the pid, drops the record buffers, gives back an
   unused loader promise and marks the entry `Dying`.

Neither `teardown` itself nor `park` releases the run. `teardown` runs
from any CPU while the thread may still be copying into the run on its
own, and `park` runs inside the yield with interrupts masked, where
zeroing up to 256 MiB would be masked work. The reaper only reads an exit
status ([`reap_log.rs:61`](../src/process/exit/reap_log.rs#L61 "reap_exit_status"))
and holds nothing a stage took, so finalize, which every teardown reaches,
is the one place.

**The drain of dying runs.** At each tick that holds no kernel lock,
beside the step of device wipes
([`reclaim.rs:59`](../src/process/exit/reclaim.rs#L59 "step_wipes")),
`stage::step_dying` zeroes one `SERVE_UNIT` of one dying run from where
its owner stopped, and frees the run and removes the entry once it is all
zero. On x86_64 the tick is 100 Hz
([`install.rs:29`](../src/arch/x86_64/interrupt/apic/preemption/install.rs#L29 "TICK_HZ")),
so a dying run of 256 MiB takes 4 096 ticks, about 10 s on four CPUs.
Its frames stay charged to the share of its class until then.
When the last entry leaves the table, the books print
`[STAGE] idle free=F low=L entries=0 broker=0 spawn=0 open=0`, the line
the booted tests read.

## Zeroing

The whole run is zeroed before every free, on both paths: a copy that
faults with EFAULT partway leaves the rest of the run holding whatever
the previous owner of those frames wrote, and
[`free_contiguous`](../src/memory/phys/allocator/contiguous.rs#L70 "free_contiguous")
does not zero. The run is never `AllocFlags::ZERO` at claim, which would
zero it under the allocator lock
([`contiguous.rs:62`](../src/memory/phys/allocator/contiguous.rs#L62 "ZERO")).
How the free reports a run kept by the quarantine or refused is on the
[alloc](0004-spawn-image-staged-in-frames-alloc.md) page.

## Lock order

The lock of the books and the lock of the allocator are never held
together: step 8 charges the entry, lets the lock of the books go,
searches and claims the run, then takes the books again to record the
run or to give the charge back. The search can yield between its
stretches; the charge is in the entry by then, so a thread killed there
leaves a charge that `orphan` gives back with the rest.
