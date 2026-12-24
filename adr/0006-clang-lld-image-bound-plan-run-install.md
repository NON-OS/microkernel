# ADR 0006, plan: what install writes, and the tests of unit 3

Part of
[the tool mark, the self-test and the root of a run](0006-clang-lld-image-bound-plan-run.md),
unit 3 of the plan of ADR 0006: what install writes, the bounds on the root
and the children of a tool, the files, the tests, the reverts and what
changes. Built is not booted: every answer on this page is a host test or a
prediction.

**What install writes.** A new
[`tool_finish.rs`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L43 "mark")
writes, from `params.start`, the root `<tree>/<boot>.<n>`
([`run_root`](../src/security/local_build/tool_trees.rs#L107 "run_root")),
`tool` and `started_by`, after the gate record
([`install.rs:129`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L129 "record"))
and before the pid is queued ([`install.rs:136`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L136 "add_to_run_queue")).
The boot word is drawn once a boot, at its first tool start
([`tool_finish.rs:35`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L35 "BOOT")),
and `n` is an atomic count ([`tool_finish.rs:37`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L37 "RUNS")).
`install.rs` was 142 lines and stays 142: the comment above the mark,
whose text this unit changes, takes the shorter block form, one line less,
for the one line of the mark. The tool is not marked a local
build: its peers are its signed `vfs_pool` (unit 1).

- [`narrow_root`](../src/security/local_build/rules_path.rs#L71 "narrow_root")
  refuses, EINVAL, a root in a tool tree to a caller not rooted in it
  ([`rules_path.rs:77`](../src/security/local_build/rules_path.rs#L77 "tool_trees")),
  the trees passed by the local and release forms
  ([`local_child.rs:86`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L86 "trees")).
- [`TOOL_CHILDREN`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L25 "TOOL_CHILDREN") = 4 beside
  [`MAX_LIVE_CHILDREN`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN");
  [`refused`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L68 "refused")
  takes whether the parent is a tool. [`check`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L40 "check")
  reads `tool` of the same pid it counts ([`child_limits.rs:43`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L43 "tool(parent)")),
  the attributed parent each caller passes: the process of the caller for the signed form
  ([`child.rs:43`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L43 "child_limits")),
  the attested parent for the copy, local and release forms
  ([`copy_child.rs:50`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L50 "child_limits"),
  [`local_child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L45 "child_limits"),
  [`release_child.rs:50`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L50 "child_limits")).
  A fifth live child of a tool is EAGAIN. A load counts no child; unit 2
  refuses a load attributed to a rooted parent first.
- Files: `pcb_hold.rs`, `tool_mark.rs` and the exports of `process`,
  `tool_trees.rs`, `start_rule.rs`, `start_check.rs`, `runner/start.rs`
  (new), `runner/verified.rs`, `preflight.rs`, `preflighted.rs`,
  `spawn_error.rs` and the three matches named on the
  [design](0006-clang-lld-image-bound-plan-run-design.md) page, `linux_terminal.rs`
  (condition 6), `runner/install/params.rs`, `install.rs`, `tool_finish.rs`
  (new), `tool_capsules/spec.rs` (120 lines, now 122, so it is not split),
  `run.rs`, `from_vfs/load/tool_parent.rs` (new) and the mod roots,
  `rules_path.rs`, `local_child.rs`, `child_bounds.rs`, `child_limits.rs`,
  and the line of `proc_spawn/tool.rs`, which a tool the rule admits now
  reaches.
- Tests that fail on main, in `kernel_proofs/src/process/local_build/`:
  - `tool_mark_tests.rs`: `tool` false and `started_by` `None` for a
    missing or ended record; `start_rule_tests.rs`, and its Kani
    harnesses in `userland/kernel_proofs/src/security/local_build/harness.rs`,
    over the tool column: only a live rooted tool started by a caller
    with both bits;
  - `tool_root_tests.rs`: `narrow_root`; the run root has the shape and
    two runs never share one;
  - `tool_parent_tests.rs`: a SpawnWindow parent with neither bit, and
    one with one bit, are refused; `holds` before the entry and the spawn
    in `run_named`, asked of `current_process_id`, never `current_pid`
    (condition 1);
  - `start_glue_tests.rs`, its thread part: `inherit` copies `tool` and
    `started_by`. As it is near its bound, `start_glue_tool_tests.rs`:
    `tool` and `started_by` written only in `tool_finish.rs`, before the
    queue; `StartedBy::Kernel` named only in `run_embedded_for_kernel`,
    under its feature; and `start_glue_tree_tests.rs`: `Preflighted.tree`
    compared after `preflight`, before `install`; `agrees` refuses a
    `ToolStart` with no tree or another tree; `spawn_errno` maps
    `ToolNamespace` to `ERRNO_PERM`, -1 (condition 6);
  - `kernel_proofs/src/spawn_bounds/tool_tests.rs`, beside `tests.rs`
    (118 lines on main, 117 now, as rustfmt keeps one blank line after
    its licence header): refused at 4 live children for a tool and at 64 for any
    other; `check` reads `tool` of the pid it counts, taken from
    `current_process_id` in the signed form (condition 1).
- Reverts caught: `inherit` leaving `tool` out; a kernel start admitted;
  the LocalSign test dropped; the mark written after `add_to_run_queue`;
  Kernel written as Caller on the self-test path, or passed by
  `run_named`; `holds` as `missing() == 0`; `narrow_root` without the tree
  clause; the namespace check removed, or keyed on the service name;
  `TOOL_CHILDREN` read as `MAX_LIVE_CHILDREN`; `tool` read of the current
  pid in `check`; `current_pid` passed to `holds` or to the signed `check`;
  `ToolNamespace` left to EACCES.
- What changes: `MkToolRun` of a name of a tool tree is EPERM to a caller
  without both bits, on every build, where it started the tool on a
  development image or was ENOENT on a release one. A run of cc-test or
  rustc-test started so is rooted at its run, which nothing makes until
  units 6 and 7, so vfs holds it to a directory that does not exist: the
  steps of `cc-test.steps` fail on a development image until then. No
  release image carries either tool.
- Review: the boot word as the only source of run names; the tool marked
  but not `local_build` (T2); a `ToolStart` made without `holds` but by
  the self-test; SpawnWindow lending either bit elsewhere.
