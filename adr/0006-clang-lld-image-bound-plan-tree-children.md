# ADR 0006, plan: the children of a directory, a page at a time

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006, after
the [tree list](0006-clang-lld-image-bound-plan-tree-list.md) page. Trust
path in vfs, with the C library that asks it. Built is not booted: every
answer below is a host test.

## The booted failure

Run 031, boot (d), at 5a0233214c, rustc-test: `rg.build` stopped with
`failed to read root of directory source: <run>/tool/work/rg/vendor:
Permission denied`, and the runner could not remove its run,
`<run>: list: Permission denied`. Both are a listing. `hello.run` failed
too, as a start; it is not this cause (below).

## Who owns what

rustc-test is one process. rustc, rust-lld and cargo run in it as
libraries, and its threads are one owner to vfs, the process. The kernel
roots it at its run, `/tmp/rustc/<boot>.<n>`. It makes the run, unpacks the
toolchain under `<run>/tool`, writes `out/hello` and vendors the crates of
ripgrep: every entry of the run is its own, and no other process writes
there before the failures. A program it starts runs below `<run>/child/<k>`,
rooted there. A listing asks no owner and no mode, so neither decided this.

## The cause

LIST takes a directory since the tree list page: the handler normalizes
its path
([`list.rs:65`](../userland/capsule_vfs/src/server/handlers/list.rs#L65 "normalize(prefix)")),
and a whole-path listing of a tree past `MAX_LIST_BYTES` comes back full,
short of some children. The C library then narrowed it as it narrowed the
string prefix LIST once took, one character more each time: `<dir>/.` read
as `<dir>`, full again, then `<dir>/..`. A path with `..` does not
normalize
([`normalize.rs:30`](../userland/capsule_vfs/src/server/handlers/path/normalize.rs#L30 "part == \"..\"")),
so the root gate of a rooted caller refuses it
([`rooted.rs:69`](../userland/capsule_vfs/src/server/fs_gate/rooted.rs#L69 "inside(root, &p)"),
[`refuse.rs:49`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L49 "root_ask::held")),
EACCES
([`refuse.rs:53`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L53 "EACCES")),
and the whole readdir failed: the walk of the runner
([`tree.rs:32`](../userland/nonos_rustc/drive/tree.rs#L32 "read_dir")) and
the directory source of cargo. The gate is right; the C library asked for
a climb, and narrowing cannot work on a directory at all.

## The fix

- vfs: an optional flags byte after the path, `LIST_CHILDREN`
  ([`userland/capsule_vfs/src/protocol/types.rs:98`](../userland/capsule_vfs/src/protocol/types.rs#L98 "LIST_CHILDREN")),
  and an optional name after it
  ([`userland/capsule_vfs/src/server/handlers/list.rs:108`](../userland/capsule_vfs/src/server/handlers/list.rs#L108 "fn asked")),
  answered by the children of the directory alone
  ([`children.rs:40`](../userland/capsule_vfs/src/store/fdtable/children.rs#L40 "children")):
  once each, in byte order, after that name, a name at or before it never
  kept, so a page costs nothing for the children before it
  ([`userland/capsule_vfs/src/store/fdtable/children.rs:92`](../userland/capsule_vfs/src/store/fdtable/children.rs#L92 "name <= a")),
  stopping at the first that does not fit, never skipping it
  ([`children.rs:97`](../userland/capsule_vfs/src/store/fdtable/children.rs#L97 "break")).
  A directory of the package drive pages the same, from the paths of the
  drive
  ([`children.rs:52`](../userland/capsule_vfs/src/store/fdtable/children.rs#L52 "each_below")):
  its whole-path listing stops at the cap as any other does.
  Without the flag the answer is as before, for every other client.
- `abi/services.toml`: LIST and `vfs.list_flags`.
- The C library reads a directory by its children
  ([`userland/nonos_musl/overlay/src/nonos/fd.c:776`](../userland/nonos_musl/overlay/src/nonos/fd.c#L776 "list_dir")),
  again after the last child of a full page
  ([`userland/nonos_musl/overlay/src/nonos/fd.c:767`](../userland/nonos_musl/overlay/src/nonos/fd.c#L767 "LIST_FULL")),
  and stops on a page with no new child and room to spare. A full page
  with no new child left children out, from a store without pages or one
  that ignores the name, or after a name with a NUL in it cut the cursor
  short: EIO, never a short listing
  ([`userland/nonos_musl/overlay/src/nonos/fd.c:872`](../userland/nonos_musl/overlay/src/nonos/fd.c#L872 "EIO")).
  A directory of 255 bytes has no length byte for `<dir>/`, which went as
  0: ENAMETOOLONG before any LIST
  ([`userland/nonos_musl/overlay/src/nonos/fd.c:745`](../userland/nonos_musl/overlay/src/nonos/fd.c#L745 "ENAMETOOLONG")).
  It never narrows a path, so it never asks for `<dir>/..`.

## Why the isolation holds

No gate changes. The flag and the name lie past the path, and the gates
read the path alone, so a children ask is held as any LIST of that
directory: the root gate, then the tool tree gate, the run inside its own
root
([`tool_tree.rs:87`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L87 "inside(&root, path)")).
The run and every process it starts, each rooted inside the run, list
what their roots hold; a process rooted elsewhere, an unrooted one and
the client of the kernel acting for one are refused, ENOENT. The children
come from the nodes a listing may show
([`userland/capsule_vfs/src/store/fdtable/children.rs:65`](../userland/capsule_vfs/src/store/fdtable/children.rs#L65 "self.shown")),
which leave the guarded and owned trees out unless the walk starts inside
one
([`shown.rs:40`](../userland/capsule_vfs/src/store/fdtable/shown.rs#L40 "hidden")),
and the private scratch of another process is left out too
([`userland/capsule_vfs/src/store/fdtable/children.rs:69`](../userland/capsule_vfs/src/store/fdtable/children.rs#L69 "PRIVATE")).
Every entry is a shown name or a directory above one, and those trees
hold all that is below them, so no entry is in one. The handler pass that
stripped them from the reply again never had one to drop, and is gone; a
test through the handler holds the reply of `/` to no such name.
The name is a sort key of one component, never read as a path.

## hello.run, open

`hello.run` is refused as a start, not a listing. Nothing in vfs or the C
library asks a mode, an owner or an execute bit to start a program: the
parent reads the image inside its own root and hands the kernel its
bytes in the tool form
([`spawn_form.c:105`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L105 "TOOL_FORM")).
The kernel answers that form EACCES in two places alone: no developer
authority enrolled
([`tool_again.rs:87`](../src/security/local_build/tool_again.rs#L87 "ok_or(EACCES)")),
which prints nothing, and a failed install
([`src/syscall/microkernel/proc_spawn/errno.rs:53`](../src/syscall/microkernel/proc_spawn/errno.rs#L53 "Spawn(_)")).
The serial log of boot (d) tells the two apart; neither is in vfs.

## Tests and reverts

- `fs_proofs/src/vfs_children_tests.rs`, through the list handler and the
  gates: the vendor of a run past one listing comes back full and short,
  `<dir>/.` lists the same, `<dir>/..` is refused by the root gate of the
  run (the booted EACCES); the children come whole, page by page, and from
  after a name not stored; the run and the client of the kernel for it are
  served, a child rooted below, an unrooted pid, the holder of the tool
  name, a dead pid and the client for an unrooted pid are not; a flag other
  than `LIST_CHILDREN`, a name with `/`, of the wrong length or empty is
  EINVAL; no listing or children of `/` gives a guarded or owned name.
- `fs_proofs/src/vfs_store/children_tests.rs`, the store: pages of 700
  bytes miss no child and give none twice; the children of `/`, `/docs` and
  `/linux-private` for two viewers are what the whole-path listing shows,
  cut to children, a name over 255 bytes left out of both, and `/docsX`
  beside `/docs` is no child of it. `fs_proofs/src/vfs_store/children_pkg_tests.rs`:
  a drive directory of 86 KiB of names comes whole in two pages, its
  whole-path listing short; `/pkg` and its own children, `bin2` no child of
  `bin`, and `/pkg` a child of `/` but not after `pkg`.
- `nonos_musl/test/fake/list_tests.c`: 2000 children, half directories,
  read whole in two or three calls and none twice; a store without pages,
  and one that pages but ignores the name, fail EIO in two calls; a
  255-byte directory is ENAMETOOLONG with no LIST. Reverts in
  `reverts_list.py` and `reverts.py` (`list-narrowed`, `list-children-flag`,
  `list-after`, `list-pages`, `list-no-progress`, `list-full-no-progress`,
  `list-name-long`, `list-children`) are each caught.
- Twenty-one vfs reverts planted, each caught, the file put back after
  each: the stop, the cursor at and before the name, the private filter,
  the shown nodes, both directory marks, the `/pkg` branch, its whole
  listing and its cursor, the `/pkg` child of `/` and its cursor, the whole
  component in the store and in the drive, the length check, the four name
  and flag checks, the children answer, and the root gate on `..`.
