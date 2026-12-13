# ADR 0006, plan: the start rule at every call site

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 2, trust path.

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
where `P` is the pid the rule was asked about. Every call is made before
any hold or copy.

**`sys_proc_spawn`, every form.** Once `tool_form` is read
([`mod.rs:75`](../src/syscall/microkernel/proc_spawn/mod.rs#L75 "tool_form"))
and its `None` arm has answered EINVAL
([`mod.rs:77`](../src/syscall/microkernel/proc_spawn/mod.rs#L77 "ERRNO_INVAL")),
one call of `admits` takes the form the request names: the tool form for
`Some(true)`; for `Some(false)`, the release, copy, local or signed form,
by the same tests of the lengths the branches use
([`mod.rs:91`](../src/syscall/microkernel/proc_spawn/mod.rs#L91 "cert_len")).
The call comes before the `Some(true)` refusal
([`mod.rs:78`](../src/syscall/microkernel/proc_spawn/mod.rs#L78 "refused"))
and before the hold
([`mod.rs:83`](../src/syscall/microkernel/proc_spawn/mod.rs#L83 "hold")),
so it binds every form, not the tool form alone. An admitted tool form
still answers through `tool::refused` until unit 8.

**`MkCapsuleLoad`, the caller and the attributed parent.** The caller is
tested in `starts_children`
([`handle.rs:88`](../src/syscall/microkernel/capsule_load/handle.rs#L88 "starts_children")).
The load is attributed to the parent the installer names
([`load_by_name.rs:62`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L62 "capsule_load")),
and today nothing reads the root or the mark of that parent: the bound
checks its caps alone
([`bound.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L69 "on_behalf_of")).
So the attestation of the parent
([`handle.rs:66`](../src/syscall/microkernel/capsule_load/handle.rs#L66 "resolve_on_behalf_of"))
moves to just after the request is read
([`handle.rs:46`](../src/syscall/microkernel/capsule_load/handle.rs#L46 "read_user_value")),
before the hold
([`handle.rs:49`](../src/syscall/microkernel/capsule_load/handle.rs#L49 "hold")),
and `admits` is asked about the parent the load is attributed to: the
attested pid, else the caller. A rooted parent, a tool or a local build,
gets EPERM, whoever calls. [`attest`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L49 "attest")
reads only the request and the queue of the caller, so moving it reads
no image. Every load whose attributed parent is rooted is refused here;
`holds` (unit 3) applies to every load that makes a `ToolStart`, and only
unit 9 would make one.

**`sys_tool_run`**, beside its local check
([`tool_run.rs:44`](../src/syscall/microkernel/tool_run.rs#L44 "current_is_local_build")).

- Files: `start_rule.rs` (new), `src/security/local_build/mod.rs`,
  `proc_spawn/mod.rs`, `proc_spawn/start_form.rs` (new: the form a
  request names, so `mod.rs` stays at most 125 lines),
  `capsule_load/handle.rs`, `tool_run.rs`, the proofs.
- Tests that fail on main, each in `userland/kernel_proofs/src/process/local_build/`:
  - `start_rule_tests.rs` (Kani over `file_root` in its three shapes and
    every form: the tool form is EPERM to every subject; a rooted subject,
    or a rooted parent of `MkCapsuleLoad`, is EPERM in every form; an
    unrooted one in any other form is admitted);
  - `start_glue_tests.rs` (one `admits` in `mod.rs`, after the `None`
    arm and before both the `Some(true)` arm and `hold`; in
    `starts_children`; in `handle.rs` on the attributed parent before the
    first `hold`; in `sys_tool_run`; where the subject is the caller, the
    pid passed is `current_process_id`, the process, never `current_pid`,
    the thread (condition 1 of the
    [conditions](0006-clang-lld-image-bound-plan-conditions.md));
  - `form_word_tests.rs`, already on main, gains the glue the start page
    asks of it: on `mod.rs`, the mask of the routes, then `admits`, before
    `hold`;
  - `start_form_tests.rs`: the form named for each shape of the lengths
    equals the branch `mod.rs` takes for it.
- Reverts caught: the rooted column read as not rooted for `None`; the
  tool form admitted to a rooted subject; `admits` moved after
  `hold`; `admits` inside the `Some(true)` arm alone; the call dropped
  from `starts_children`; the attributed parent left untested, so a
  rooted sender of `load_by_name` gets a load; the attestation left after
  the copies; `admits` asked about `current_pid` in place of
  `current_process_id`.
- Review: does any form reach `read_blob` before `admits`; is a thread of
  a tool held as its process is; can a load be attributed to a pid other
  than the one `admits` was asked about.
