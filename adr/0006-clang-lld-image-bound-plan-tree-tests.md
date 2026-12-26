# ADR 0006, plan: the files, tests and reverts of the tool trees

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
6, trust path, with the [tree](0006-clang-lld-image-bound-plan-tree.md)
page: what the unit built, each test and each revert it catches. Built is
not booted: every answer below is a host test or a prediction.

## What is built

- vfs holds `/tmp/cc` and `/tmp/rustc` in
  [`TOOL_TREES`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES"),
  beside `OWNED` and not in it, so no owner clause and no name the
  registry holds reaches a tool tree.
- The gate of a tool tree,
  [`tool_reaches`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L64 "tool_reaches"),
  admits a path in a tree only for a caller whose root lies inside that
  tree, and only inside that root; a caller with no root, or one the
  kernel cannot answer for, is refused
  ([`tool_tree.rs:86`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L86 "let Some(root) = root()")).
  A copy, removal or rename of a path that holds a tree, `/` or `/tmp`,
  is refused to every caller
  ([`tool_tree.rs:78`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L78 "holds_tool_tree")).
  An open or truncate of one is left to the store, as before the unit:
  `/tmp` answers EISDIR
  ([`userland/capsule_vfs/src/store/fdtable/open.rs:53`](../userland/capsule_vfs/src/store/fdtable/open.rs#L53 "IsDir")).
- [`tool_served`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L39 "tool_served")
  holds sender 0 to the root of the pid it names, and pid 0 itself to
  none ([`tool_tree.rs:51`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L51 "caller == 0")).
  The kernel is asked for that root by
  [`tool_held`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L40 "tool_held"),
  and dispatch asks the gate after the owned trees and before any handler
  ([`userland/capsule_vfs/src/server/fs_gate/refuse.rs:93`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L93 "tool_refusal")).
  A refusal is ENOENT
  ([`userland/capsule_vfs/src/server/fs_gate/refuse.rs:93`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L93 "tool_refusal")).
- The seed makes both trees beside `/tmp`
  ([`seed.rs:35`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L35 "TOOL_TREES")),
  and every walk that starts outside a tree leaves it out
  ([`hidden`](../userland/capsule_vfs/src/store/owned/lookup.rs#L42 "hidden")).
- The names check refuses the service and reply names of a tool tree
  first, by the name alone, to every namespace
  ([`names.rs:34`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/names.rs#L34 "is_tool_name")),
  by [`is_tool_name`](../src/security/local_build/tool_trees.rs#L77 "is_tool_name"),
  with one `[CAP-DENY] names:` line; `ReservedName` is EPERM to the
  signed form and to a load
  ([`src/syscall/microkernel/proc_spawn/errno.rs:38`](../src/syscall/microkernel/proc_spawn/errno.rs#L38 "ReservedName"),
  [`src/syscall/microkernel/capsule_load/errno.rs:44`](../src/syscall/microkernel/capsule_load/errno.rs#L44 "ReservedName")).
  The line is an addition to the tree page: the judge of
  `test_cc_test_unregistered.py` reads it.

## Files

- vfs: `tool_trees.rs` (new), `lookup.rs` and `mod.rs` of
  `store/owned/`; `fdtable/seed.rs`; `server/fs_gate/tool_tree.rs` (new),
  `owned.rs` and `root_ask.rs` of `server/fs_gate/`, `fs_gate.rs`,
  `dispatch.rs`. `reach.rs` is unchanged: the gate calls its `caller_of`.
- Kernel: `names.rs`, and `tool_trees.rs` of `src/security/local_build/`.
- Proofs: `vfs_tool_tree_tests.rs` and `vfs_tool_tree_glue_tests.rs` (new)
  of `fs_proofs`, mounted by `vfs_handlers.rs`; `tool_root_tests.rs` of
  `kernel_proofs`; `test_cc_test_unregistered.py`.

## Tests

- `vfs_tool_tree_tests.rs`: an unrooted sender, one rooted at `/tmp`, the
  holder of `tool.cc-test` on 5262 unrooted, and a pid with no live
  process are refused every path op under both trees, as either path of a
  rename or a copy; a sender rooted in run A reaches A in every op a rooted
  caller may make, and not run B, the tree, or B through `..`.
- `vfs_tool_tree_glue_tests.rs`: sender 0 acting for a child of run A
  reaches the root of that child, and not run B, `<A>/tool/`, A itself or
  a sibling, and acting for pid 0, an unrooted pid or a dead one reaches
  nothing under a tree, pid 0 not even when the kernel would answer it a
  root; `/`, `/tmp` and `/tmp/` are carried whole by no one, and an open,
  truncate or stat of them passes the gate, `/tmp` opened is EISDIR; the
  vfs list equals the kernel list, both read by `include_str!`; the seed
  makes both trees after `/tmp`; a listing of `/tmp` shows no tree;
  dispatch asks the tool gate before any handler. A listing by component:
  [tree list](0006-clang-lld-image-bound-plan-tree-list.md).
- `tool_root_tests.rs`: the four names are tool names and no other is; the
  names check asks them first, by name, before `admit_loaded`; the signed
  form and a load each ask the names check before the spawn.
- `test_cc_test_unregistered.py`: the judge passes a run refused once with
  no process of cc-test, and fails one with no refusal, two, an end by
  SIGSYS or a line of the mask.

## Reverts caught

Each was planted, the tests of its crate run, and the tree restored:

- the owner clause kept for `/tmp/cc` (an `OWNED` entry owned by
  `tool.cc-test` on 5262): three vfs tests fail;
- sender 0 left unheld: two vfs tests fail;
- pid 0 given the root the kernel answers for it: one vfs test fails;
- a caller with no root admitted: two vfs tests fail;
- the trees no longer held off a copy of `/tmp`: one vfs test fails;
- an open or truncate of `/tmp` refused by the tool gate: one vfs test fails;
- the seed without the trees: one vfs test fails;
- `/tmp/rustc` gone from the list of vfs and left in the kernel list:
  three vfs tests fail;
- a walk that shows a tool tree: one vfs test fails;
- dispatch without the tool gate: one vfs test fails;
- the names check keyed on the namespace alone, or on the service name
  alone: one kernel_proofs test fails for each.

## Review

- A path through `..`, a second slash or `.` is normalized as its handler
  will before the tree and the root are asked, and one that does not
  normalize is refused; vfs has no links.
- No op skips the gate: list, stat, rename and copy name their paths
  (`paths.rs`), a handle op uses a handle an open the gate held made, and
  the ops on the whole store walk past the hidden trees.

## Errno

A refusal under a tree is ENOENT, as the tree page says. A copy, removal
or rename of `/` or `/tmp` is ENOENT too, as `/` already was for the owned
trees ([`reach.rs:78`](../userland/capsule_vfs/src/server/fs_gate/reach.rs#L78 "holds_owned")),
while a stat of `/tmp` answers: a departure from Linux, which gives
EBUSY or ENOTEMPTY there.

## Open

The booted run of `test_cc_test_unregistered.py` and the step
`run.preplant` are guest jobs, not run here. The tool form stays EPERM
until unit 8, which admits it on a development kernel.
