# ADR 0006, plan: the tool trees and the tool side of a run

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
6, trust path, built in the files the
[tree tests](0006-clang-lld-image-bound-plan-tree-tests.md) page cites by
line, with its tests and reverts. Unit 7 is not trust path, save its
self-test entry; what it built and what waits is on the
[side](0006-clang-lld-image-bound-plan-side.md) page. Built is not booted.

## Unit 6: the tool trees of vfs and the names check (T1)

The owner of an owned tree is whoever holds its name when vfs asks
([`owned.rs:31`](../userland/capsule_vfs/src/server/fs_gate/owned.rs#L31 "owns"),
[`live.rs:34`](../userland/capsule_vfs/src/server/fs_gate/live.rs#L34 "fn owner")).
Since [sender 0](0006-clang-lld-image-bound-root-sender-zero.md), sender 0 is held to the root of the pid it names on every request
([`caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "within")),
and a sender with no root reaches the rest of the store
([`caller_root.rs:78`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L78 "CallerRoot::Unrooted => true")).
Inside the tool trees, where this unit first held sender 0 so, pid 0 is
held to none
([`tool_tree.rs:51`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L51 "caller == 0")),
and a sender with no root gets ENOENT
([`tool_tree.rs:86`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L86 "let Some(root) = root()")).
The items below are the plan as accepted.

- `TOOL_TREES` of vfs, `/tmp/cc` and `/tmp/rustc`, a constant with no
  feature in a new `tool_trees.rs` under `userland/capsule_vfs/src/store/owned/`,
  beside [`OWNED`](../userland/capsule_vfs/src/store/owned/trees.rs#L36 "OWNED").
  The kernel list is unit 1; a test holds the two equal.
- The gate of a tool tree has no owner clause. It admits a sender whose
  root, as `MkFileRoot` answers it, lies inside the tree, and sender 0
  acting for a pid
  ([`reach.rs:88`](../userland/capsule_vfs/src/server/fs_gate/reach.rs#L88 "caller_of"))
  only for a path inside the root of that pid. Every other request under
  the tree is ENOENT.
- vfs makes both trees at seed, beside `/tmp`
  ([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")).
- The names check of the signed form
  ([`child.rs:47`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L47 "names::check"))
  and of a load
  ([`named.rs:43`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/named.rs#L43 "names::check"))
  refuses, EPERM, the service and reply names the kernel `TOOL_TREES`
  holds, in
  [`names.rs:33`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/names.rs#L33 "check"),
  on every build. `test_cc_test_unregistered.py` (unit 5) then records
  EPERM for its start (amendment A5).
- Files: `tool_trees.rs` (new) and `mod.rs` under
  `userland/capsule_vfs/src/store/owned/`, `fs_gate/owned.rs`, `fs_gate/root_ask.rs`,
  `fs_gate/reach.rs`, `fdtable/seed.rs`, `names.rs`,
  `test_cc_test_unregistered.py`, the proofs. Each touched file over 125
  lines is split.
- Tests that fail on main: `fs_proofs/src/vfs_tool_tree_tests.rs` (an
  unrooted sender, one rooted outside, and a pid that holds
  `tool.cc-test` on 5262 unrooted get ENOENT for every op under
  `/tmp/cc`; a sender rooted in its run reaches it; sender 0 acting for a
  child of run A is refused under run B and under `<A>/tool/`; the vfs
  list equals the kernel list, both read by `include_str!`);
  `kernel_proofs/src/process/local_build/tool_root_tests.rs` (the names
  check refuses both names and both reply names to the signed form and
  to a load).
- Reverts caught: the owner clause kept for a tool tree; sender 0 left
  unheld; the names check keyed on the namespace alone; the seed without
  the trees; a tree in one list and not the other.
- Review: can a request name a path through `..`, a link or a second
  slash that the root test reads as inside; does any op of vfs skip the
  gate (list, stat, rename across trees).

## Unit 7: the tool side of a run, and the self-test entry

Not trust path, save the self-test entry: the kernel and vfs hold every
rule above whatever the tool does. Each item keeps a tool from using
bytes it did not write.

- cc-test reads its run root with `MkFileRoot` on its own pid and makes
  it by an exclusive create; on any error, EEXIST included, it ends with
  no read and no start. Built: the root is its working directory, which
  the C library and the Rust std PAL take from `MkFileRoot`, and the
  create is one mkdir
  ([`runner.c:68`](../userland/nonos_llvm/cc/runner.c#L68 "mkdir(run, 0700)"),
  [`runner.rs:48`](../userland/nonos_rustc/drive/runner.rs#L48 "DirBuilder")).
- The pack goes under `<run>/tool/`; each child is asked a root under
  `<run>/child/`: `child/<k>` for a test program, the directory of its
  unit for a build script.
- The C library never resends a tool-form request without its routes
  ([`spawn_form.c:114`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L114 "EINVAL")),
  and starts a file with no certificate, in a tool, by the tool form.
- **The self-test entry.** The boot self-test moves to a new
  `init/tool_selftest.rs`
  ([`tool_runs.rs:32`](../src/userspace/init/tool_runs.rs#L32 "TOOLS"),
  built; `entry.rs` was 209 lines and shrinks), and gains, under
  `nonos-capsule-cc-test`, `tool.cc-test` with
  the argument `mark`: the runner makes one raw tool-form request and one
  `MkLocalSign`, prints both answers, and ends. The start is the
  `StartedBy::Kernel` of unit 3, and nothing else changes.
  The first call ends the tool (below), so the
  [side](0006-clang-lld-image-bound-plan-side.md) page makes it two runs.
- Files: `userland/nonos_llvm/cc/runner.c` and the file it splits into,
  `userland/nonos_rustc/drive/runner.rs`,
  `userland/nonos_musl/overlay/src/nonos/spawn.c`, a case in
  `userland/nonos_musl/test/fake`, its entry in `reverts.py`,
  `userland/nonos_llvm/test/host.sh`, `userland/nonos_rustc/test/host.sh`,
  `src/userspace/init/entry.rs`, `tool_selftest.rs` (new), and
  `userland/nonos_llvm/test/cc-test.steps` with its expected file.
- Tests that fail on main: the fake case (a tool-form request refused
  EINVAL is made once); a case in each `host.sh` (an existing run
  directory ends the run before any read); the step `selftest.mark` of
  `cc-test.steps`, booted, a guest job, on an image with
  `nonos-tool-selftest` and `nonos-capsule-cc-test`: the mask leaves the
  tool neither ProcessSpawn nor LocalSign (row A9), so its first call of
  either, the tool form or `MkLocalSign`, is outside its declared word and
  ends it with SIGSYS, status 159
  ([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared")),
  after one `[CAP-DENY] pid=` line and one `[CAP-KILL]` line, beside one
  `[CAP-DENY] install` line for each bit its manifest held; EPERM is only
  the handler refusal of a process that holds the bit.
- Reverts caught: the resend restored (the `reverts.py` entry); the
  create made without `O_EXCL`; a child root under `tool/`; the
  self-test entry started as Caller (the step reads the `start:` line of
  `admits`, which a Caller start does not write).
- `run.sh` of the fake under ASan, UBSan and TSan with `TSAN_TRIES=40`
  reports 0 problems before the unit lands.
