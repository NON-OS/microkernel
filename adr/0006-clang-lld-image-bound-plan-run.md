# ADR 0006, plan: the tool mark, the self-test and the root of a run

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
3, trust path, built in the files this page cites by line. Built is not
booted: every answer below is a host test or a prediction.

## Unit 3: the tool mark, the parent of a tool, the root of a run

**The tool mark.** [`LocalHold`](../src/process/core/pcb_hold.rs#L34 "LocalHold")
gains [`tool`](../src/process/core/pcb_hold.rs#L42 "tool") and
[`started_by`](../src/process/core/pcb_hold.rs#L45 "started_by")
([`StartedBy`](../src/security/local_build/start_rule.rs#L61 "StartedBy"),
Caller or Kernel), read by [`tool(pid)`](../src/process/core/tool_mark.rs#L53 "tool")
and [`started_by(pid)`](../src/process/core/tool_mark.rs#L58 "started_by")
in `tool_mark.rs`, false and `None` for a record not live;
[`inherit_from`](../src/process/core/pcb_hold.rs#L80 "inherit_from") copies
both. [`admits`](../src/security/local_build/start_rule.rs#L83 "admits")
gains its tool column (rule page), its arguments read of the pid asked
about ([`start_check.rs:34`](../src/security/local_build/start_check.rs#L34 "tool")),
and [`tree_of_name`](../src/security/local_build/tool_trees.rs#L61 "tree_of_name")
joins `tool_trees.rs`.

**How a start travels.** A new `runner/start.rs` holds
[`Start`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L31 "Start")
`{ tool: Option<ToolStart> }` and
[`ToolStart`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L38 "ToolStart")
`{ tree, started_by }`, `tree` an entry of `TOOL_TREES` (unit 1).
[`spawn_verified_start`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L66 "spawn_verified_start")
takes the arguments of
[`spawn_verified_as`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L45 "spawn_verified_as")
and a `Start`, by value; `spawn_verified_as` calls it with no tool
([`verified.rs:60`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L60 "tool: None")),
so its callers do not change: of the 163 calls of the verified spawn on
main, 161 stay as they are, and the two in `tool_capsules/spec.rs` become
one call of `spawn_verified_start`.
[`InstallParams`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs#L30 "InstallParams")
gains a field [`start`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs#L57 "start"),
built in one place ([`verified.rs:101`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L101 "InstallParams")).
Neither type is `Clone` or `Copy`. The start travels beside the spec,
which 154 files build (amendment A1).

**Who makes a `ToolStart`.**
[`spawn_with_args`](../src/userspace/tool_capsules/spec.rs#L100 "spawn_with_args")
takes a `StartedBy` and makes a `ToolStart` for an entry whose service
name has a `tree_of_name`, and for no other ([`spec.rs:118`](../src/userspace/tool_capsules/spec.rs#L118 "tree_of_name")).
[`run_named`](../src/userspace/tool_capsules/run.rs#L34 "run_named"), the
route of `MkToolRun`, calls `tool_parent::holds` of
`current_process_id` for such a name before it looks up the entry
([`run.rs:56`](../src/userspace/tool_capsules/run.rs#L56 "tool_parent::holds")),
so the answer does not depend on whether the image carries the tool,
then passes Caller ([`run.rs:61`](../src/userspace/tool_capsules/run.rs#L61 "StartedBy::Caller")).

**The name and the signed namespace agree.** A `ToolStart` is chosen by
service name, the peer rule and the mask by signed namespace. So
`preflight` sets `tree`, `tree_of` the verified namespace
([`preflight.rs:100`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L100 "tree_of(namespace)")),
in [`Preflighted`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L47 "tree"),
and `spawn_verified_start` refuses, before install, a `ToolStart` whose
tree is not that one, by the pure
[`agrees`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L45 "agrees")
([`verified.rs:92`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L92 "agrees")):
[`SpawnError::ToolNamespace`](../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L45 "ToolNamespace"),
with an arm beside `NoPeerList` in each exhaustive match
([`error_name.rs:36`](../src/userspace/init/instance_spawn/error_name.rs#L36 "ToolNamespace"),
[`error.rs:51`](../src/userspace/init/capsule_boot/error.rs#L51 "ToolNamespace"),
[`refusal.rs:36`](../src/userspace/tool_capsules/model_fetch/refusal.rs#L36 "ToolNamespace")).
To `MkToolRun` it is EPERM: the errno of a refused tool spawn falls to
EACCES for any error it does not name, so
[`spawn_errno`](../src/userspace/tool_capsules/linux_terminal.rs#L45 "ToolNamespace")
names it (condition 6 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md)).

**The self-test rule.** `StartedBy::Kernel` is named in one function:
[`run_embedded_for_kernel`](../src/userspace/tool_capsules/run.rs#L94 "run_embedded_for_kernel"),
compiled only under `nonos-tool-selftest` ([`run.rs:93`](../src/userspace/tool_capsules/run.rs#L93 "nonos-tool-selftest"))
and called only by the boot self-test of init ([`tool_selftest.rs:31`](../src/userspace/init/tool_selftest.rs#L31 "run_embedded_for_kernel")).
It has no caller, so it runs no `holds`; `admits` refuses every start to
a tool the kernel started, and the mask of unit 4b keeps LocalSign and
ProcessSpawn for a Caller start alone. The self-test starts no tool of a
tool tree until unit 7 adds one.

**The parent of a tool.** [`holds`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs#L32 "holds"),
in a new `tool_parent.rs` beside `from_vfs/load/bound.rs`, tests that the
parent itself holds LocalSign and ProcessSpawn, bit by bit
([`holds_both`](../src/security/local_build/start_rule.rs#L71 "holds_both")),
else EPERM with one `[CAP-DENY] tool start` line. Neither bound waives it:
[`missing`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L37 "missing")
answers 0 for any parent with SpawnWindow, and the bound of `MkToolRun`
is that rule ([`bound.rs:32`](../src/userspace/tool_capsules/bound.rs#L32 "beyond_parent")),
so the desktop shell, with SpawnWindow and neither bit ([`spawn.rs:61`](../src/userspace/capsule_desktop_shell/spawn.rs#L61 "SpawnWindow")),
would otherwise start a marked cc-test holding both. Unit 4a refuses
every holder but the Terminal. Until then spawn_proof, started by init
([`dev_proofs.rs:23`](../src/userspace/init/dev_proofs.rs#L23 "spawn_spawn_proof_capsule"))
with both bits ([`spawn.rs:63`](../src/userspace/capsule_spawn_proof/spawn.rs#L63 "LocalSign")),
passes `holds`; the tool it could start asks neither bit until unit 5 and
starts nothing before unit 8.

**What install writes.** A new
[`tool_finish.rs`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L43 "mark")
writes, from `params.start`, the root `<tree>/<boot>.<n>`
([`run_root`](../src/security/local_build/tool_trees.rs#L82 "run_root")),
`tool` and `started_by`, after the gate record
([`install.rs:131`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L131 "record"))
and before the pid is queued ([`install.rs:138`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L138 "add_to_run_queue")).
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
  ([`local_child.rs:85`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L85 "trees")).
- [`TOOL_CHILDREN`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L25 "TOOL_CHILDREN") = 4 beside
  [`MAX_LIVE_CHILDREN`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN");
  [`refused`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L68 "refused")
  takes whether the parent is a tool. [`check`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L40 "check")
  reads `tool` of the same pid it counts ([`child_limits.rs:43`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L43 "tool(parent)")),
  the attributed parent each caller passes: the process of the caller for the signed form
  ([`child.rs:42`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L42 "child_limits")),
  the attested parent for the copy, local and release forms
  ([`copy_child.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L49 "child_limits"),
  [`local_child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L45 "child_limits"),
  [`release_child.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L49 "child_limits")).
  A fifth live child of a tool is EAGAIN. A load counts no child; unit 2
  refuses a load attributed to a rooted parent first.
- Files: `pcb_hold.rs`, `tool_mark.rs` and the exports of `process`,
  `tool_trees.rs`, `start_rule.rs`, `start_check.rs`, `runner/start.rs`
  (new), `runner/verified.rs`, `preflight.rs`, `preflighted.rs`,
  `spawn_error.rs` and the three matches above, `linux_terminal.rs`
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
