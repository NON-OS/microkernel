# ADR 0006, plan: the parent a holder admits

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
4a, trust path, with the [sign](0006-clang-lld-image-bound-plan-sign.md)
page, built in the files this page cites by line. Built is not booted:
every answer below is a host test or a prediction.

## Unit 4a: the holder kind recorded and the parent it admits

**What 4a changes.** No cap yet: the mask is unit 4b.
[`tool_finish.rs`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L43 "mark")
writes the kind of the holder, if the start carries one, into
`LocalHold` before the queue, through `record_holder`, the one writer of
its private `sign_holder`
([`src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs:47`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L47 "record_holder")).
A pid gone from the table is `SpawnError::Killed`
([`src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L45 "Killed")),
which install meets as a failed step and tears the pid down
([`install.rs:130`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L130 "tool_finish")),
where unit 3 returned quietly and queued it unmarked; `settle` already
answered `Killed` for a pid gone, so no start that was admitted is now
refused. [`tool_parent::holds`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs#L32 "holds")
gains its last clause
([`tool_parent.rs:35`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs#L35 "starts_tools")):
the parent was installed with the Terminal holder, read by
[`sign_holder(pid)`](../src/process/core/tool_mark.rs#L71 "sign_holder")
off the record of the process. spawn_proof, the install role and a copy
(it passes no holder) are each EPERM. The clause itself,
[`starts_tools`](../src/security/local_build/holder_kind.rs#L36 "starts_tools"),
sits beside the enum in the pure `holder_kind.rs` rather than in
`tool_parent.rs`, so the proof crate runs it without the process table;
`tool_parent.rs` is its one caller, and that placement is put to the
review.

**What the clause assumes.** It admits by spawn site, not by a person
present. init starts the boot Terminal as it starts spawn_proof
([`apps_work.rs:57`](../src/userspace/init/spawn_plan/apps_work.rs#L57 "spawn_terminal_capsule")),
and recovery opens one
([`wizard_plan.rs:47`](../src/userspace/init/spawn_plan/wizard_plan.rs#L47 "request_instance")).
The assumption is that only a person drives the input of a Terminal. Two
Terminal builds break it: `nonos-autorun-selftest` and
`agentproof-headless`
([`Cargo.toml:28`](../userland/capsule_terminal/Cargo.toml#L28 "nonos-autorun-selftest"),
[`Cargo.toml:33`](../userland/capsule_terminal/Cargo.toml#L33 "agentproof-headless"))
run a scripted line
([`probe.rs:28`](../userland/capsule_terminal/src/term/terminal/selftest/probe.rs#L28 "on_enter"),
[`boot.rs:59`](../userland/capsule_terminal/src/term/terminal/agentproof/boot.rs#L59 "on_enter")).
[`check_tool_terminal.py`](../scripts/check_tool_terminal.py#L74 "scripted_builds"),
run by the static checks
([`nonos-ci/run-static-checks.sh:5700`](../nonos-ci/run-static-checks.sh#L5700 "check_tool_terminal")),
fails when a build pairs either with `nonos-capsule-cc-test` or
`nonos-capsule-rustc-test`: a make target that sets
`terminal_CARGO_FEATURES` to a scripted feature and builds a kernel
profile whose closure holds a tool feature (today
[`mk/20-build.mk:1705`](../mk/20-build.mk#L1705 "nonos-autorun-selftest")
builds `microkernel-terminal-smoketest`, which has none), a committed
catalogue whose terminal entry names one, and an image whose terminal
entry in `capsules.json` names one, as
[`image.py:67`](../tools/agentproof_gauntlet/image.py#L67 "agentproof-headless")
writes in a copy; for that copy the assert at
[`tools/nix/config.nix:363`](../tools/nix/config.nix#L363 "assertMsg")
refuses the pair, and the check holds the assert in place. Its self-test
plants each pair. The check reads one make rule at a time: a scripted
Terminal artifact left in the tree by an earlier rule, as
`nonos-autorun-selftest` leaves one until a later rule rebuilds the
normal Terminal, and embedded by a later kernel build with a tool
feature, is not seen. That self-test runs a fixed script
([`ext.rs:26`](../userland/capsule_terminal/src/term/terminal/selftest/ext.rs#L26 "run_cmd"))
that names no tool of a tool tree, so such a build starts none, but the
pairing stays outside the check.

**The handed lines (condition 5).** The review asked whether any other
route drives a Terminal line with no person. A Terminal runs a line it
did not read from its keyboard in two ways, each through
[`place_handed`](../userland/capsule_terminal/src/term/terminal/take_handed.rs#L49 "place_handed"):
the line the shell holds for it, and the start the store asks for. The
shell writes three: a tool tile of
[`TOOL_APPS`](../userland/capsule_desktop_shell/src/state/tool_apps.rs#L17 "TOOL_APPS"),
run bare for a name of
[`RUNS_BARE`](../userland/capsule_desktop_shell/src/state/open_arg/command.rs#L35 "RUNS_BARE")
and typed for the person to finish otherwise, and the package run of
[`linux_command`](../userland/capsule_desktop_shell/src/state/open_arg/linux.rs#L41 "linux_command"),
always `run:linux <package>`. The store start runs
`cd <home> && nonos dev run <app>`
([`userland/capsule_terminal/src/term/terminal/store_start.rs:72`](../userland/capsule_terminal/src/term/terminal/store_start.rs#L72 "nonos dev run")),
a local build by its start tag, not a tool. The tiles are generated from
`userland/apps.list`. None of these names a tool of
[`TOOL_TREES`](../src/security/local_build/tool_trees.rs#L32 "TOOL_TREES")
today, so none can start one.
[`tool_terminal_lines.py`](../scripts/tool_terminal_lines.py#L69 "handed"),
part of the same check, keeps it so: a name is the service of a tree,
bare or with `tool.`, or a word the Terminal types for it
([`tool.rs:59`](../userland/capsule_terminal/src/command/builtin/tool.rs#L59 "cc-test"));
no tile, no entry of `RUNS_BARE` and no line of `apps.list` names one,
`linux_command` writes only its fixed form, and the store start only its
own. Each writer of a handed line, `place_handed`, `hand_command` and a
`run:` or `type:` push, is pinned to its file
([`tool_terminal_lines.py:40`](../scripts/tool_terminal_lines.py#L40 "WRITERS")),
so a new tile, a wider `run:` form or a new writer is refused until this
page and the check take it in. Its self-test plants a tile, a bare run, a
package line, a store line, an `apps.list` entry and a writer of each
kind, and a tree it cannot read.

**What the type does not stop.** The private field, the
`pub(in crate::userspace)` constructors and the private `HeldSign` hold
against safe code only. Code with `unsafe`, a transmute of a byte or a
pointer cast to the type, can still forge a token, and the kernel has
other `unsafe`. The guard against that is a source pin, not the
compiler: only nine files may name the type, none of them may hold
`unsafe`, a transmute, a pointer cast or a macro of its own, and every
line that hands a holder on is fixed. The
[pin](0006-clang-lld-image-bound-plan-hold-pin.md) page states it, with
the files, the tests, the reverts and the forgeries it refuses.
