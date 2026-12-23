# ADR 0006, plan: the start rule at every call site

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
2, trust path, built in the files this page cites by line.

## Unit 2: the start rule

`start_rule::admits(form, rooted) -> Result<(), Deny>`, pure, in a new
`start_rule.rs` under `src/security/local_build/`, with the table of the
[routes](0006-clang-lld-image-bound-routes.md) page while no process is a
tool: a rooted subject gets EPERM in every form, and the tool form is
EPERM to every subject.

**The tool column (unit 3).** Unit 3 writes the tool mark, so it adds the
arguments `tool`, `started_by` and `caps`, read at each call site for the
pid the rule asks about, and the column of the tool form: only a live
rooted tool started by a caller and holding ProcessSpawn and LocalSign,
each tested by its bit, is admitted, as step 1 of the tool form on the
[start](0006-clang-lld-image-bound-start.md) page asks;
[`local_admit`](../src/security/local_build/rules_admit.rs#L64 "local_admit")
tests ProcessSpawn alone. No unit carries a field nothing writes. The
order and `caps` depart from the routes page (amendment A3 of the
[amend](0006-clang-lld-image-bound-plan-amend.md) page).

Each refusal is EPERM with one `[CAP-DENY] start: pid=P form=F` line,
where `P` is the pid the rule was asked about
([`start_check.rs:32`](../src/security/local_build/start_check.rs#L32 "check")).
A subject with no pid or no live record reads as rooted. Every call is
made before any hold or copy, save the second on the parent of a load
(condition 4, below).

**`sys_proc_spawn`, every form.** Once `tool_form` is read and its `None`
arm has answered EINVAL
([`call.rs:70`](../src/syscall/microkernel/proc_spawn/call.rs#L70 "ERRNO_INVAL")),
one call takes the form the request names
([`call.rs:72`](../src/syscall/microkernel/proc_spawn/call.rs#L72 "current_process_id")):
the tool form for `Some(true)`; for `Some(false)`, the release, copy, local
or signed form, by
[`start_form`](../src/syscall/microkernel/proc_spawn/start_form.rs#L25 "start_form"),
the same tests of the lengths, in the same order, as the branches
([`call.rs:86`](../src/syscall/microkernel/proc_spawn/call.rs#L86 "cert_len")).
The call comes before the tool arm
([`call.rs:74`](../src/syscall/microkernel/proc_spawn/call.rs#L74 "tool::start"))
and before the hold
([`call.rs:78`](../src/syscall/microkernel/proc_spawn/call.rs#L78 "hold")),
so it binds every form, not the tool form alone. An admitted tool form
answered through `tool::refused` until unit 8; this unit admits none.

**`MkCapsuleLoad`, the caller and the attributed parent.** The caller is
tested in `starts_children`, after its caps
([`handle.rs:102`](../src/syscall/microkernel/capsule_load/handle.rs#L102 "Form::Load")).
The load is attributed to the parent the installer names
([`load_by_name.rs:82`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L82 "capsule_load")),
and the bound checks the caps of that parent alone
([`bound.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L69 "on_behalf_of")).
So the parent is attested just after the request is read
([`handle.rs:60`](../src/syscall/microkernel/capsule_load/handle.rs#L60 "before_copies")),
before the hold
([`handle.rs:63`](../src/syscall/microkernel/capsule_load/handle.rs#L63 "hold")),
and `admits` is asked about the parent the load is attributed to: the
attested pid, else the process of the caller
([`parent.rs:63`](../src/syscall/microkernel/capsule_load/parent.rs#L63 "current_process_id")).
A rooted parent, a tool or a local build, gets EPERM, whoever calls.
[`attest`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L52 "attest")
reads only the request and the queue of the caller, so attesting first
reads no image.

**Condition 4: the parent asked about is the parent passed.** Attesting
before the copies widens the time between the check and the use of the
pid. So after the last copy the parent is attested again
([`handle.rs:83`](../src/syscall/microkernel/capsule_load/handle.rs#L83 "after_copies")):
[`after_copies`](../src/syscall/microkernel/capsule_load/parent.rs#L46 "after_copies")
attests it once more
([`parent.rs:50`](../src/syscall/microkernel/capsule_load/parent.rs#L50 "attest")),
refuses, EPERM with one `[CAP-DENY] load` line, a pid other than the one
admitted before, none for one or one for none
([`parent.rs:52`](../src/syscall/microkernel/capsule_load/parent.rs#L52 "was != now")),
and asks `admits` again of the parent it returns
([`parent.rs:57`](../src/syscall/microkernel/capsule_load/parent.rs#L57 "admit")).
That parent, and no other, is passed to the spawn
([`handle.rs:83`](../src/syscall/microkernel/capsule_load/handle.rs#L83 "on_behalf_of")).

**`sys_tool_run`**, beside its local check
([`tool_run.rs:62`](../src/syscall/microkernel/tool_run.rs#L62 "Form::ToolRun")).

- Files: `start_rule.rs`, `start_check.rs`, `proc_spawn/start_form.rs` and
  `capsule_load/parent.rs` (new), their mod roots, `proc_spawn/mod.rs`,
  `handle.rs`, `tool_run.rs`, the export of `rooted`, the proofs.
- Tests that fail on main, in `userland/kernel_proofs/src/process/local_build/`:
  - `start_rule_tests.rs`, and its Kani harnesses in
    `userland/kernel_proofs/src/security/local_build/harness.rs`, over
    `file_root` in its three shapes and every form: the tool form is EPERM
    to every subject; a rooted subject, or a rooted parent of
    `MkCapsuleLoad`, is EPERM in every form; an unrooted one in any other
    form is admitted;
  - `start_glue_call_tests.rs`, as `start_glue_tests.rs` is near its
    bound: one call in `mod.rs`, after the `None` arm and before both the
    tool refusal and `hold`; in `starts_children`; in `handle.rs` on the
    attributed parent before the first `hold`; for condition 4, the second
    attestation after the last copy, the same pid, `admits` again, and
    that parent passed to the spawn; in `sys_tool_run`; where the subject
    is the caller, the pid passed is `current_process_id`, the process,
    never `current_pid`, the thread (condition 1 of the
    [conditions](0006-clang-lld-image-bound-plan-conditions.md));
  - `form_word_tests.rs`, on main, gains the glue of the start page: on
    `mod.rs`, the mask of the routes, then `admits`, before `hold`;
  - `start_form_tests.rs`: the form named for each shape of the lengths
    equals the branch `mod.rs` takes for it, and is the form asked about.
- Reverts caught: the rooted column read as not rooted for `None`; the
  tool form admitted to a rooted subject; `admits` moved after
  `hold`; `admits` inside the tool arm alone; the call dropped
  from `starts_children`; the attributed parent left untested, so a
  rooted sender of `load_by_name` gets a load; the attestation left after
  the copies; `admits` asked about `current_pid` in place of
  `current_process_id`, at each of the four sites; for condition 4, the
  parent attested before the copies passed to the spawn, the second
  attestation dropped, the same pid not required, and `admits` not asked
  again.
- What changes: a rooted process is a local build
  ([`local_finish.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L59 "mark_local_build")),
  with neither ProcessSpawn nor SpawnBroker, refused these calls already;
  only a subject whose record has ended is refused where main went on.
- Review: does any form reach `read_blob` before `admits`; is a thread of
  a tool held as its process is; can a load be attributed to a pid other
  than the one `admits` was asked about.
