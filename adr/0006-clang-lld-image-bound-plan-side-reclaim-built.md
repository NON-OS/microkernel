# ADR 0006, plan: unit 7, vfs removes an ended run, built

Part of the [reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) page:
its tests, its reverts, what is built and what is open.

## Tests and reverts

- `fs_proofs/src/vfs_run_reclaim_tests.rs`, through the mkdir handler:
  - the create of `/tmp/cc/<w>.2` by a sender rooted there, or by sender
    0 for that pid, removes `/tmp/cc/<w>.1` and its descriptors and leaves
    `/tmp/rustc` and `/tmp/cc`;
  - a sender rooted exactly at `/tmp/cc/<w>.1` while `<w>.2` is live: with
    `<w>.1` there, EEXIST and nothing removed; with `<w>.1` gone, `<w>.1`
    is made and `<w>.2` and its files stay;
  - a sender rooted at `<run>/child/<w>.3` making its root, a mkdir of
    `<run>/out`, a mkdir with parents, a sender rooted at `/tmp`, at no
    root, or at another run: nothing removed.
- `fs_proofs/src/vfs_run_name_tests.rs`: `<w>.01`, `w` in uppercase, and
  `m` of 2^64 are never named, a name of another word neither; `<w>.0` is
  a run, and the create of `<w>.1` removes it; an ended run held only as
  an implicit directory is named and removed whole; a run `<w>.2` held only
  as an implicit directory (an installed `/tmp/cc/<w>.2/f`) is not named
  by its own create, which keeps `f`.
- `fs_proofs/src/vfs_run_handler_tests.rs`: the root asked is that of the
  pid the request acts for, and pid 0 is never asked; the handler prints
  one reclaim line when a run goes and none otherwise, the lines read from
  the host stand-in of the kernel log
  ([`debug.rs:26`](../userland/fs_proofs/libc_shim/src/debug.rs#L26 "mk_debug"));
  a mkdir with parents removes nothing; a failed removal makes nothing.
- Reverts caught, each planted alone: a name with a leading zero taken;
  every leading `0` refused, `0` itself too; the root test dropped;
  `m < n` written `m >= n`, `m != n` or `m <= n` (the last caught only by
  the implicit `<w>.2` test); the tree test loosened to any path below a
  tree; the exists test dropped; the caller pid read from the sender alone;
  the line never printed; a failed removal ignored; a mkdir with parents
  sent through the reclaim; the persist refusal dropped.
- Unit 8, built: step 1 written with `inside_root`, caught by its test of
  a root equal to `<run>/child` and to `<run>` (`tool_route/child_root_tests.rs`,
  route built page).

## Built

- The rule, pure:
  [`run_start`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L49 "run_start")
  takes a parent equal to a tree
  ([`run_start.rs:56`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L56 "parent")),
  a run name, a path not there yet and equal to the root
  ([`run_start.rs:58`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L58 "root")),
  then each first component below the tree of the same word and a lower
  number ([`run_start.rs:67`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L67 "m < n")).
  [`run_name`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L81 "run_name")
  keeps a name only when it is equal to its own `format!("{w:016x}.{n}")`.
- The mkdir without parents asks it first
  ([`mkdir.rs:78`](../userland/capsule_vfs/src/server/handlers/mkdir.rs#L78 "make_run")),
  removes each run in
  [`make_after`](../userland/capsule_vfs/src/server/handlers/mkdir.rs#L103 "make_after")
  before the mkdir
  ([`mkdir.rs:117`](../userland/capsule_vfs/src/server/handlers/mkdir.rs#L117 "reclaim")),
  by [`rmdir_run`](../userland/capsule_vfs/src/store/fdtable/rmdir.rs#L43 "rmdir_run"),
  and prints the line
  ([`mkdir.rs:122`](../userland/capsule_vfs/src/server/handlers/mkdir.rs#L122 "reclaim_line")).
  The root is the one
  [`request_root`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L55 "request_root")
  asks the kernel for through the pure
  [`caller_root`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L43 "caller_root"),
  handed in by
  [`dispatch.rs:62`](../userland/capsule_vfs/src/server/dispatch.rs#L62 "request_root");
  a root the kernel cannot answer starts no run, EACCES.
  The call of the kernel itself in `request_root` is not compiled on the
  host; a source test holds its line.
- OP_STORE_PERSIST of a path inside a tool tree is EACCES
  ([`store_persist.rs:49`](../userland/capsule_vfs/src/server/handlers/store_persist.rs#L49 "tool_tree_of")),
  the C5 change of the run page, tested in
  `fs_proofs/src/vfs_disk/tests_tool_persist.rs`. So no new run reaches
  the disk. A record persisted under a tree on a keeping boot before this
  unit is still staged at load, as any name is
  ([`packages.rs:45`](../userland/capsule_vfs/src/store/fdtable/packages.rs#L45 "self.stage")).
  No client withdraws such a record now: OP_STORE_PERSIST, whose withdraw
  is the other path to the disk, is refused above, and OP_STORE_REMOVE
  passes only the installer or sender 0
  ([`installer_gate.rs:35`](../userland/capsule_vfs/src/server/handlers/installer_gate.rs#L35 "require_installer")).
  The installer holds no root, so the tool gate refuses it any path in a
  tree ([`tool_tree.rs:86`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L86 "return false"));
  sender 0 passes only for a pid rooted over the path, and the kernel
  sends no OP_STORE_REMOVE.

## Open

- Drop tool-tree names at load, so a record persisted under a tree before
  this unit is neither staged nor kept on the disk. Not in this unit: load
  behaviour is unchanged here.
