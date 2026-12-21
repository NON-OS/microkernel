# Package drive: overview

## What it is

A package drive holds a large tree, such as a toolchain or model files, on a
drive of its own, read-only, and is read in pieces: a reader reads the bytes
it needs and checks each 64 KiB chunk before using any byte of it
([`src/layout.rs:28`](../../../userland/nonos_pkg_drive/src/layout.rs#L28 "CHUNK_BYTES"),
[`reader/read.rs:30`](../../../userland/nonos_pkg_drive/src/reader/read.rs#L30 "read_at")).

A drive has a **role**, written in its header
([`src/header.rs:39`](../../../userland/nonos_pkg_drive/src/header.rs#L39 "Role")):

- **packages** (1): a tree mounted by path, such as a toolchain under
  `/pkg` ([`src/header.rs:41`](../../../userland/nonos_pkg_drive/src/header.rs#L41 "Packages"),
  [`pkg/mod.rs:35`](../../../userland/capsule_vfs/src/pkg/mod.rs#L35 "ROOT")).
- **models** (2): model files, which `engine.tide` opens by the SHA-256 its
  catalogue pins ([`src/header.rs:43`](../../../userland/nonos_pkg_drive/src/header.rs#L43 "Models"),
  [`drive/model.rs:17`](../../../userland/capsule_tide/src/drive/model.rs#L17 "catalogue")).

A reader finds a drive by its role, not by the slot or bus it sits on
([`microkernel/drive_read.rs:17`](../../../src/syscall/microkernel/drive_read.rs#L17 "MkDriveRead")).

## What checks what

The kernel checks the two header signatures against the release anchor when
it keeps a drive ([`data_drive/verify.rs:28`](../../../src/hardware/block_device/data_drive/verify.rs#L28 "signed_by_anchor")),
and checks nothing of the other bytes
([`microkernel/drive_read.rs:21`](../../../src/syscall/microkernel/drive_read.rs#L21 "kernel")). Every other check is
that of the reader, against the header:

1. the header signed part names the BLAKE3 of the entry table and of the
   group list ([`src/table.rs:45`](../../../userland/nonos_pkg_drive/src/table.rs#L45 "check"),
   [`src/groups.rs:37`](../../../userland/nonos_pkg_drive/src/groups.rs#L37 "check"));
2. the group list names each group of 2048 chunk digests
   ([`src/layout.rs:31`](../../../userland/nonos_pkg_drive/src/layout.rs#L31 "GROUP_CHUNKS"),
   [`src/groups.rs:62`](../../../userland/nonos_pkg_drive/src/groups.rs#L62 "group"));
3. each chunk digest names its 64 KiB chunk
   ([`src/groups.rs:89`](../../../userland/nonos_pkg_drive/src/groups.rs#L89 "chunk")).

A changed byte anywhere on the drive is refused at the level that holds it,
the first time it is read
([`tests/roundtrip.rs:82`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L82 "a_flipped_byte_is_refused_where_it_lies")).

## Where it sits

| Part | Place | State |
|---|---|---|
| Format, checks and lookups | `userland/nonos_pkg_drive` (no_std) | built, tested ([`tests/roundtrip.rs:43`](../../../userland/nonos_pkg_drive/tests/roundtrip.rs#L43 "every_file_reads_back_through_the_checks")) |
| Image writer | `userland/nonos_pkg_drive`, feature `pack` | built, tested ([`pack/write.rs:41`](../../../userland/nonos_pkg_drive/src/pack/write.rs#L41 "pack"), [`tests/refusals.rs:34`](../../../userland/nonos_pkg_drive/tests/refusals.rs#L34 "each_broken_rule_is_named")) |
| Packing tool | `tools/nonos-drive-pack` | built, tested ([`tests/tree.rs:38`](../../../tools/nonos-drive-pack/tests/tree.rs#L38 "a_tree_packs_and_reads_back")) |
| Header signatures and the floor of the serial | `userland/nonos_pkg_drive/src/sig.rs` | built, tested; the reader keys and floor are open |
| The kernel read of a drive found by its role, its header checked when kept | `MkDriveRead`, `src/hardware/block_device` | built ([`microkernel/drive_read.rs:30`](../../../src/syscall/microkernel/drive_read.rs#L30 "sys_drive_read"), [`data_drive/mod.rs:75`](../../../src/hardware/block_device/data_drive/mod.rs#L75 "read_drive")) |
| The reader: open, cached and streamed reads over any sector read | `userland/nonos_pkg_drive/src/reader` | built, tested on a device in memory ([`reader/open.rs:59`](../../../userland/nonos_pkg_drive/src/reader/open.rs#L59 "open")) |
| The read-only mount: stat, handles, links, listing | `userland/nonos_pkg_drive/src/mount` | built, tested ([`mount/mod.rs:27`](../../../userland/nonos_pkg_drive/src/mount/mod.rs#L27 "Mount")) |
| `/pkg` in the vfs over the kernel read | `userland/capsule_vfs/src/pkg` | built; the vfs `DrivePackages` right is in its manifest only on a development seal ([`src/fs/vfs_capsule/spawn.rs:48`](../../../src/fs/vfs_capsule/spawn.rs#L48 "dev_drive_packages")) |
| `engine.tide` reads from a models drive | `userland/capsule_tide/src/drive` | built ([`drive/model.rs:34`](../../../userland/capsule_tide/src/drive/model.rs#L34 "Drive")) |
| The Linux personality paths into the mount | `userland/capsule_linux` | built ([`file/root.rs:84`](../../../userland/capsule_linux/src/linux/file/root.rs#L84 "is_pkg")) |

The release gate it serves is A2.2 in
[docs/release/0.9.4-gates.md](../../release/0.9.4-gates.md): native
compilers, among them rustc and cargo ([`release/0.9.4-gates.md:61`](../../release/0.9.4-gates.md#L61 "A2.2")).

## What it is not

A package drive is never written by NONOS: no call writes to it, and the
packer runs on a host ([`data_drive/mod.rs:20`](../../../src/hardware/block_device/data_drive/mod.rs#L20 "write"),
[`src/main.rs:91`](../../../tools/nonos-drive-pack/src/main.rs#L91 "run")). It is not the data volume, whose bytes are encrypted;
a drive bytes are plaintext, and their integrity comes from the digest tree.
The digest tree shows that the drive is unchanged since its header was
written ([`src/groups.rs:89`](../../../userland/nonos_pkg_drive/src/groups.rs#L89 "chunk")). Who wrote it is
the two signatures of the header
([`src/sig.rs:34`](../../../userland/nonos_pkg_drive/src/sig.rs#L34 "verify")), and the floor of the serial
keeps an older signed image out ([`src/sig.rs:47`](../../../userland/nonos_pkg_drive/src/sig.rs#L47 "at_least")).
