# Job control: the stop flag and stopping a group

The stop flag the kernel keeps beside the scheduling state of a thread, and how a whole group is stopped.

## A stop flag beside the state

A stopped thread keeps its scheduling state: Ready and queued, Running,
asleep or blocked. Stopped is a flag on the process control block
([`src/process/core/pcb.rs:98`](../../src/process/core/pcb.rs#L98 "stopped")), written by `set_stopped` and
`clear_stopped` under the state lock of the thread ([`src/process/job/flag.rs:25-37`](../../src/process/job/flag.rs#L25-L37 "set_stopped")).
It is never a value of the state itself, so a stop rewrites no sleep, no
deadline, no wake and no register.

Two places turn a thread into a running one, and both read the flag under
the same state lock before they store Running:

- `claim`, where every CPU,
  whatever path chose the process, makes a Ready process Running. A flagged
  process is refused ([`src/process/scheduler/selection/claim.rs:28-35`](../../src/process/scheduler/selection/claim.rs#L28-L35 "claim")).
- `run_on`, where a
  preempted thread with nothing else to run carries on. A flagged thread is
  refused ([`src/process/scheduler/preemption/hand_off.rs:44-56`](../../src/process/scheduler/preemption/hand_off.rs#L44-L56 "run_on")), and its CPU waits in `wait_out_stop`: it runs
  whatever else is picked and halts between picks until a continue lets
  `claim` hand the thread back ([`src/process/scheduler/preemption/yield_body/stopped.rs:34-52`](../../src/process/scheduler/preemption/yield_body/stopped.rs#L34-L52 "wait_out_stop")).

So a claim either happens before the flag is set, and the stop waits for
that thread to leave its CPU, or it sees the flag. There is no third case.

The run queue is not touched. It refuses a duplicate pid ([`src/process/scheduler/dispatch/run_queue.rs:54-66`](../../src/process/scheduler/dispatch/run_queue.rs#L54-L66 "insert")) and drops a pid when it sleeps, exits or fails to start
([`src/process/scheduler/dispatch/sleep_enter.rs:66`](../../src/process/scheduler/dispatch/sleep_enter.rs#L66 "remove_from_run_queue"), [`src/process/exit/teardown.rs:96`](../../src/process/exit/teardown.rs#L96 "remove_from_run_queue"), [`src/kernel_core/process_spawn/capsule_spawn/runner/install/settle.rs:65`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/settle.rs#L65 "remove_from_run_queue")). A wake that
arrives while a thread is stopped queues it as any wake does; the thread
stays queued and unclaimed until it is continued, so the wake is held, not
lost ([`src/process/job/flag.rs:34-37`](../../src/process/job/flag.rs#L34-L37 "clear_stopped")).

## Stopping a group

`stop_group(caller, tgid)` stops every thread in
the thread group of the target ([`src/process/job/stop.rs:51-81`](../../src/process/job/stop.rs#L51-L81 "stop_group")):

1. Each round walks the group from a fresh read of the process table,
   flags each member not yet flagged, and sends the reschedule interrupt to
   every CPU still running a member, so it switches at its next preemption
   point ([`src/process/job/stop.rs:56-64`](../../src/process/job/stop.rs#L56-L64 "for_each_in_group"), [`src/process/job/stop.rs:86-93`](../../src/process/job/stop.rs#L86-L93 "nudge")).
2. The round ends the stop when it flags no new member and finds none
   Running ([`src/process/job/stop.rs:65-67`](../../src/process/job/stop.rs#L65-L67 "running")). Running is the state, not a CPU record of what it last ran: a
   CPU waiting out a stop holds the stack of the thread but runs none of its
   code.
3. A member that is not running creates no thread, so once every flagged
   member is off its CPU, a round that flags nobody new is the last. That is
   what catches a thread created mid-stop by a member not yet flagged ([`src/process/job/stop.rs:46-49`](../../src/process/job/stop.rs#L46-L49 "Walking")).
4. Between rounds the caller sleeps `CHECK_SLICE_MS`, 2 ms, and yields ([`src/process/job/stop.rs:31`](../../src/process/job/stop.rs#L31 "CHECK_SLICE_MS"), [`src/process/job/stop.rs:77-79`](../../src/process/job/stop.rs#L77-L79 "CHECK_SLICE_MS")). It
   never spins and never waits with interrupts off; when caller and target
   share a CPU, that sleep is what lets the target be switched out ([`src/process/job/stop.rs:29-30`](../../src/process/job/stop.rs#L29-L30 "target")).

A thread created by a flagged thread is born stopped: `spawn_thread_in`
and `spawn_thread_parked` copy the flag of the creator under its own
state lock before the new thread enters the table
([`src/process/core/table/thread_spawn.rs:85-86`](../../src/process/core/table/thread_spawn.rs#L85-L86 "_creator")).

The wait has an end. A long stretch of kernel code that cannot be preempted
holds back the preemption point of a member, and a reschedule interrupt can be
lost, so after `JOB_STOP_WAIT_MS`, 100 ms, `stop_group` returns
`StopRefused` ([`src/process/job/stop.rs:27`](../../src/process/job/stop.rs#L27 "JOB_STOP_WAIT_MS"), [`src/process/job/stop.rs:74-75`](../../src/process/job/stop.rs#L74-L75 "deadline")) and the call answers `ERRNO_AGAIN` ([`src/syscall/microkernel/job.rs:46`](../../src/syscall/microkernel/job.rs#L46 "ERRNO_AGAIN")). Every member stays
flagged and none is claimed again; the last ones leave at their next
switch, and asking again finishes the wait ([`src/process/job/stop.rs:33-37`](../../src/process/job/stop.rs#L33-L37 "JOB_STOP_WAIT_MS")).
