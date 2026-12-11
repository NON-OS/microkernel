# Job control: stopping and continuing a child

A shell stops the program in the foreground on Ctrl-Z, continues it in the
foreground on `fg` and in the background on `bg`. The kernel gives it one
call for that, `MkJob`, which stops or continues one of the
child processes of the caller itself, every thread of it. The arguments of the call, answers and
authority are on [the call](job-control-stop-call.md); this page says how a
stop works and what holds it.

Children running under the [Linux personality](../overview/glossary-linux-personality.md#linux-personality)
are not stopped this way: their supervisor delivers SIGTSTP and SIGCONT
inside the personality, and `MkJob` refuses a foreign guest thread.

The shell line editor reports Ctrl-Z as `Event::Suspend`
(`userland/nonos_shell/src/edit/editor.rs`); the terminal does not yet act
on it (`userland/nonos_shell/src/term.rs`).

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

## Continuing a group

`continue_group(tgid)` (`src/process/job/cont.rs`) clears the flag on every
member. A member asleep or blocked stays so and runs when its own wake
comes, so no wait ends early. A Ready member is already queued and needs
only a CPU: if a CPU still holds it in `wait_out_stop`, that CPU alone may
claim it and is sent the reschedule interrupt; otherwise one idle CPU is
woken.

## When the parent ends

A child whose parent has ended is handed to pid 1 (`reparent_orphans`,
`src/process/core/init.rs`), which has no shell to continue it with. A
stopped child is continued as it is handed over
(`continue_stopped_orphan`) and runs on as any other orphan does.

## Teardown

Ending a stopped process (`MkKill`) does not depend on the flag. Teardown
ends a process that is not running, and a stopped one is not; the flag
holds nothing to release. A stopped process stays killable in every state.

## Proofs

- **The model** (`formal/Formal/Cap/Job.lean`), over the scheduler with the
  flag added:
  - `never_starts_stopped`: no step makes a stopped thread run;
  - `queued_at_most_once`: a thread is on the run queue at most once;
  - `ready_queued`: a Ready thread is queued, stopped or not, so a continue
    loses no wake;
  - `flag_change_keeps_state`: stop and continue change the flag and
    nothing else, no scheduling, capability or IPC state;
  - `job_authorized`: only the parent of a thread changes its flag, and only for
    a native thread outside the group of the parent itself;
  - `base_reachable`: every state the job steps reach is a reachable state
    of the base model, so its capability theorems still hold.
- **The decision, extracted** (`verification/extraction`, module
  `ModSyscallMicrokernelJobDecide`): `JobDecideRefinement.lean` proves
  `authorize_eq`, that `authorize` is the table on every input;
  `authorize_stop_continue`, that only the parent of the target is ever told to
  stop or continue it; `authorize_not_child`, one answer for every pid that
  is not the child of the caller; and `decode_spec`.
- **Host tests** (`userland/kernel_proofs/src/job_control`): the decision
  table case by case, and the kernel source read for its order: `claim` and
  `run_on` read the flag under the state lock before they store Running,
  and a new thread carries the flag of its creator before it enters the table.
- **On a booted image** (`userland/capsule_spawn_proof/src/job_stop.rs`): a
  child counting as fast as it can on its stdout falls silent after a stop
  and counts again after a continue, on more than one CPU, so the stop
  reaches a child running on another CPU.
