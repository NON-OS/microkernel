# ADR 0004: the third security review, its findings and the conditions

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review.

Since this review, the pending-reply code it read was rewritten around
the `served` token of each queue ([`served.rs:31`](../src/syscall/microkernel/ipc/pending_reply/served.rs#L31 "dequeued")):
`last_served`, `record_served`, `SERVED_SLOTS` and `resolve_on_behalf_of`
are gone, and a cite to them names the file and line as reviewed, with no
link. The comment of `attest` now says pids wrap.

The third security review accepted the revision with conditions. It found
no critical or major fault and three minor ones, and recorded one defect
of wording. Every condition of the first two reviews is met in design
with a named test; nothing is built. Each finding was checked again
against the code on main, by file and line; all hold. A stale comment it
noted is recorded below as a finding the implementation fixes.
Implementation lands one condition set at a time, each with its tests.

## Findings

**M1, minor: the binding of rule 4 can be overwritten.** Holds.
`LAST_SERVED` has 1 024 slots indexed by pid modulo 1 024
(`state.rs:45` as reviewed,
`state.rs:49` as reviewed),
every receive of every thread writes it under its own pid before any check
([`recv_take.rs:30`](../src/syscall/microkernel/ipc/recv_take.rs#L30 "mark_served"),
[`recv_from_drain.rs:38`](../src/syscall/microkernel/ipc/recv_from_drain.rs#L38 "mark_served"),
`mark.rs:31` as reviewed),
and thread pids come from one counter
([`pid_alloc.rs:28`](../src/process/core/table/pid_alloc.rs#L28 "choose_pid")).
A thread whose pid is that of the installer modulo 1 024, receiving
messages of correlation 0, writes 0 into the slot of the installer, so
rule 4 refuses every staged load: a denial of service. Tokens come from
one counter
([`token.rs:31`](../src/syscall/microkernel/ipc/call/token.rs#L31 "next_call_token")),
so the binding cannot be made to pass wrongly. Today the same write drops
installer replies: the redirect reads the slot
(`pop.rs:33` as reviewed)
and the installer answers every request by it
([`runner.rs:48`](../userland/capsule_installer/src/server/runner.rs#L48 "KERNEL_REPLY_ENDPOINT")).
Response: a field `served` beside the queue of the exact pid of each
server replaces `LAST_SERVED`; every dequeue writes it, 0 for a kernel
sender, in one hold of `PENDING`; rule 4, `pop` and `take_for_reply`
read it, and `pop` sets it to 0 (installer page, C1).

**M2, minor: the parent can die between the attestation and the link.**
Holds. Today `attest` runs after the copies, just before the load
(`handle.rs:66` as reviewed);
the revision moves it ahead of up to 4 096 yielding stage units. The
bound reads `caps::bits`, which answers for any record still in the table
([`calls.rs:29`](../src/process/caps/calls.rs#L29 "bits")).
`create_flagged` takes the override with no check that it is live
([`create.rs:80`](../src/process/core/table/create.rs#L80 "parent_override")),
labels the child from the workbench of the parent
([`create.rs:91`](../src/process/core/table/create.rs#L91 "workbench_of")),
and finalize reparents only the children present then
([`finalize.rs:59`](../src/process/exit/finalize.rs#L59 "reparent_orphans")).
The parent is the stamped sender
([`load_by_name.rs:82`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L82 "sender.pid")),
which a sibling holding IPC can end
([`src/syscall/microkernel/kill.rs:44`](../src/syscall/microkernel/kill.rs#L44 "is_parent")).
A child can then be linked to a pid no longer in the table, never
reparented and unlabelled. Response: step 11 attests again, and
`create_flagged` checks the parent in the hold that adds the child
(checks page, C2).

**M3, minor: the 48 microsecond bound assumed a fair lock.** Holds:
`ALLOCATOR` is a `spin::Mutex`
([`api.rs:26`](../src/memory/phys/allocator/api.rs#L26 "ALLOCATOR")). A
searcher that takes the lock again after a stretch can win over a page
fault waiting on another CPU, up to its window of eight stretches.
Response: the bound is restated as 8 x 16 = 128 microseconds per
searching class, and the benchmark asserts it (alloc page, C3).

**Wording defect: who fills the installer queue.** Holds. The share per
caller is keyed by the thread pid
([`sys_ipc_call.rs:54`](../src/syscall/microkernel/ipc/call/sys_ipc_call.rs#L54 "push"),
[`src/syscall/microkernel/ipc/pending_reply/push.rs:48`](../src/syscall/microkernel/ipc/pending_reply/push.rs#L48 "mine")),
so one application holding IPC alone, with eight threads, fills the 64
places; no child and no ProcessSpawn are needed. Response: the installer
page says so. Not a condition.

**A stale comment: pids never recycle.** Holds. The comment of `attest`
says pids never recycle
(`attested_parent.rs:36` as reviewed),
while `choose_pid` wraps past `u32::MAX - 1` to 1
([`pid_alloc.rs:30`](../src/process/core/table/pid_alloc.rs#L30 "next")).
So a live `raw` can be a pid given again to another process. Response:
the implementation of C2 rewrites the comment to say pids wrap and that
the stamp and the owed reply of rule 4, not the pid, bind the parent.
Test: `parent_class_tests.rs`, a pid handed out again after the stamp is
EPERM.

## Implementation conditions

Each holds before the change it proves lands; files are under
`userland/` unless they are kernel files under `src/`.

| Cond. | What holds | Test |
|---|---|---|
| C0 | every test of the tests and third review pages is kept and passes before landing; the booted SMP kill tests run before any later record | the files those pages name |
| C1 (M1) | `served`, beside the queue of the exact server pid in `PENDING`, replaces `LAST_SERVED` and `record_served`: written on every dequeue in one hold, 0 for a kernel sender; rule 4 binds an entry of the parent, served, not taken, not given up, whose token is `served`; `pop` and `take_for_reply` pair by it; `pop` sets it to 0. As built: [`served.rs:67`](../src/syscall/microkernel/ipc/pending_reply/served.rs#L67 "served_call"), the stamp at [`attested_parent.rs:61`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L61 "binds"); the owed call and the stamp only with `nonos-staged-load`. | `kernel_proofs/src/stage_books/parent_class_tests.rs`: (a) a receive by pid installer + 1 024 between the dequeue of the broker and its load leaves the load admitted; (b) a parent with no served entry, or a given-up one, is EPERM; (c) a kernel-sender dequeue after it sets `served` to 0 and the load is EPERM. `kernel_proofs/src/ipc_reply_token/redirect_tests.rs`: under the same alias receive the reply of the server is still paired; `pop` sets `served` to 0. Booted `capsule_attack/src/served_alias.rs`: a thread with tid equal to the installer pid modulo 1 024 receives in a loop for 30 s; shell launches through the installer succeed, no EPERM, no lost reply. Not yet run; as built, loads by name beside the alias ([tests](0004-spawn-image-staged-in-frames-tests-booted.md) page). |
| C2 (M2) | step 11 runs `attest` again with the rule 4 checks: live and not torn down, started no later than the stamp, entry not given up; `create_flagged` refuses an override whose parent is not live, in the hold of the process table that adds the child. As built: [`over_run.rs:75`](../src/syscall/microkernel/capsule_load/staged/over_run.rs#L75 "parent::after_copies") and [`access.rs:38`](../src/process/core/table/access.rs#L38 "add_under"), both behind `nonos-staged-load`, the refusal EPERM. | `capsule_spawn_proof/src/stage_parent_death.rs`: a sibling kills the sender thread at each stage unit yield and just before step 12, 100 rounds on an SMP guest; every round is EPERM or a child whose parent is live or init; no child with a missing parent; none unlabelled when the sender was a workbench member. Not yet run; as built, without the workbench half, and on the host `parent_class_tests.rs` and `wiring_tests.rs` ([tests](0004-spawn-image-staged-in-frames-tests-booted.md) page). |
| C3 (M3) | the wait of a page fault is bounded at 8 x 16 = 128 microseconds per searching class, the window between two yields of the searcher | kernel `sys/bench/suite/stage_masked.rs`: the page fault lock wait with one searcher holding the gate, asserted at most 128 microseconds. Not yet run; as built, the boot benchmark times it once the other CPUs run: a second CPU takes the lock of the allocator as a fault does while the boot CPU searches through `timed.rs`, and says `uncalibrated` for a search of fewer than 8 holds, a guest under 8 GiB ([`stage_fault_wait.rs:91`](../src/sys/bench/suite/stage_fault_wait.rs#L91 "pub(super) fn run"), [tests](0004-spawn-image-staged-in-frames-tests-booted.md) page). |
| C4 (round 2, condition 4, first release) | a parent that dies mid-stage leaves nothing charged past its bound | booted `capsule_attack/src/stage_parent_kill.rs`: an application loops `OP_LOAD_BY_NAME` of 16 MiB and kills its own sending thread mid-stage for 60 s; its account never holds more than 2 open entries, `Live` and `Dying` together; the `[STAGE] idle` line returns to entries=0 and the earlier free count; a shell launch alongside completes. `stage_selfkill.rs` stays the test of the later record. Not yet run; as built, the shell launch is an asker of the installer ([tests](0004-spawn-image-staged-in-frames-tests-booted.md) page). |

## Residual risks accepted

The review accepts as stated and bounded: the leak of today on the paths
left unchanged, 64 queue places with 8 per caller, ordinary allocations
that ignore promises, and the installer trusted under SpawnBroker.
