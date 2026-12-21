# ADR 0024, trust: what is checked, where, against what

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.

## At build

1. Each toolchain is built for NONOS. Its programs are stripped, each is
   run through the native check, and all are packed into its bundle with no
   signed file in it. The packer writes the root.
2. The seal signs each program of a bundle as a capsule, as it signs any
   other, with its manifest binding the hash of the program. Its
   certificate, manifest and trailer go into the store. The seal refuses a
   program whose ELF is not, byte for byte, the file at its path in the
   bundle.
3. The packer writes the records file (name, root, body length, table
   length a bundle, sorted; empty when none ships), committed in the tree
   beside the sealed trust set, so a toolchain change needs no reseal.
4. The kernel keeps it whole in `.rodata`, read through `black_box` as the
   policy root is; the build checks it with the parser of the packer. A
   development build may name another file in `NONOS_TOOLCHAIN_RECORDS`; a
   release refuses that as it refuses trust named at build time
   ([`build_baked_trust_rule.rs:21`](../build_baked_trust_rule.rs#L21 "TEST_TRUST"))
   and publishes the file with its roots
   ([`release.rs:23`](../nonos-verify/src/release.rs#L23 "ROOTS")).

The order is bundles, records, seal and enrollment, kernel; there is no
cycle. A change of toolchain is a new kernel, updated as any other.

## The marks

Two kinds of process may read the region:

- vfs, by a mark the kernel sets in its process record in
  `spawn_vfs_capsule`, for the pid the verified spawn returns
  ([`spawn.rs:76`](../src/fs/vfs_capsule/spawn.rs#L76 "spawn_verified")),
  and clears when it dies, so a recycled pid never carries it. It is not
  taken from a namespace record, which any later capsule of the same
  namespace would share;
- the two installers that write a disk, the window and the command line,
  by the check the kernel already makes for them: the pid it recorded at
  their embedded spawn, still alive, whose measurement is its own BLAKE3
  of that embedded image
  ([`identity.rs:67`](../src/userspace/capsule_install/identity.rs#L67 "installer_measurement")).
  The right lasts the life of that process.

No `MkCapsuleLoad` gives either, whatever its manifest or name. Any other
caller is EPERM.

## The calls

`MkToolchainList(index)` gives the name, the root and the body length of
the bundle at `index` among those whose record and list entry hold, or
ENOENT past the last. vfs compares the root a part names with the root the
kernel gives for it.

`MkToolchainRead(bundle, offset, len, buf)` reads at most 1 MiB of the body
of a bundle from `offset`:

1. The caller holds a mark; the bundle is one `MkToolchainList` names, and
   the range lies inside its body. Otherwise EPERM, ENOENT or EINVAL.
2. On the first read of a bundle the kernel reads its chunk hashes, as many
   as its baked body length makes. It hashes them as a stream with the
   baked fields and compares the root. It allocates nothing before the
   sizes are known from the record, and holds the hashes for the boot
   after they match. A mismatch refuses the bundle for the boot.
3. Each 64 KiB chunk the range touches comes from a bounded kernel cache
   of checked chunks, or is read from the disk. The driver lands it in a
   bounce buffer, and the kernel copies it into a buffer that no driver
   reaches: no IOMMU mapping, no lend. It hashes the chunk there,
   compares it with its hash, and copies out of that same buffer, so
   nothing changes the bytes between the check and the copy. A mismatch is
   EIO.
4. Shootdowns are served between chunks, as the data feed serves them
   ([`feed.rs:51`](../src/syscall/microkernel/data/feed.rs#L51 "serve_shootdowns")).

The cache is kernel memory, sized to a budget T4 measures. Chunk hashes
stay for the boot; the build sums them and fails past their budget.

vfs keeps its capabilities: no FileSystem, StoreWrite, import or record.

## At serve

vfs lists the bundles at start and mounts each at `/toolchains/<name>`
on its first lookup, so a bundle no one opens is never hashed. It merges
its part as the [format](0024-toolchains-in-a-verified-region-format.md)
says.
At that lookup it reads the table whole through the call, checks it with
the one parser of `userland/nonos_toolchain_bundle`, and holds it while the
bundle is mounted. The build caps each table and the sum of the tables of
all bundles to a vfs heap budget T5 measures, so a mount cannot exhaust
vfs. Every write
under `/toolchains` is EROFS: create, rename, unlink and mkdir, and a
rename or rmdir of `/` that would enclose it.

## At start

A program in a bundle starts only by its certificate, manifest and
trailer from the store, checked by the verified spawn as any capsule is.
Its bytes come from the bundle, and the manifest binds their hash. The
release route that does this is an amendment with its own review, and it
must carry:

- a release table of the manifests that may start this way, baked into the
  kernel, and a `TOOL_TREES` row per program
  ([`tool_trees.rs:32`](../src/security/local_build/tool_trees.rs#L32 "TOOL_TREES"));
- a rule of the rooted gate giving a run read access to
  `/toolchains/<own>` alone
  ([`rooted.rs:53`](../userland/capsule_vfs/src/server/fs_gate/rooted.rs#L53 "within"));
- a bound for the children of `cargo` and `cc` past the 16 MiB of the
  spawn class, or their route through the broker
  ([ADR 0004](0004-spawn-image-staged-in-frames.md));
- the first release of ADR 0004, units C0 to C4, for every image over
  16 MiB.

## What a hostile input can do

| Input | What it does | What stops it |
|---|---|---|
| a region swapped on the disk | nothing served from it | the roots in the kernel |
| a list with a huge size or a wrong start | refused, or the bundle fails its root | sizes taken from the baked records only |
| a table or chunk changed after boot | EIO on its read | the chunk check at every read, the table in the chunks |
| a write aimed at the region by a client | refused | every client write path, outside the installers |
| a write by a driver, which owns its device | EIO on the next read | the chunk check |
| a capsule of the vfs namespace loaded later | EPERM | the mark set for the pid the kernel spawned |
| a compiler fed hostile source | what its caps allow | its manifest and the ceiling |
