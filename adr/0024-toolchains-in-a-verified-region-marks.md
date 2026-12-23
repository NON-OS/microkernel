# ADR 0024, marks: who may read the region, and who may write it

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.
The calls these marks admit are in
[trust](0024-toolchains-in-a-verified-region-trust.md).

Two kinds of process may read the region:

- vfs, by one kernel-wide mark: the pid of the vfs capsule the kernel
  spawned last
  ([`marks.rs:31`](../src/fs/toolchains/marks.rs#L31 "VFS_READER")).
  `spawn_vfs_capsule` asks for it in the start of its verified spawn
  ([`spawn.rs:79`](../src/fs/vfs_capsule/spawn.rs#L79 "ToolchainReader::vfs")),
  and the install writes it before the pid first runs
  ([`tool_finish.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L49 "start.toolchains")),
  so its first call finds it. A respawn moves it to the new pid. It is
  cleared when that pid dies, at reap
  ([`src/process/exit/forget.rs:40`](../src/process/exit/forget.rs#L40 "forget_reader")),
  and again when the pid is handed out anew
  ([`purge.rs:26`](../src/process/exit/purge.rs#L26 "forget_reader")),
  so a recycled pid never carries it. It is not taken from a namespace
  record, which any later capsule of the same namespace would share. It is
  kept apart from the lifecycle record of vfs
  ([`state.rs:24`](../src/fs/vfs_capsule/state.rs#L24 "set_alive")): that
  record is written after the spawn returns, by the lifecycle code every
  capsule shares, and `is_alive` clears it on its own reading; the mark must
  stand before the first run and be cleared by the kernel alone;
- the two installers that write a disk, the window and the command line,
  by the check the kernel already makes for them: the pid it recorded at
  their embedded spawn, still alive, whose measurement is its own BLAKE3
  of that embedded image
  ([`identity.rs:67`](../src/userspace/capsule_install/identity.rs#L67 "installer_measurement")),
  and in the system spawn tier, as `MkTpmOwner` asks. Both are asked of the
  thread group leader of the caller, the pid the spawn recorded. The right
  lasts the life of that process.

No `MkCapsuleLoad` gives either, whatever its manifest or name. Any other
caller is EPERM.

## The write refusal

The one kernel call that writes a disk refuses, with AccessDenied and
before the driver sees it, every write that touches the tools partition
of the kept disk ([`write.rs:34`](../src/hardware/block_device/write.rs#L34 "touches")).
No caller is let through, the installers included: they write the disk
they install through the block driver service, as they write every other
partition, never through this call, and the region they copy goes to a
target that is not the kept disk (T6,
[copy](0024-toolchains-in-a-verified-region-copy.md)). So the
refusal stands for every process after an install as before it. The driver
write calls are visible only inside the hardware module. The guard keeps the
region available; the integrity of what is served is the chunk check. A
driver capsule owns its device and is not held by the guard: its writes
fail the chunk check. A disk with no single tools partition has no guard,
and nothing is served from it.
