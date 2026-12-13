# ADR 0006, plan: unit 7, vfs removes an ended run

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only, nothing built: the removal by vfs of the runs condition 3 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md) asks about,
for a run the runner could not remove because a signal ended it. The run
and its other ends are on the
[run](0006-clang-lld-image-bound-plan-side-run.md) page; the review list is
on the [child](0006-clang-lld-image-bound-plan-side-child.md) page.

## The rule. TRUST PATH

In the mkdir handler, before
[`store.mkdir`](../userland/capsule_vfs/src/server/handlers/mkdir.rs#L57 "store.mkdir"),
for a mkdir without parents, a pure `run_start` in a new
`fs_gate/run_start.rs` names what to remove, the root asked through
[`with_root`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L64 "with_root")
for the caller
[`caller_of`](../userland/capsule_vfs/src/server/fs_gate/reach.rs#L88 "caller_of")
names, as
[`tool_served`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L39 "tool_served")
does (the sender, or for sender 0 the pid it names). A thread asks with
the root of its process, which it copies
([`pcb_hold.rs:77`](../src/process/core/pcb_hold.rs#L77 "file_root")).
It removes only when all four hold:

1. the normalized path is the root the kernel answers for the caller;
2. its parent is in
   [`TOOL_TREES`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES");
3. its last component is `<w>.<n>` and round-trips exactly through the
   `format!("{w:016x}.{n}")` of
   [`run_root`](../src/security/local_build/tool_trees.rs#L83 "format!"):
   `w` sixteen lowercase hex digits, `n` decimal with no sign and no
   leading zero, both inside `u64`;
4. the path does not exist yet: the store answers EEXIST for one that does
   and nothing is removed.

Then vfs enumerates the first component below the tree of every stored
name, so a directory with no entry of its own counts, as
[`parent_ready`](../userland/capsule_vfs/src/store/fdtable/mkdir.rs#L55 "parent_ready")
reads one, and removes every such `<w>.<m>` that round-trips the same way,
with the same `w` and `m < n`, by
[`rmdir`](../userland/capsule_vfs/src/store/fdtable/rmdir.rs#L27 "rmdir")
with `recursive`, which closes their descriptors and zeroizes their bytes.
Never the tree, a name that does not parse, another word, or `m >= n`. A
failed removal is the errno of the mkdir, which then makes nothing. When
`k` entries go, vfs prints one line `[VFS] run reclaim <tree> <k>`, as
[`store_toc.rs:135`](../userland/capsule_vfs/src/blk/store_toc.rs#L135 "debug_line")
prints. So a tree holds its live run and at most the ended runs before it
until the next run or the boot.

## Why every entry it removes is an ended run

- **One live run per tree.** Each tree has one tool and one service name
  ([`tool_trees.rs:36`](../src/security/local_build/tool_trees.rs#L36 "tool.cc-test")).
  Install registers that name
  ([`install.rs:124`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L124 "register_endpoint")),
  a name held is `EndpointCollision`
  ([`trace.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/trace.rs#L55 "collided")),
  and a start sees EEXIST
  ([`linux_terminal.rs:44`](../src/userspace/tool_capsules/linux_terminal.rs#L44 "ERRNO_EXIST")).
  The name is released when the process becomes a zombie
  ([`teardown.rs:58`](../src/process/exit/teardown.rs#L58 "Zombie"),
  [`teardown.rs:61`](../src/process/exit/teardown.rs#L61 "release_names"),
  [`finalize.rs:63`](../src/process/exit/finalize.rs#L63 "Released the moment it is a zombie")),
  before its tables and its member threads are torn down. So when run `n`
  is marked, the process of every run `m < n` of the tree is a zombie or
  gone.
- **A thread that outlives its run.** A member thread still running after
  the name goes can still ask with the old root: a removed path is ENOENT,
  and a mkdir of its own root, once removed, makes `<w>.<m>` again and by
  rules 3 and 4 removes only lower numbers, never the live run; the next
  run removes it.
- **Who is rooted directly under a tree.** Only the mark of a tool start
  writes such a root
  ([`tool_finish.rs:51`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L51 "run_root")).
  The path rule alone does not keep a child out: it admits a child root
  equal to the root of the parent
  ([`rules_path.rs:84`](../src/security/local_build/rules_path.rs#L84 "inside_root")),
  as `inside_root` is not strict
  ([`rules_path.rs:60`](../src/security/local_build/rules_path.rs#L60 "is_empty")).
  What does, and is load-bearing: a rooted process may make only the tool
  form ([`start_rule.rs:97`](../src/security/local_build/start_rule.rs#L97 "rooted")),
  admitted only to a tool started by a caller
  ([`start_rule.rs:92`](../src/security/local_build/start_rule.rs#L92 "by_caller")),
  so a child starts nothing; and step 1 of the
  [route](0006-clang-lld-image-bound-plan-route.md) holds the root a tool
  asks strictly below `<run>/child/`, else EINVAL. Every form that roots a
  child holds step 1 strictly, the named-image form of the
  [Go](0006-clang-lld-image-bound-go.md) port included. Siblings below
  `<run>/child/` are kept apart by the runner, not the kernel. Until unit 8 the tool
  form is refused to every caller
  ([`refused`](../src/syscall/microkernel/proc_spawn/tool.rs#L27 "refused")),
  so no child is rooted at all.
- **Unit 7 rests on unit 8.** The reclaim may land in unit 7 only because
  no child is rooted before unit 8. Unit 8 keeps step 1 strict and adds the
  revert below. Were step 1 relaxed, a child rooted at an older run would
  still meet rules 3 and 4: its own root there is EEXIST, or it is made
  again and only lower numbers go.

## Tests and reverts

- `fs_proofs/src/vfs_run_reclaim_tests.rs`, all failing on main:
  - the create of `/tmp/cc/<w>.2` by a sender rooted there, or by sender
    0 for that pid, removes `/tmp/cc/<w>.1` and its descriptors and leaves
    `/tmp/rustc` and `/tmp/cc`, with one reclaim line;
  - a sender rooted exactly at `/tmp/cc/<w>.1` while `<w>.2` is live: with
    `<w>.1` there, EEXIST and nothing removed; with `<w>.1` gone, `<w>.1`
    is made and `<w>.2` and its files stay;
  - a sender rooted at `<run>/child/0` making its root, a mkdir of
    `<run>/out`, a mkdir with parents, a name of another word or that does
    not parse: nothing removed, no line;
  - a failed removal makes nothing;
  - `<w>.01`, `w` in uppercase, and `m` of 2^64 are never removed; an
    ended run held only as an implicit directory is removed.
- Reverts caught: the rule keyed on the tree alone; the tree taken; every
  other entry taken, `m >= n` too; the exists test after the removal.
- Unit 8, added to the reverts of the route page: step 1 written with
  `inside_root`, caught by its test of a root equal to `<run>/child` and to
  `<run>`.
