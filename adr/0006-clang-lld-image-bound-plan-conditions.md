# ADR 0006, plan: the conditions of its acceptance

**Status:** accepted with conditions, 2026-12-13, after the security review
of the second revision of this [plan](0006-clang-lld-image-bound-plan.md).
The review found no way to raise a privilege and no blocker in the
confinement design. Each condition below must be met in the plan pages
before the unit it names lands, and its unit lands only with the tests
and reverts it names.

| # | Before | Condition |
|---|---|---|
| 1 | unit 1 | State how a thread gets `LocalHold.sign_holder`: either `inherit` copies every field save `sign_holder`, with the start_glue test and its revert amended, or an explicit mechanism is named (a shared `LocalHold`, or a crate-private `HeldSign::for_thread`) with the holder tests amended to match. Pin `tool_parent::holds`, `admits` and `check` to `current_process_id`, the process and not the thread, with a glue test and a revert for each. |
| 2 | unit 7 | Say what happens to `resume`: drop it, the steps then run as `cc-test N` and `rustc-test N`, or keep the place file where a later run can reopen it and name that place. Add `userland/nonos_rustc/test/rustc-test.steps` and the `resume` paths of both runners to the files of unit 7, a test that fails on main, and a GUEST JOB of unit 8 that agrees. |
| 3 | unit 7 | Name who reclaims the run directories `<tree>/<boot>.<n>` once the tool exits, since the vfs store is held in memory and shared by every capsule, and add a test that a finished run leaves no file. |
| 4 | unit 2 | The `AttestedParent` given to `admits` is the one passed to the spawn: attest again after the copies and require the same pid, or run `admits` again, with a glue test. |
| 5 | unit 4a | Answer the review question of A6 in the page: a check, in `check_tool_terminal.py` or beside `scripts/check_copy_only_features.py`, that no handed line names a service of `TOOL_TREES`, covering the `RUNS_BARE` and `TOOL_APPS` tiles, `linux_command`, store_start and apps.list. |
| 6 | unit 3 | `SpawnError::ToolNamespace` reaches `MkToolRun` as EACCES under the present map. Map it explicitly in `spawn_errno` of linux_terminal.rs, add that file to unit 3, and assert the errno in a test. |
| 7 | unit 8 | One kernel copy, measured and mapped from the same buffer, with no second `read_blob` of the image, is a glue clause of `tool_form_tests.rs`. The amendment list of unit 9 cites the rule of [ADR 0004](0004-spawn-image-staged-in-frames.md): copy, measure, check and map, all from one copy. |
| 8 | any unit | The [amendments](0006-clang-lld-image-bound-plan-amend.md) table gains two rows: constructor visibility `pub(in crate::userspace)` in place of the module of the spawn call, and the mask clearing LocalSign for a tool the kernel starts. |
| 9 | unit 6 | Unit 6 edits `test_cc_test_unregistered.py`, which unit 5 creates, so unit 6 needs unit 5 in the order table. |

## Minor findings carried

The review also carries these, each to be answered in the unit named:

- the handed line routes of condition 5 cannot start a tool today; the
  check keeps a later tile or a wider `run:` form from doing so;
- moving `attest` before the copies widens the time between the check and
  the use of the attributed pid; condition 4 closes it;
- unit 9 stays not ready, and waits on its amendment, on a review of that
  amendment, and on ADR 0004 C0 to C4.

## Open

Nothing on these pages is built or booted. A unit that claims a condition
met cites the page and line that meets it in its commit message.

Condition 1 is met on the
[mark](0006-clang-lld-image-bound-plan-mark.md) page (a thread gets every
field save `sign_holder`; the process, not the thread), with its tests on
the [rule](0006-clang-lld-image-bound-plan-rule.md),
[run](0006-clang-lld-image-bound-plan-run.md) and
[hold](0006-clang-lld-image-bound-plan-hold.md) pages. Condition 8 is met
by rows A8 and A9 of the
[amendments](0006-clang-lld-image-bound-plan-amend.md), and condition 9 by
the order table of the [plan](0006-clang-lld-image-bound-plan.md).

Condition 4 is met on the
[rule](0006-clang-lld-image-bound-plan-rule.md) page, lines 68 to 81: the
parent is attested again after the copies, the same pid is required, and
`admits` is asked again of the parent passed to the spawn. Its glue test is
named on lines 99 to 101 and its four reverts on lines 115 to 118.

Condition 6 is met on the [run](0006-clang-lld-image-bound-plan-run.md)
page, lines 67 to 71: `SpawnError::ToolNamespace` is mapped to EPERM in
`spawn_errno` of `linux_terminal.rs`, which joins the files of unit 3 on
lines 134 and 135. The test that asserts the errno is named on lines 159
and 160, and its revert, the error left to EACCES, on line 173.

Condition 5 is met on the [hold](0006-clang-lld-image-bound-plan-hold.md)
page, lines 72 to 102: no line handed to a Terminal names a tool of
`TOOL_TREES`, by the `TOOL_APPS` and `RUNS_BARE` tiles, `linux_command`,
the store start or `apps.list`, and `tool_terminal_lines.py`, run by
`check_tool_terminal.py`, keeps it so, each writer of a handed line pinned
to its file; its self-test plants each route. The files join unit 4a on
lines 59 to 61 of the [pin](0006-clang-lld-image-bound-plan-hold-pin.md)
page, and the revert of each route on its lines 111 and 112.

Row A9 of condition 8 is built by unit 4b: a tool the kernel starts loses
LocalSign and ProcessSpawn from all three install words
([`sign_mask.rs:46`](../src/security/local_build/sign_mask.rs#L46 "cleared"),
[`sign_mask.rs:82`](../src/security/local_build/sign_mask.rs#L82 "words")),
and a tool a caller starts keeps both on a development kernel; the
[mask](0006-clang-lld-image-bound-plan-mask.md) page says how. On a kernel
without nonos-dev-attest every process of a tool namespace loses both
([release mask](0006-clang-lld-image-bound-plan-release-mask.md)).
