# Package drive: design

## Layout

Every number is little-endian. Every region after the header starts on a
4096-byte boundary (`userland/nonos_pkg_drive/src/layout.rs`).

```text
  byte 0        header, 4096 bytes
  table_off     entry table: 8-byte head, 72-byte records, string pool
  groups_off    group list: one 32-byte BLAKE3 per group
  digests_off   chunk digests: group g at digests_off + g * 65536
  data_off      data: chunk c at data_off + c * 65536, the last one short
```

The header ([`userland/nonos_pkg_drive/src/header.rs:45-60`](../../../userland/nonos_pkg_drive/src/header.rs#L45-L60 "Header")):

| Bytes | Field |
|---|---|
| 0..8 | magic `NONOSPKD` |
| 8..12 | version, 1 |
| 12..16 | role: 1 packages, 2 models |
| 16..24 | chunk bytes (65536) and chunks per group (2048) |
| 24..88 | table_off, table_bytes, groups_off, groups, digests_off, data_off, data_bytes, image_bytes |
| 88..120 | BLAKE3 of the entry table |
| 120..152 | BLAKE3 of the group list |
| 152..184 | label, NUL-padded |
| 184..200 | domain `nonos.pkg-drive`, NUL-padded |
| 200..208 | serial |
| 208..256 | zero |
| 256..320 | ed25519 signature over bytes 0..256 |
| 320..3629 | ML-DSA-65 signature over bytes 0..256 |

`Header::parse` refuses a header whose magic, version, role, chunk size,
group size or domain differs, whose bytes 208..256 are not zero, or whose regions are
unaligned, out of order, overlapping, or do not end the image where the data
ends. The group count must be the one the size of the data gives.

## Signatures and the serial

`sig::verify` ([`userland/nonos_pkg_drive/src/sig.rs:34-44`](../../../userland/nonos_pkg_drive/src/sig.rs#L34-L44 "verify")) checks both signatures over bytes 0..256 against
the keys it is given, the trust anchor that signs capsules, and refuses the
header as `Signature` if either fails. The signed part holds the role, the
label, the serial, the domain and every root, so none of them can change
without both signatures. `sig::at_least` refuses a serial below the floor
the reader holds for the drive role as `Rollback`, so an older signed image
cannot replace a newer one. `pack::sign::sign` writes both signatures on the
host; `nonos-drive-pack` calls it when given both `--sign-*` seed files,
and writes the image unsigned otherwise.

## The digest tree

Each digest is BLAKE3 in derive-key mode with a context of its own
([`userland/nonos_pkg_drive/src/digest.rs:24-27`](../../../userland/nonos_pkg_drive/src/digest.rs#L24-L27 "CHUNK")), so the digest of a chunk cannot stand for that of a group,
of the group list or of the table:

- the digest of a chunk covers its bytes, the last chunk only as far as the data;
- the digest of a group covers its chunk digests, in order;
- the digest of the group list covers every group digest, in order, and the
  header names it;
- the digest of the table covers the whole table, and the header names it.

A group holds 2048 digests, which is the worth of one chunk (65536 bytes), so a
group is read in the same unit as a chunk. A reader keeps the group list,
32 bytes for every 128 MiB of data: 10 KiB for a 42 GB model, where a flat
list of chunk digests would be 21 MB.

## A checked read

To read bytes `a..b` of a file, a reader:

1. takes the chunks the range touches, `(offset + a) / 65536` to
   `(offset + b - 1) / 65536`;
2. for the group of each chunk not yet held, reads `Groups::span(g)` from
   `digests_off` and checks it with `Groups::group`;
3. reads the chunk whole and checks it with `Group::chunk`;
4. copies the bytes of the range out of the checked chunk.

Nothing is used before step 3 passes. `reader::Drive`
(`src/reader/`) is this procedure over any device that reads whole sectors
(`reader::Sectors`, at most `MAX_BYTES` a read, as the kernel drive read):

- `Drive::open` reads the header and checks both signatures and the serial
  floor, then reads and checks the group list and the table.
- `read_at` keeps each chunk it checks in a cache bounded in bytes, dropping
  the least recently used first. A chunk enters the cache only after it
  passes, so a later read of it is a copy and an unchecked byte is never
  kept.
- `stream_at` reads whole chunks straight into the buffer of the caller and checks
  them there, the edges through one chunk of scratch, and keeps nothing but
  digest groups (at most 64, 8 GiB of data worth). A chunk that fails is
  zeroed where it was read, so the buffer holds no unchecked byte.

The packer pads the image file to a whole 4096 bytes, so the last chunk
tail is read as whole sectors.

## The entry table

The head is the record count and the offset of the pool, which must be
`8 + count * 72`. A record ([`userland/nonos_pkg_drive/src/entry.rs:36-49`](../../../userland/nonos_pkg_drive/src/entry.rs#L36-L49 "Entry")) holds the path and link target as
offsets into the pool, the kind (file, directory, link), a flag for a
catalogue SHA-256, the mode, the offset of a file into the data and its size, and
the SHA-256.

`Table::check` ([`userland/nonos_pkg_drive/src/table_check.rs:26-64`](../../../userland/nonos_pkg_drive/src/table_check.rs#L26-L64 "check")) refuses a table that breaks any rule:

- a path is 1 to 4096 bytes from the drive root, with no NUL, and its
  parts are split by single `/` with none empty, `.` or `..`;
- paths are sorted bytewise, with no two alike;
- the parent of every path is a directory in the table, except at the top;
- a file lies inside the data; a directory or link has no data or SHA-256;
- the target of a link is 1 to 4096 bytes with no NUL;
- the mode is at most `0o7777`, and no flag or reserved field is set.

Sorting makes a path lookup a bisection (`Table::find`) and puts a
directory descendants together. The children of a directory start at the first
path that begins with `dir/`, not at the directory itself, since a sibling
such as `dir-x` sorts between them (`Table::children`).

## The writer

`pack` (feature `pack`, `src/pack/`) plans every offset from the files'
sizes before it reads any data, so the table is complete before the data is
written. Each file starts on a 4096-byte boundary of the data, so a direct
read of a file starts at a whole page. The data is streamed one chunk at a
time, digesting each as it goes. The writer then writes the digests, the
group list, the table and the header in front of the data, and checks its
own header and table with the reader rules first. A file whose length
changed since it was listed fails the pack. The signatures are left zero.
