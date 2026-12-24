# ADR 0006: the private root of a tool, the roots of its children, and their number

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review. It meets
conditions 1, 9 and 10 of the [third review](0006-clang-lld-image-bound-review-3.md)
and replaces the shared root of the first revision.

## Why a shared root is not enough

The first revision held cc-test to `/tmp/cc`. That kept the children of
the tool in; it kept no one out. vfs makes one shared `/tmp`
([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")),
a sender with no root reaches the whole store
([`caller_root.rs:78`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L78 "CallerRoot::Unrooted => true")),
and many programs hold FileSystem with no root, the tools among them
([`src/userspace/tool_capsules/spec.rs:88`](../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS")).
cc-test writes the toolchain it carries, the sources and its outputs
there ([`Capsule.mk:26`](../userland/capsule_cc_test/Capsule.mk#L26 "/tmp/cc")).
So any such program could replace a test binary, the sysroot or a source
between unpack, link and run, and cc-test would start those bytes as a
build of this machine. The children stay held to `LOCAL_CEILING`, to the
peers of a local build
([`peers.rs:36`](../src/services/registry/peers.rs#L36 "LOCAL_PEERS"))
and to the root, so nothing is escalated, but the attribution of the
start and the consent behind it would be false, and clang would parse
input of the choosing of another program.

## The rule

1. **A tree per tool, with no owner.** `/tmp/cc` and `/tmp/rustc` join
   the owned trees of the store
   ([`trees.rs:36`](../userland/capsule_vfs/src/store/owned/trees.rs#L36 "OWNED"))
   as tool trees. The gate keeps its name-owner clause
   ([`owned.rs:31`](../userland/capsule_vfs/src/server/fs_gate/owned.rs#L31 "owns"))
   for the other trees alone. For a tool tree it admits only a sender
   whose root, as the kernel answers it, lies inside the tree, and the
   client of the kernel (0) acting for such a pid
   ([`reach.rs:88`](../userland/capsule_vfs/src/server/fs_gate/reach.rs#L88 "caller_of"))
   held to the root of that named pid. vfs held sender 0 to no root then;
   since [sender 0](0006-clang-lld-image-bound-root-sender-zero.md) it holds it on every request ([`caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "within")),
   so for a tool tree the gate asks the root of the named pid and admits
   a path inside it alone: a request made for a child of one run reaches
   no other run. Holding `tool.cc-test` on 5262 reaches nothing, and only
   the registered tool takes that name: the names check of the signed form
   ([`child.rs:47`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L47 "names::check"))
   refuses, EPERM, the service and reply names of a tool tree, so an
   unrooted copy of cc-test neither owns the tree nor holds the endpoint
   the next `MkToolRun` registers (T1 of the
   [fourth review](0006-clang-lld-image-bound-review-4.md)). Every other
   caller, whatever it holds, is told the path does not exist: ENOENT.
   vfs makes the two trees at seed, so no other program makes them
   first. The list of tool trees is a constant built in with no feature,
   in vfs and in the kernel alike.
2. **A root per run.** The kernel roots each start of the tool at
   `<tree>/<boot>.<n>`, where `<boot>` is drawn at random at boot and `<n>`
   counts the tool starts of the boot, and writes it with the tool mark
   before the pid is queued. The tool makes that directory first, by an
   exclusive create, and ends before it reads or starts anything when
   the create fails, EEXIST included, so no run uses a directory that
   existed before it; it then unpacks the toolchain it carries there and
   reaches no other run. The narrowing
   by the root of the caller that the first revision put at `MkToolRun`
   is dropped: a rooted caller is refused `MkToolRun`, so it narrowed
   nothing.
3. **Only a tool roots a process in a tool tree.** `narrow_root`
   ([`rules_path.rs:71`](../src/security/local_build/rules_path.rs#L71 "narrow_root"))
   refuses, EINVAL, an asked root inside a tool tree for any caller whose
   own root is not inside it. So a sender rooted inside a tool tree is
   the tool or a child of that run, and the development Terminal cannot
   start a local build rooted there.

## The roots of the children (condition 9)

The tool keeps the toolchain, the sysroot and the sources it builds from
under `<run>/tool/`, and asks each child a root of its own under
`<run>/child/`: a test program at `child/<k>`, a build script at its unit
directory below `child/cargo/`, holding its `OUT_DIR` and a copy `pkg/`.
The tool form refuses EINVAL an asked root that is not strictly below
`<run>/child/`. A child cannot reach the pack, the sysroot or another
unit, and the asked caps stay within `LOCAL_CEILING`. Nor can it reach
them through the directives of a build script, which rustc-test filters
([rustc](0006-clang-lld-image-bound-rustc.md), T3).

## The data volume (T2)

`MkDataRead`, the import read and the data stat refuse only a local build
([`read.rs:42`](../src/syscall/microkernel/data/read.rs#L42 "current_is_local_build"),
[`import_read.rs:38`](../src/syscall/microkernel/data/import_read.rs#L38 "current_is_local_build"),
[`stat.rs:27`](../src/syscall/microkernel/data/stat.rs#L27 "current_is_local_build")),
and the one setter of a root today sets `local_build` too
([`mark_local_build`](../src/process/core/local_build.rs#L54 "mark_local_build")).
The tool is not marked `local_build`: the three calls refuse, EPERM, a
caller that is `rooted(pid)` as well, so a rooted tool reads nothing of
the data volume outside its root (`rooted` as the
[routes](0006-clang-lld-image-bound-routes.md) page defines it; T2 of the
[fourth review](0006-clang-lld-image-bound-review-4.md)).

## The number of children (condition 10)

A tool holds at most `TOOL_CHILDREN` = 4 live children, against
`MAX_LIVE_CHILDREN` = 64 for any other parent
([`child_bounds.rs:23`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN")):
a fifth start is EAGAIN, counted afresh from the process table as
`child_limits.rs` counts the 64 today
([`child_limits.rs:89`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L89 "live_children")).
In the first release this count is the whole bound: ADR 0004 stages
only the `MkCapsuleLoad` calls of the installer, so a tool-form
`MkProcSpawn` keeps the path of today, its image held to 16 MiB
as today, and is in no stage books. When a later record moves
`MkProcSpawn` into the books, each child of a tool is charged to the
account of the tool in the spawn class, since the tool holds
ProcessSpawn and not SpawnWindow
([bounds](0004-spawn-image-staged-in-frames-bounds.md)): the four
together then hold at most the 8 spawn entries of that one account, of
the 52, and one rate.

## Tests

| New test | What it proves |
|---|---|
| `fs_proofs/src/vfs_tool_tree_tests.rs`, beside `vfs_owned_tests.rs` | an unrooted sender, one rooted outside the tree, and a pid that holds the registry name `tool.cc-test` on 5262 unrooted, get ENOENT for every op under `/tmp/cc`; a sender rooted inside its run reaches it; sender 0 acting for a child of run A is refused under run B and under `<A>/tool/`, EACCES from the rooted gate, and reaches the root of that child |
| `kernel_proofs/src/process/local_build/tool_root_tests.rs` | `narrow_root` refuses a root in a tool tree to any caller not rooted there; the tool form refuses a root not below `child/`; the names check refuses `tool.cc-test` and `tool.rustc-test` and their reply names to the signed form |
| a step `run.plant` of `userland/nonos_llvm/test/cc-test.steps` | booted: an unrelated FileSystem program writes `/tmp/cc/...` during a run and gets ENOENT; the planted ELF never starts, and no `[TOOL-START]` line names its measurement |
| a step `run.preplant` of the same file | booted: a dev-sealed cc-test started by the signed form from the Terminal is refused EPERM, and a FileSystem program gets ENOENT on mkdir and on list of `/tmp/cc`; a run whose directory already exists ends with no `[TOOL-START]` line; the next `MkToolRun` registers its endpoint |
| a step `run.child` of the same file | booted: a child that writes into `<run>/tool/` gets ENOENT; a fifth live child is EAGAIN, and an unrelated program still verifies a capsule |
