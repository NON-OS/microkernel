# Job control: the stop flag and stopping a group

This page covers the stop flag the kernel keeps beside the scheduling state of a thread and how a whole group is stopped.

## A stop flag beside the state

A stopped thread keeps its scheduling state: Ready and queued, Running,
asleep or blocked. Stopped is a flag on the process control block
(`stopped`, `src/process/core/pcb.rs`), written by `set_stopped` and
`clear_stopped` under the state lock of the thread (`src/process/job/flag.rs`).
It is never a value of the state itself, so a stop rewrites no sleep, no
deadline, no wake and no register.

Two places turn a thread into a running one, and both read the flag under
the same state lock before they store Running:

- `claim` (`src/process/scheduler/selection/claim.rs`), where every CPU,
  whatever path chose the process, makes a Ready process Running. A flagged
  process is refused.
- `run_on` (`src/process/scheduler/preemption/hand_off.rs`), where a
  preempted thread with nothing else to run carries on. A flagged thread is
  refused, and its CPU waits in `wait_out_stop`
  (`src/process/scheduler/preemption/yield_body/stopped.rs`): it runs
  whatever else is picked and halts between picks until a continue lets
  `claim` hand the thread back.

So a claim either happens before the flag is set, and the stop waits for
that thread to leave its CPU, or it sees the flag. There is no third case.

The run queue is not touched. It holds every Ready and Running pid, refuses
a duplicate, and drops a pid only when it sleeps or exits. A wake that
arrives while a thread is stopped queues it as any wake does; the thread
stays queued and unclaimed until it is continued, so the wake is held, not
lost.

## Stopping a group

`stop_group(caller, tgid)` (`src/process/job/stop.rs`) stops every thread in
the thread group of the target:

1. Each round walks the group from a fresh read of the process table,
   flags each member not yet flagged, and sends the reschedule interrupt to
   every CPU still running a member, so it switches at its next preemption
   point.
2. The round ends the stop when it flags no new member and finds none
   Running. Running is the state, not a CPU record of what it last ran: a
   CPU waiting out a stop holds the stack of the thread but runs none of its
   code.
3. A member that is not running creates no thread, so once every flagged
   member is off its CPU, a round that flags nobody new is the last. That is
   what catches a thread created mid-stop by a member not yet flagged.
4. Between rounds the caller sleeps `CHECK_SLICE_MS`, 2 ms, and yields. It
   never spins and never waits with interrupts off; when caller and target
   share a CPU, that sleep is what lets the target be switched out.

A thread created by a flagged thread is born stopped: `spawn_thread_in`
and `spawn_thread_parked` copy the flag of the creator under its own
state lock before the new thread enters the table
(`src/process/core/table/thread_spawn.rs`).

The wait has an end. A long stretch of kernel code that cannot be preempted
holds back the preemption point of a member, and a reschedule interrupt can be
lost, so after `JOB_STOP_WAIT_MS`, 100 ms, `stop_group` returns
`StopRefused` and the call answers `ERRNO_AGAIN`. Every member stays
flagged and none is claimed again; the last ones leave at their next
switch, and asking again finishes the wait.
