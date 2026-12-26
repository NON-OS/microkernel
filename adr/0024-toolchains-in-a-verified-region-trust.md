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
   ([`build_baked_trust_rule.rs:22`](../build_baked_trust_rule.rs#L22 "TEST_TRUST"))
   and publishes the file with its roots
   ([`nonos-verify/src/release.rs:22`](../nonos-verify/src/release.rs#L22 "ROOTS")).

The order is bundles, records, seal and enrollment, kernel; there is no
cycle. A change of toolchain is a new kernel, updated as any other.

## The marks

Who may read the region, and how the kernel marks and clears them, is
[marks](0024-toolchains-in-a-verified-region-marks.md).

## The calls

`MkToolchainList(index)` gives the name, the root and the body length of
the bundle at `index` among those whose record and list entry hold, or
ENOENT past the last. vfs compares the root a part names with the root the
kernel gives for it.

`MkToolchainRead(bundle, offset, len, buf)` reads at most 1 MiB of the body
of a bundle from `offset`, and answers `len`:

1. The caller holds a mark; `bundle` is an index `MkToolchainList` answers,
   and the range lies inside its body. Otherwise EPERM, ENOENT or EINVAL:
   a range past the body is refused whole, never read short. The whole of
   `buf` is checked writable before anything is read (EFAULT).
2. On the first read of a bundle the kernel reads its chunk hashes, as many
   as its baked body length makes. It hashes them as a stream with the
   baked fields and compares the root. It allocates nothing before the
   sizes are known from the record, and holds the hashes for the boot
   after they match. A mismatch refuses the bundle for the boot. One
   thread reads them at a time; another gets EAGAIN, so the buffer is
   allocated once. The claim of a thread that dies is given back at its
   death, and a caller finding the claimant gone takes it over.
3. Each 64 KiB chunk the range touches comes from a bounded kernel cache
   of checked chunks, or is read from the disk. The driver lands it in a
   bounce buffer, and the kernel copies it into a buffer that no driver
   reaches: no IOMMU mapping, no lend. It hashes the chunk there,
   compares it with its hash, and copies out of that same buffer, so
   nothing changes the bytes between the check and the copy. The hash runs
   before the lock of the cache is taken. A mismatch refuses the bundle.
4. Shootdowns are served between chunks, as the data feed serves them
   ([`src/syscall/microkernel/data/feed.rs:56`](../src/syscall/microkernel/data/feed.rs#L56 "serve_shootdowns")).

A refused bundle answers EBADMSG for the rest of the boot; the other
bundles are still served. A failed read of the disk answers EIO and may be
tried again.

The cache is kernel memory: 16 checked chunks, 1 MiB, the oldest dropped
first. A refused bundle loses every chunk it had. Chunk hashes stay for the
boot; the build sums them and fails past 4 MiB, a region at the ceiling
holding 3 MiB of them.

vfs keeps its capabilities: no FileSystem, StoreWrite, import or record.

## The write refusal

Who may write the region through the kernel, no caller, is in
[marks](0024-toolchains-in-a-verified-region-marks.md#the-write-refusal).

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
release route that does this is the [start](0024-toolchains-in-a-verified-region-start.md)
amendment, and it must carry:

- a release table of the manifests that may start this way, baked into the
  kernel, and a `TOOL_TREES` row per program
  ([`tool_trees.rs:35`](../src/security/local_build/tool_trees.rs#L35 "TOOL_TREES"));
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
| a write aimed at the region by a client | refused | the one disk write of the kernel, for every caller |
| a write by a driver, which owns its device | EIO on the next read | the chunk check |
| a capsule of the vfs namespace loaded later | EPERM | the mark set for the pid the kernel spawned |
| a compiler fed hostile source | what its caps allow | its manifest and the ceiling |
