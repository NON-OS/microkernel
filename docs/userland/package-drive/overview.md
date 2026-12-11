# Package drive: overview

## What it is

The package store on a NONOS disk is loaded into memory whole by the vfs, and
it holds at most 16 MiB. A Rust toolchain is 1.8 GB, and a model is tens of
gigabytes. A package drive holds such a tree on a drive of its own, read-only,
and is read in pieces: a reader reads the bytes it needs and checks each
64 KiB chunk before using any byte of it.

A drive has a **role**, written in its header:

- **packages** (1): a tree mounted by path, such as a toolchain under
  `/pkg`. This is what A2.2 needs to run `rustc` and `cargo` on a booted
  image.
- **models** (2): model files, which `engine.tide` opens by the SHA-256 its
  catalogue pins.

A reader finds a drive by its role, not by the slot or bus it sits on.

## What checks what

The kernel reads sectors and checks nothing. Every check is that of the reader,
against the header:

1. the header signed part names the BLAKE3 of the entry table and of the
   group list;
2. the group list names each group of 2048 chunk digests;
3. each chunk digest names its 64 KiB chunk.

A changed byte anywhere on the drive is refused at the level that holds it,
the first time it is read (`userland/nonos_pkg_drive/tests/roundtrip.rs`,
`a_flipped_byte_is_refused_where_it_lies`).

## Where it sits

| Part | Place | State |
|---|---|---|
| Format, checks and lookups | `userland/nonos_pkg_drive` (no_std) | built, tested |
| Image writer | `userland/nonos_pkg_drive`, feature `pack` | built, tested |
| Packing tool | `tools/nonos-drive-pack` | built, tested |
| Header signatures and the floor of the serial | `userland/nonos_pkg_drive/src/sig.rs` | built, tested; the reader keys and floor are open |
| The kernel read of a drive found by its role, its header checked when kept | `MkDriveRead`, `src/hardware/block_device` | built |
| The reader: open, cached and streamed reads over any sector read | `userland/nonos_pkg_drive/src/reader` | built, tested on a device in memory |
| The read-only mount: stat, handles, links, listing | `userland/nonos_pkg_drive/src/mount` | built, tested |
| `/pkg` in the vfs over the kernel read | `userland/capsule_vfs/src/pkg` | built, host-tested (`fs_proofs`); the vfs `DrivePackages` right is not yet in its manifest |
| `engine.tide` direct reads from a models drive | `userland/capsule_tide/src/direct` | open |
| The Linux personality paths into the mount | `userland/capsule_linux` | open |

The release gate it serves is A2.2 in
[docs/release/0.9.4-gates.md](../../release/0.9.4-gates.md): `rustc -vV`,
then `cargo build` of a hello world, on a booted image.

## What it is not

A package drive is never written by NONOS: no call writes to it, and the
packer runs on a host. It is not the data volume, whose bytes are encrypted;
the bytes of a drive are plaintext, and their integrity comes from the digest tree.
The digest tree shows that the drive is unchanged since its header was
written. Who wrote it is the two signatures of the header (`sig::verify`), and the
the floor of serial keeps an older signed image out.
