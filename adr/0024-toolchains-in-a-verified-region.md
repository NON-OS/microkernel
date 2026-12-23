# ADR 0024: the toolchains in a verified read-only region

**Status:** proposed, 2026-12-21. A first security review rejected the
first draft; a second and a third accepted this one with conditions, each
met on these pages ([review](0024-toolchains-in-a-verified-region-review.md)).
A change to trust paths (spawn, the vfs gate, roots, the block layer, new
kernel calls). Nothing here is built.

| Page | What it holds |
|---|---|
| this page | the context, the decision, why this one, the consequences |
| [format](0024-toolchains-in-a-verified-region-format.md) | the bundle, its chunk hashes and its root |
| [region](0024-toolchains-in-a-verified-region-region.md) | where the bundles sit on a stick and an installed disk, and how they get there |
| [trust](0024-toolchains-in-a-verified-region-trust.md) | what is checked, where, against what; the kernel call; the start route |
| [marks](0024-toolchains-in-a-verified-region-marks.md) | who may read the region, and how the kernel marks and clears them |
| [copy](0024-toolchains-in-a-verified-region-copy.md) | how an installer writes the region (T6): by which process, what is checked, what fails closed |
| [layout](0024-toolchains-in-a-verified-region-layout.md) | the tools partition of an installed disk (T6b): where it sits, the table, install, update and removal |
| [install](0024-toolchains-in-a-verified-region-install.md) | both installers with the gate and the copy (T6c), and the disk checked under every write |
| [update](0024-toolchains-in-a-verified-region-update.md) | the tools partition under an update (T6d): rewritten or its list cleared before the ESP |
| [plan](0024-toolchains-in-a-verified-region-plan.md) | the units in order, the tests of each, what belongs to the owner |
| [review](0024-toolchains-in-a-verified-region-review.md) | each finding of both reviews and where it is met |
| [start](0024-toolchains-in-a-verified-region-start.md) | the amendment for T8, accepted with conditions, not built: the release route that starts a program from a bundle by name |

## Context

Every language builds for NONOS against its own C library, and each ships
today only as a development test capsule built into the kernel. No place an
image holds programs takes a toolchain:

| Place | Bound | Where |
|---|---|---|
| the kernel file | 512 MiB with every capsule in it | [`constants.rs:128`](../nonos-bootloader/src/loader/types/constants.rs#L128 "MAX_KERNEL_SIZE") |
| the store | 512 entries, 96 MiB loaded into the heap of vfs | [`container.rs:41`](../userland/nonos_disk_map/src/container.rs#L41 "MAX_ENTRIES"), [`container.rs:50`](../userland/nonos_disk_map/src/container.rs#L50 "MAX_TOTAL_BYTES") |
| one started image | 16 MiB | [`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX") |
| the imports of the plan | copied onto the volume, into RAM on a live boot, none on an installed disk | [review](0024-toolchains-in-a-verified-region-review.md), findings 2 to 4 |

The Go compiler alone is 29 815 076 bytes; clang with lld is estimated past
64 MB ([ADR 0006](0006-clang-lld-image-bound.md)); a Rust sysroot is
thousands of files.

## Decision

The toolchains sit in one read-only partition, `NONOS-TOOLS`, read in
place, every chunk checked by the kernel against roots built into it.

1. **Bytes apart from signatures.** A bundle holds the programs and the
   data of one toolchain and nothing signed: no certificate, manifest or
   trailer, so no seal and no enrollment changes a bundle. The signed
   files of each program stay in the store, where they are small.
2. **Roots in the kernel.** Every byte of a bundle, header and table
   included, lies in a 64 KiB chunk with its own hash, and the root is
   BLAKE3 over the fixed sizes and those hashes
   ([format](0024-toolchains-in-a-verified-region-format.md)). The build
   writes a record per bundle (name, root, sizes) into a records file,
   committed and published with the release, and the kernel keeps it; it
   is outside the sealed trust set, so a new toolchain needs no reseal.
3. **One narrow read.** A new call, `MkToolchainRead(bundle, offset, len)`,
   checks every chunk it touches and copies out only checked bytes, from a
   buffer no driver reaches. Only vfs and the installer may make it, by a
   check of the pid the kernel spawned from its own image; vfs gains no
   FileSystem and no StoreWrite.
4. **Served read only.** vfs serves `/toolchains/<name>` from that call,
   `/toolchains` a read-only root beside `/capsules`
   ([`is_read_only.rs:21`](../userland/capsule_vfs/src/server/handlers/path/is_read_only.rs#L21 "READ_ONLY_ROOTS")).
5. **The same region live and installed.** The image carries the partition;
   the installer copies it to the disk it installs, block for block, and the
   kernel checks it there the same way
   ([region](0024-toolchains-in-a-verified-region-region.md)).

The route that starts a program from a bundle by name, on a release, is its
own amendment with its own review ([start](0024-toolchains-in-a-verified-region-start.md));
this ADR builds everything up to it and says so.

## Why this one

The kernel checks every byte a compiler reads against a root it was built
with, so a swapped sysroot, header or rlib is refused at the read, not
trusted as data. Nothing is copied, so a live boot spends no RAM on a
compiler until one runs, and nothing is hashed until a bundle is first
opened. No import right, name or record is involved, so no holder of
those rights can squat or swap a toolchain. A bundle changes only when its
toolchain changes, never with a seal.

Rejected: imports of the plan (the review), the store and the kernel (their
bounds, paid every boot), a packages drive (a second disk, and Linux
programs).

## Consequences

- The ISO, which has no partition table of this shape, and a stick the
  kernel cannot drive carry no toolchain; they boot as today.
- The kernel image grows by 80 bytes a bundle, and a release that changes a
  toolchain rebuilds the kernel, as a change of any capsule does today.
- An installed disk gives the partition the ceiling of the build out of
  the data volume; a later release past that ceiling needs a new install.
- An update cut off while it rewrites the region serves no toolchain until
  it is run again; the boot is not affected.
- A program a person builds with a compiler from a bundle starts by the
  local form, which a release Terminal does not hold; the
  [start](0024-toolchains-in-a-verified-region-start-bounds.md#the-local-form)
  amendment keeps it refused on a release and says why.
