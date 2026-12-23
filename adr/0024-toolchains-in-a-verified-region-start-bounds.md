# ADR 0024, start bounds: caps, the broker entry, the local form, the environment

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; not built.

## The caps ceiling

The bound a load asks of its parent waives every bit for a parent that
holds SpawnWindow
([`bound.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L38 "SpawnWindow")),
and the Terminal holds it, so that bound alone bounds nothing here.
`TOOLCHAIN_CEILING` of a new `tool_ceiling.rs` in `src/security/local_build/`,
built in with no feature, is CoreExec, IPC, Memory, FileSystem and Crypto.
Step 13 of the [route](0024-toolchains-in-a-verified-region-start-route.md)
refuses, EPERM with one `[CAP-DENY] toolchain start` line, a manifest whose
required or optional caps hold any bit outside the ceiling and the ambient
set, whatever is asked. It then asks the installed set of the
`strict_missing` rule against the caller
([`bound.rs:48`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L48 "strict_missing")),
with no launcher waiver, for the reason `tool_parent.rs` gives
([`tool_parent.rs:20`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs#L20 "answers 0 for any parent with SpawnWindow")).
The caps no start rule covers are thus never held: SpawnWindow for
`MkSpawnInstance`, AppInstall for `MkAppLaunch` and `MkAppInstall`,
ForeignExec for the foreign exec, fork and spawn calls, ProcessSpawn,
LocalSign and Network. S2 and S3 refuse a row whose manifest declares more,
so a release seal cannot ship one. The install applies the grants of a
workbench member after the mask
([`install_caps.rs:86`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L86 "member_grants")),
so the route passes the ceiling into `MaskIn` and the install takes it from
the installed word and the bound last, after those grants and the boot
profile: a workbench that grants Network installs a bundle program without
it. The ceiling holds on every kernel, with no feature: on a development
kernel a bundle program loses the tool-form children of ADR 0006, which
need ProcessSpawn and LocalSign; the cc-test, rustc-test and go-test tools,
which have no bundle, keep them.

## One broker entry

Today a broker stage comes only through the installer, one at a time, and
an entry is held from the take through the verified spawn and the zeroing
of `finish`. A route that took all four broker entries would leave a shell
launch through the installer ENOMEM at the take
([`flow_take.rs:80`](../src/syscall/microkernel/capsule_load/stage/flow_take.rs#L80 "ERRNO_NOMEM")).
So an entry of the books carries a mark of this route, and every start of
it, root or chain, holds at most one entry in the whole books, `Live` or
`Dying`: step 9 asks it, and step 11 asks it again under the lock of the
books. A second start is EAGAIN before anything is taken; three entries
always stay for the installer. The broker and installer pages of ADR 0004
say so. The cost: two Terminals starting a compiler at once wait on each
other, one stage at a time.

## The local form

A program a person builds starts by the local form, with a tag of
`MkLocalSign`. A release refuses it, and this amendment keeps that. A
release Terminal holds no LocalSign and no ProcessSpawn
([`spawn.rs:61`](../src/userspace/capsule_terminal/spawn.rs#L61 "dev_build_caps")),
and a bundle program holds neither under the ceiling. Admitting the form on
a release would run code no root vouches for, under a consent the release
never asks of the person; this amendment does not design that consent, and
it is an open item for a later record. A build script and a proc macro host
are local builds too, and wait on the same record. So on a release image a
build writes its outputs under the run, and Done of the plan needs that
later record.

## The environment

The rule of the environment page of ADR 0004 holds as on `MkToolRun`. The
caller hands the exported variables and the assignments of the line in
`env`, HOME alone by default; the kernel copies `env` once, parses that
copy, names checked at the boundary, and writes the header in front of the
arguments; an argument blob that begins with a header is EINVAL; no `cwd=`
word. A chain run is handed what its starter gives it, under the same rule.
No environment crosses into a run but what its starter gave.

**The relay gap.** On the installer route the kernel trusts the installer
to relay the args of its sender unchanged
([`load_by_name.rs:82`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L82 "capsule_load")).
This route has no relay: the starter makes the call, and the kernel reads
the environment from the memory of the starter. The gap is closed for
this route and stays on the installer route, which this amendment does not
change: there the sender talks to the installer, and the kernel sees only
the load the installer makes.

## What a hostile input can do

| Input | What it does | What stops it |
|---|---|---|
| any program but the Terminal makes a root start | EPERM, a line | step 3: SpawnWindow and the Terminal holder |
| a run, a local build or its child starts another bundle, or past depth 2 | EPERM | the [chain](0024-toolchains-in-a-verified-region-start-chain.md) rule |
| a manifest of another program or an older seal | EACCES | the hash of the manifest in the row |
| a manifest asking SpawnWindow, AppInstall, ForeignExec, Network | EPERM, and refused at build | the ceiling, with no waiver |
| a certificate or trailer swapped in the store | EACCES | the verified spawn |
| a chunk changed on the disk, before or during the stage | EBADMSG, the bundle refused for the boot | the chunk check, from a buffer no driver reaches |
| a row with a wrong offset | EACCES | the digest of the run against the payload hash |
| an environment past a bound, a planted header | E2BIG, EINVAL | one parse of one copy; the header by the kernel |
| many starts at once | EAGAIN | one entry of the route; one run of a root program; four children a chain |
| the caller killed at any yield | the run freed; at most `READ_HELD_MAX` of heap left by the block transport | records and scratch in the entry; orphan, then the drain ([ends](0024-toolchains-in-a-verified-region-start-ends.md)) |
| a run looping chain starts and killing its stages | EAGAIN for it, EPERM once spent | root starts first; a killed stage spends the chain; the rate |
| the starter killed after the call or in `finish` | the run ends | `ends_with`, set before the block is shared, read by teardown |
| a stage that would empty the cache of vfs | none | `Shelf::judge` puts nothing |
| a run reading another toolchain, or writing its own | EACCES, EROFS | the rooted rule; the read-only gate |
| a compiler fed hostile source | what the ceiling allows | the ceiling, its root |
