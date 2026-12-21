# Job control: continuing, parent exit, teardown and proofs

How a stopped group continues, what happens when the parent ends, teardown, and the proofs.

## Continuing a group

`continue_group(tgid)` clears the flag on every
member ([`src/process/job/cont.rs:32-53`](../../src/process/job/cont.rs#L32-L53 "continue_group")). A member asleep or blocked stays so and runs when its own wake
comes, so no wait ends early. A Ready member is already queued and needs
only a CPU: if a CPU still holds it in `wait_out_stop`, that CPU alone may
claim it and is sent the reschedule interrupt; otherwise one idle CPU is
woken ([`src/process/job/cont.rs:43-51`](../../src/process/job/cont.rs#L43-L51 "cpu_holding")).

## When the parent ends

A child whose parent has ended is handed to pid 1 ([`src/process/core/init.rs:39`](../../src/process/core/init.rs#L39 "reparent_orphans")), which has no shell to continue it with. A
stopped child is continued as it is handed over
([`src/process/core/init.rs:46`](../../src/process/core/init.rs#L46 "continue_stopped_orphan"), [`src/process/job/cont.rs:60-64`](../../src/process/job/cont.rs#L60-L64 "continue_stopped_orphan")) and runs on as any other orphan does.

## Teardown

Ending a stopped process (`MkKill`) does not depend on the flag: teardown
does not read it, and the flag holds nothing to release ([`src/process/exit/teardown.rs:27`](../../src/process/exit/teardown.rs#L27 "teardown")). A CPU waiting out the stop of a process that is
killed parks it as it parks any exiting process ([`src/process/scheduler/preemption/yield_body/stopped.rs:37`](../../src/process/scheduler/preemption/yield_body/stopped.rs#L37 "park_dead")).

## Proofs

- **The model** (`formal/Formal/Cap/Job.lean`), over the scheduler with the
  flag added:
  - `never_starts_stopped`: no step makes a stopped thread run ([`formal/Formal/Cap/Job.lean:214`](../../formal/Formal/Cap/Job.lean#L214 "never_starts_stopped"));
  - `queued_at_most_once`: a thread is on the run queue at most once ([`formal/Formal/Cap/Job.lean:248`](../../formal/Formal/Cap/Job.lean#L248 "queued_at_most_once"));
  - `ready_queued`: a Ready thread is queued, stopped or not, so a continue
    loses no wake ([`formal/Formal/Cap/Job.lean:254`](../../formal/Formal/Cap/Job.lean#L254 "ready_queued"));
  - `flag_change_keeps_state`: stop and continue change the flag and
    nothing else, no scheduling, capability or IPC state ([`formal/Formal/Cap/Job.lean:261`](../../formal/Formal/Cap/Job.lean#L261 "flag_change_keeps_state"));
  - `job_authorized`: only the parent of a thread changes its flag, and only for
    a native thread outside the group of the parent itself ([`formal/Formal/Cap/Job.lean:278`](../../formal/Formal/Cap/Job.lean#L278 "job_authorized"));
  - `base_reachable`: every state the job steps reach is a reachable state
    of the base model, so its capability theorems still hold ([`formal/Formal/Cap/Job.lean:194`](../../formal/Formal/Cap/Job.lean#L194 "base_reachable")).
- **The decision, extracted** (`verification/extraction`, module
  `ModSyscallMicrokernelJobDecide`): `JobDecideRefinement.lean` proves
  `authorize_eq`, that `authorize` is the table on every input ([`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:45`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L45 "authorize_eq"));
  `authorize_stop_continue`, that only the parent of the target is ever told to
  stop or continue it ([`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:55`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L55 "authorize_stop_continue")); `authorize_not_child`, one answer for every pid that
  is not the child of the caller ([`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:70`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L70 "authorize_not_child")); and `decode_spec` ([`verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean:90`](../../verification/extraction/lean/NonosExtraction/JobDecideRefinement.lean#L90 "decode_spec")).
- **Host tests** (`userland/kernel_proofs/src/job_control`): the decision
  table case by case ([`userland/kernel_proofs/src/job_control/mod.rs:18-22`](../../userland/kernel_proofs/src/job_control/mod.rs#L18-L22 "job_decide")), and the kernel source read for its order: `claim` and
  `run_on` read the flag under the state lock before they store Running,
  and a new thread carries the flag of its creator before it enters the table ([`userland/kernel_proofs/src/job_control/order_tests.rs:45-64`](../../userland/kernel_proofs/src/job_control/order_tests.rs#L45-L64 "claim_reads_the_stop_flag_under_the_state_lock_before_it_stores_running")).
- **On a booted image** (`userland/capsule_spawn_proof/src/job_stop.rs`): a
  child counting as fast as it can on its stdout falls silent after a stop
  and counts again after a continue, on more than one CPU, so the stop
  reaches a child running on another CPU ([`userland/capsule_spawn_proof/src/job_stop.rs:17-23`](../../userland/capsule_spawn_proof/src/job_stop.rs#L17-L23 "MkJob")).
