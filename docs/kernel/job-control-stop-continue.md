# Job control: continuing, parent exit, teardown and proofs

This page covers how a stopped group continues, what happens when the parent ends, teardown, and the proofs.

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
