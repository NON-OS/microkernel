# ADR 0006, plan: the tool mark and the start of a tool

Part of
[the tool mark, the self-test and the root of a run](0006-clang-lld-image-bound-plan-run.md),
unit 3 of the plan of ADR 0006: the mark, how a start travels, who makes a
`ToolStart`, the namespace check, the self-test rule and the parent of a tool.
Built is not booted: every answer on this page is a host test or a prediction.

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
and [`tree_of_name`](../src/security/local_build/tool_trees.rs#L67 "tree_of_name")
joins `tool_trees.rs`.

**How a start travels.** A new `runner/start.rs` holds
[`src/kernel_core/process_spawn/capsule_spawn/runner/start.rs:33`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L33 "Start")
`{ tool: Option<ToolStart> }` and
[`src/kernel_core/process_spawn/capsule_spawn/runner/start.rs:44`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L44 "ToolStart")
`{ tree, started_by }`, `tree` an entry of `TOOL_TREES` (unit 1).
[`spawn_verified_start`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L65 "spawn_verified_start")
takes the arguments of
[`spawn_verified_as`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L44 "spawn_verified_as")
and a `Start`, by value; `spawn_verified_as` calls it with no tool
([`verified.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L59 "tool: None")),
so its callers do not change: of the 163 calls of the verified spawn on
main, 161 stay as they are, and the two in `tool_capsules/spec.rs` become
one call of `spawn_verified_start`.
[`InstallParams`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs#L30 "InstallParams")
gains a field [`start`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs#L56 "start"),
built in one place ([`src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs:91`](../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs#L91 "InstallParams")).
Neither type is `Clone` or `Copy`. The start travels beside the spec,
which 154 files build (amendment A1).

**Who makes a `ToolStart`.**
[`spawn_with_args`](../src/userspace/tool_capsules/spec.rs#L98 "spawn_with_args")
takes a `StartedBy` and makes a `ToolStart` for an entry whose service
name has a `tree_of_name`, and for no other ([`spec.rs:119`](../src/userspace/tool_capsules/spec.rs#L119 "tree_of_name")).
[`run_named`](../src/userspace/tool_capsules/run.rs#L42 "run_named"), the
route of `MkToolRun`, calls `tool_parent::holds` of
`current_process_id` for such a name before it looks up the entry
([`run.rs:70`](../src/userspace/tool_capsules/run.rs#L70 "tool_parent::holds")),
so the answer does not depend on whether the image carries the tool,
then passes Caller ([`run.rs:75`](../src/userspace/tool_capsules/run.rs#L75 "StartedBy::Caller")).

**The name and the signed namespace agree.** A `ToolStart` is chosen by
service name, the peer rule and the mask by signed namespace. So
`preflight` sets `tree`, `tree_of` the verified namespace
([`preflight.rs:98`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L98 "tree_of(namespace)")),
in [`Preflighted`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L44 "tree"),
and `spawn_verified_start` refuses, before install, a `ToolStart` whose
tree is not that one, by the pure
[`src/kernel_core/process_spawn/capsule_spawn/runner/start.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L49 "agrees")
([`image_start.rs:80`](../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs#L80 "agrees")):
[`src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs:48`](../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L48 "ToolNamespace"),
with an arm beside `NoPeerList` in each exhaustive match
([`src/userspace/init/instance_spawn/error_name.rs:37`](../src/userspace/init/instance_spawn/error_name.rs#L37 "ToolNamespace"),
[`src/userspace/init/capsule_boot/error.rs:52`](../src/userspace/init/capsule_boot/error.rs#L52 "ToolNamespace"),
[`refusal.rs:36`](../src/userspace/tool_capsules/model_fetch/refusal.rs#L36 "ToolNamespace")).
To `MkToolRun` it is EPERM: the errno of a refused tool spawn falls to
EACCES for any error it does not name, so
[`src/userspace/tool_capsules/linux_terminal.rs:52`](../src/userspace/tool_capsules/linux_terminal.rs#L52 "ToolNamespace")
names it (condition 6 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md)).

**The self-test rule.** `StartedBy::Kernel` is named in one function:
[`src/userspace/tool_capsules/run.rs:115`](../src/userspace/tool_capsules/run.rs#L115 "run_embedded_for_kernel"),
compiled only under `nonos-tool-selftest` ([`run.rs:114`](../src/userspace/tool_capsules/run.rs#L114 "nonos-tool-selftest"))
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
([`dev_proofs.rs:24`](../src/userspace/init/dev_proofs.rs#L24 "spawn_spawn_proof_capsule"))
with both bits ([`spawn.rs:63`](../src/userspace/capsule_spawn_proof/spawn.rs#L63 "LocalSign")),
passes `holds`; the tool it could start asks neither bit until unit 5 and
starts nothing before unit 8.
