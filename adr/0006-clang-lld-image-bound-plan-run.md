# ADR 0006, plan: the tool mark, the self-test and the root of a run

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 3, trust path.

## Unit 3: the tool mark, the parent of a tool, the root of a run

**How a start travels.** A new `runner/start.rs` holds `Start { tool:
Option<ToolStart> }` and `ToolStart { tree, started_by }`, `tree` an entry
of `TOOL_TREES` (unit 1). A new `spawn_verified_start` takes the
arguments of
[`spawn_verified_as`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L37 "spawn_verified_as")
and a `Start`, by value; `spawn_verified_as` calls it with no tool, so the
163 calls of the verified spawn do not change.
[`InstallParams`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs#L28 "InstallParams")
gains a field `start`, built in one place
([`verified.rs:66`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L66 "InstallParams")).
Neither type is `Clone` or `Copy`. The routes page wanted a field
`tool_root` of the spec; 154 files build that spec, so the start travels
beside it (amendment A1).

**Who makes a `ToolStart`.**
[`spawn_with_args`](../src/userspace/tool_capsules/spec.rs#L92 "spawn_with_args")
takes a `StartedBy` and makes a `ToolStart` for an entry whose service
name `TOOL_TREES` names, and for no other.
[`run_named`](../src/userspace/tool_capsules/run.rs#L30 "run_named"), the
route of `MkToolRun`, calls `tool_parent::holds(caller)` for a name
`TOOL_TREES` names before it looks up the entry, so the answer does not
depend on whether the image carries the tool, then passes Caller.

**The name and the signed namespace agree.** A `ToolStart` is chosen by
service name, the peer rule and the mask by signed namespace. So
`preflight` sets `tree`, `tree_of` the verified namespace, in
`Preflighted`, and `spawn_verified_start` refuses, before install, a
`ToolStart` whose tree is not that one: a new
`SpawnError::ToolNamespace`, with an arm beside `NoPeerList` in each
exhaustive match
([`error_name.rs:35`](../src/userspace/init/instance_spawn/error_name.rs#L35 "NoPeerList"),
[`error.rs:48`](../src/userspace/init/capsule_boot/error.rs#L48 "NoPeerList"),
[`refusal.rs:35`](../src/userspace/tool_capsules/model_fetch/refusal.rs#L35 "NoPeerList")),
and EPERM to `MkToolRun`.

**The self-test rule.** `StartedBy::Kernel` is named in one function:
[`run_embedded_for_kernel`](../src/userspace/tool_capsules/run.rs#L81 "run_embedded_for_kernel"),
compiled only under `nonos-tool-selftest`
([`run.rs:80`](../src/userspace/tool_capsules/run.rs#L80 "nonos-tool-selftest"))
and called only by the boot self-test of init
([`entry.rs:160`](../src/userspace/init/entry.rs#L160 "run_embedded_for_kernel")).
It has no caller, so it runs no `holds`; `admits` (unit 2) refuses every
start to a tool started by the kernel, and the mask of unit 4b keeps
LocalSign and ProcessSpawn for a Caller start alone, so a tool the
kernel starts holds neither.

**The parent of a tool.** `tool_parent::holds(parent)`, in a new
`tool_parent.rs` beside `from_vfs/load/bound.rs`, tests that the parent
itself holds LocalSign and ProcessSpawn, bit by bit, else EPERM with one
`[CAP-DENY] tool start` line. Neither bound waives it:
[`missing`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L37 "missing")
answers 0 for any parent with SpawnWindow, and the bound of `MkToolRun`
is that rule ([`bound.rs:32`](../src/userspace/tool_capsules/bound.rs#L32 "beyond_parent")),
so the desktop shell, with SpawnWindow and neither bit
([`spawn.rs:61`](../src/userspace/capsule_desktop_shell/spawn.rs#L61 "SpawnWindow")),
would otherwise start a marked cc-test holding both. Unit 4a adds the
clause that refuses every holder but the Terminal. Until it lands,
spawn_proof, started by init at boot
([`dev_proofs.rs:23`](../src/userspace/init/dev_proofs.rs#L23 "spawn_spawn_proof_capsule"))
and holding both bits
([`spawn.rs:60`](../src/userspace/capsule_spawn_proof/spawn.rs#L60 "LocalSign")),
passes `holds`; the tool it could start asks neither bit until unit 5 and
starts nothing until unit 8, both after unit 4a.

**What install writes.** A new `tool_finish.rs` writes, from
`params.start`, the root `<tree>/<boot>.<n>` (boot word drawn at boot,
`n` an atomic count), `tool` and `started_by`, after the gate record
([`install.rs:133`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L133 "record"))
and before the pid is queued
([`install.rs:138`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L138 "add_to_run_queue")).
`install.rs` is 142 lines and shrinks by the lines it moves.

- [`narrow_root`](../src/security/local_build/rules_path.rs#L68 "narrow_root")
  refuses, EINVAL, a root in a tool tree to a caller not rooted in it.
- `TOOL_CHILDREN` = 4 beside
  [`MAX_LIVE_CHILDREN`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L24 "MAX_LIVE_CHILDREN");
  [`refused`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L67 "refused")
  takes whether the parent is a tool. [`check`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L26 "check")
  reads `tool` of the same pid it counts, the attributed parent each
  caller passes: the process of the caller for the signed form
  ([`child.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L39 "child_limits")),
  the attested parent for the copy, local and release forms
  ([`copy_child.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L49 "child_limits"),
  [`local_child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L45 "child_limits"),
  [`release_child.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L49 "child_limits")).
  A fifth live child of a tool is EAGAIN. A load counts no child; unit 2
  refuses a load attributed to a rooted parent first.
- Files: `runner/start.rs` (new), `runner/verified.rs`, `preflight.rs`,
  `preflighted.rs`, `spawn_error.rs` and the three matches above,
  `runner/install/params.rs`, `install.rs`, `tool_finish.rs` (new),
  `src/userspace/tool_capsules/spec.rs` and the file it splits into
  (it is 118 lines), `run.rs`, `from_vfs/load/tool_parent.rs` (new),
  `from_vfs/load/mod.rs`, `rules_path.rs`, `child_bounds.rs`,
  `child_limits.rs`, the proofs.
- Tests that fail on main:
  - `kernel_proofs/src/process/local_build/tool_root_tests.rs`:
    `narrow_root`; the run root has the shape and two runs never share one;
  - `kernel_proofs/src/process/local_build/tool_parent_tests.rs`: a
    SpawnWindow parent with neither bit, and one with one bit, get EPERM
    and no mark; `holds` before `spawn_with_args` in `run_named`;
  - `start_glue_tests.rs`: `tool` and `started_by` written only in
    `tool_finish.rs`, before the queue; `StartedBy::Kernel` named only in
    `run_embedded_for_kernel`, under its feature; the tree of a
    `ToolStart` compared with `Preflighted.tree` after `preflight`, before
    `install`; a pure `start::agrees(tool, tree)` refuses a `ToolStart`
    with no tree or another tree;
  - `kernel_proofs/src/spawn_bounds/tests.rs`: refused at 4 live children
    for a tool and at 64 for any other; its glue: `check` reads `tool` of
    the pid it counts.
- Reverts caught: the mark written after `add_to_run_queue`; Kernel
  written as Caller on the self-test path; Kernel passed by `run_named`;
  `holds` as `missing() == 0`, the SpawnWindow waiver restored;
  `narrow_root` without the tree clause; the namespace check removed, or
  keyed on the service name; `TOOL_CHILDREN` read as
  `MAX_LIVE_CHILDREN`; `tool` read of the current pid in `check`.
- Review: the boot word as the only source of run names; the tool marked
  but not `local_build` (T2); whether any path makes a `ToolStart` without
  `holds` but the self-test; whether SpawnWindow lends either bit elsewhere.
