# ADR 0006: the private root of a tool, the roots of its children, and their number

Part of [ADR 0006](0006-clang-lld-image-bound.md), status proposed,
revised after the second security review, for a third review. It meets
conditions 1, 9 and 10 of the [third review](0006-clang-lld-image-bound-review-3.md)
and replaces the shared root of the first revision.

## Why a shared root is not enough

The first revision held cc-test to `/tmp/cc`. That kept the children of
the tool in; it kept no one out. vfs makes one shared `/tmp`
([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")),
a sender with no root reaches the whole store
([`root_ask.rs:47`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L47 "Ok(None) => true")),
and many programs hold FileSystem with no root, the tools among them
([`spec.rs:76`](../src/userspace/tool_capsules/spec.rs#L76 "SANDBOX_CAPS")).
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

1. **An owned tree per tool.** `/tmp/cc` and `/tmp/rustc` join the owned
   trees of the store
   ([`trees.rs:36`](../userland/capsule_vfs/src/store/owned/trees.rs#L36 "OWNED")),
   owned by the service name and port of the tool, `tool.cc-test` on
   5262 and `tool.rustc-test` on 5264, as the registry entry names them
   ([`lang_tests.rs:87`](../src/userspace/tool_capsules/lang_tests.rs#L87 "tool.cc-test")).
   The gate ([`owned.rs:28`](../userland/capsule_vfs/src/server/fs_gate/owned.rs#L28 "owns"))
   admits the owner and, for a tool tree alone, a sender whose root, as
   the kernel answers it, lies inside the tree. Every other caller,
   whatever it holds, is told the path does not exist: ENOENT. vfs makes
   the two trees at seed, so no other program can make them first. The
   list of tool trees is a constant built in with no feature, in vfs and
   in the kernel alike.
2. **A root per run.** The kernel roots each start of the tool at
   `<tree>/<boot>.<n>`, where `<boot>` is drawn at random at boot and `<n>`
   counts the tool starts of the boot, and writes it with the tool mark
   before the pid is queued. The tool makes that directory first, unpacks
   the toolchain it carries there, and reaches no other run. The narrowing
   by the root of the caller that the first revision put at `MkToolRun`
   is dropped: a rooted caller is refused `MkToolRun`, so it narrowed
   nothing.
3. **Only a tool roots a process in a tool tree.** `narrow_root`
   ([`rules_path.rs:68`](../src/security/local_build/rules_path.rs#L68 "narrow_root"))
   refuses, EINVAL, an asked root inside a tool tree for any caller whose
   own root is not inside it. So a sender rooted inside a tool tree is
   the tool or a child of that run, and the development Terminal cannot
   start a local build rooted there.

## The roots of the children (condition 9)

The tool keeps the toolchain, the sysroot and the sources it builds from
under `<run>/tool/`, and asks each child a root of its own under
`<run>/child/`: a test program at `child/<k>`, a build script at the
directory of its unit, holding a copy of its sources and its `OUT_DIR`.
The tool form refuses EINVAL an asked root that is not strictly below
`<run>/child/`. A child cannot reach the pack, the sysroot or another
unit, and the asked caps stay within `LOCAL_CEILING`.

## The number of children (condition 10)

A tool holds at most `TOOL_CHILDREN` = 4 live children, against
`MAX_LIVE_CHILDREN` = 64 for any other parent
([`child_bounds.rs:24`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L24 "MAX_LIVE_CHILDREN")):
a fifth start is EAGAIN, counted afresh from the process table as
`child_limits.rs` counts the 64 today
([`child_limits.rs:32`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L32 "live_children")).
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
| `fs_proofs/src/vfs_tool_tree_tests.rs`, beside `vfs_owned_tests.rs` | an unrooted sender, and one rooted outside the tree, get ENOENT for every op under `/tmp/cc`; a sender rooted inside its run reaches it |
| `kernel_proofs/src/process/local_build/tool_root_tests.rs` | `narrow_root` refuses a root in a tool tree to any caller not rooted there; the tool form refuses a root not below `child/` |
| a step `run.plant` of `userland/nonos_llvm/test/cc-test.steps` | booted: an unrelated FileSystem program writes `/tmp/cc/...` during a run and gets ENOENT; the planted ELF never starts, and no `[TOOL-START]` line names its measurement |
| a step `run.child` of the same file | booted: a child that writes into `<run>/tool/` gets ENOENT; a fifth live child is EAGAIN, and an unrelated program still verifies a capsule |
