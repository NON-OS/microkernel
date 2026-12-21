# Package drive: interfaces

## The crate

`userland/nonos_pkg_drive` is `no_std` with `alloc`. Its checks are pure
functions over bytes: the caller reads the drive, by whatever path it has,
and hands the bytes in ([`src/lib.rs:40`](../../../userland/nonos_pkg_drive/src/lib.rs#L40 "no_std")).

| Item | What it does |
|---|---|
| `Header::parse(&[u8]) -> Result<Header, Error>` | the fields of the header, checked for shape ([`src/header.rs:71`](../../../userland/nonos_pkg_drive/src/header.rs#L71 "parse")) |
| `Header::chunks()` | the chunk count of the data ([`src/header.rs:98`](../../../userland/nonos_pkg_drive/src/header.rs#L98 "chunks")) |
| `Header::fits(capacity)` | whether the image fits a drive of that many bytes ([`src/header.rs:103`](../../../userland/nonos_pkg_drive/src/header.rs#L103 "fits")) |
| `Groups::check(&Header, &[u8])` | the group list, held to the digest of the header ([`src/groups.rs:37`](../../../userland/nonos_pkg_drive/src/groups.rs#L37 "check")) |
| `Groups::span(g) -> (u64, usize)` | group `g` offset from `digests_off`, and its length ([`src/groups.rs:50`](../../../userland/nonos_pkg_drive/src/groups.rs#L50 "span")) |
| `Groups::group(g, &[u8]) -> Group` | group `g` digests, held to the list ([`src/groups.rs:62`](../../../userland/nonos_pkg_drive/src/groups.rs#L62 "group")) |
| `Group::of(c)` | the group chunk `c` is in ([`src/groups.rs:83`](../../../userland/nonos_pkg_drive/src/groups.rs#L83 "of")) |
| `Group::chunk(c, &[u8])` | chunk `c` bytes, held to their digest ([`src/groups.rs:89`](../../../userland/nonos_pkg_drive/src/groups.rs#L89 "chunk")) |
| `Table::check(&Header, Vec<u8>)` | the entry table, held to the digest of the header and every rule ([`src/table.rs:45`](../../../userland/nonos_pkg_drive/src/table.rs#L45 "check")) |
| `Table::find(path)` | the entry at a path ([`src/table_find.rs:27`](../../../userland/nonos_pkg_drive/src/table_find.rs#L27 "find")) |
| `Table::children(dir)` | the entries directly in a directory, `""` for the root ([`src/table_find.rs:57`](../../../userland/nonos_pkg_drive/src/table_find.rs#L57 "children")) |
| `Table::by_sha256(&[u8; 32])` | the file whose catalogue SHA-256 that is ([`src/table_find.rs:69`](../../../userland/nonos_pkg_drive/src/table_find.rs#L69 "by_sha256")) |
| `Table::entry(i)` | entry `i`, in path order ([`src/table.rs:72`](../../../userland/nonos_pkg_drive/src/table.rs#L72 "entry")) |
| `sig::verify(block, &Keys)` | both header signatures, against the Ed25519 and ML-DSA-65 keys of the anchor ([`src/sig.rs:34`](../../../userland/nonos_pkg_drive/src/sig.rs#L34 "verify"), [`src/sig.rs:27`](../../../userland/nonos_pkg_drive/src/sig.rs#L27 "Keys")) |
| `sig::at_least(&Header, floor)` | the serial at or above the floor ([`src/sig.rs:47`](../../../userland/nonos_pkg_drive/src/sig.rs#L47 "at_least")) |

The reader, over a device `Sectors` (`read(lba, out)` of whole sectors,
at most `MAX_BYTES`, [`reader/sectors.rs:24`](../../../userland/nonos_pkg_drive/src/reader/sectors.rs#L24 "Sectors")):

| Item | What it does |
|---|---|
| `Drive::open(dev, capacity, &Keys, floor, cache_bytes)` | the drive, signed, at or above the floor, its group list and table checked ([`reader/open.rs:59`](../../../userland/nonos_pkg_drive/src/reader/open.rs#L59 "open")) |
| `Drive::file(path) -> Option<Span>` | the place of a file, by path ([`reader/open.rs:88`](../../../userland/nonos_pkg_drive/src/reader/open.rs#L88 "file")) |
| `Drive::model(&sha256) -> Option<Span>` | the place of a file, by its catalogue SHA-256 ([`reader/open.rs:94`](../../../userland/nonos_pkg_drive/src/reader/open.rs#L94 "model")) |
| `Drive::read_at(span, at, out)` | bytes through the cache of checked chunks ([`reader/read.rs:30`](../../../userland/nonos_pkg_drive/src/reader/read.rs#L30 "read_at")) |
| `Drive::stream_at(span, at, out)` | bytes straight into `out`, checked in place, nothing cached ([`reader/stream.rs:33`](../../../userland/nonos_pkg_drive/src/reader/stream.rs#L33 "stream_at")) |
| `Drive::cached()` | the bytes of checked chunks held ([`reader/open.rs:99`](../../../userland/nonos_pkg_drive/src/reader/open.rs#L99 "cached")) |

An `Entry` gives `path`, `kind`, `mode`, `offset`, `size`, `link` and
`sha256` ([`src/entry.rs:36`](../../../userland/nonos_pkg_drive/src/entry.rs#L36 "Entry")). Every refusal is an `Error`: `Magic`,
`Version`, `Role`, `ChunkBytes`, `GroupChunks`, `Domain`, `Reserved`,
`Geometry`, `Length`, `Digest`, `Range`, `Signature`, `Rollback`, `Device`, or
`Table` with the rule broken ([`src/error.rs:20`](../../../userland/nonos_pkg_drive/src/error.rs#L20 "Error")).

The fixed sizes are in `layout`: `CHUNK_BYTES`, `GROUP_CHUNKS`,
`HEADER_BYTES`, `SIGNED_BYTES`, and the signatures' places
`ED25519_AT` and `MLDSA65_AT` ([`src/layout.rs:24`](../../../userland/nonos_pkg_drive/src/layout.rs#L24 "HEADER_BYTES"),
[`src/layout.rs:45`](../../../userland/nonos_pkg_drive/src/layout.rs#L45 "MLDSA65_AT")).

With feature `pack` (host only), `pack(items, role, label, serial, out)`
writes an image to anything `Write + Seek` ([`pack/write.rs:41`](../../../userland/nonos_pkg_drive/src/pack/write.rs#L41 "pack")), and
`pack::sign::sign` signs its header ([`pack/sign.rs:25`](../../../userland/nonos_pkg_drive/src/pack/sign.rs#L25 "sign")). `items` are `(path, Item)` pairs sorted by
path; an `Item` is a `File` (from `Source::Bytes` or `Source::Path`, with a
mode and an optional SHA-256), a `Dir` or a `Link` ([`pack/item.rs:23`](../../../userland/nonos_pkg_drive/src/pack/item.rs#L23 "Source"), [`pack/item.rs:40`](../../../userland/nonos_pkg_drive/src/pack/item.rs#L40 "Item")).

## The packing tool

```
nonos-drive-pack DIR OUT --serial N [--role packages|models] [--label TEXT] [--sha256] \
    [--add DEST=FILE]... [--sign-ed25519 SEED --sign-mldsa65 SEED]
```

The usage line is in [`src/main.rs:78`](../../../tools/nonos-drive-pack/src/main.rs#L78 "usage").

- `DIR`: the tree; every path is taken from it ([`src/walk.rs:29`](../../../tools/nonos-drive-pack/src/walk.rs#L29 "items")).
- `OUT`: the image to write ([`src/main.rs:95`](../../../tools/nonos-drive-pack/src/main.rs#L95 "create")).
- `--role`: `packages` (the default) or `models` ([`src/main.rs:61`](../../../tools/nonos-drive-pack/src/main.rs#L61 "--role")).
- `--label`: up to 32 bytes, for people ([`src/layout.rs:55`](../../../userland/nonos_pkg_drive/src/layout.rs#L55 "LABEL_BYTES")).
- `--sha256`: record the SHA-256 of each file, which a models drive needs
  ([`src/walk.rs:62`](../../../tools/nonos-drive-pack/src/walk.rs#L62 "sum")).
- `--serial`: the serial of the image, above every earlier image of the drive
  ([`pack/write.rs:45`](../../../userland/nonos_pkg_drive/src/pack/write.rs#L45 "serial")).
- `--add DEST=FILE`: one more host file at `DEST` ([`src/add.rs:29`](../../../tools/nonos-drive-pack/src/add.rs#L29 "parse")).
- `--sign-ed25519` and `--sign-mldsa65`: seed files, both or neither; with
  them the header is signed ([`src/sign.rs:49`](../../../tools/nonos-drive-pack/src/sign.rs#L49 "sign_image")).

It exits with a failure status, saying why
([`src/main.rs:115`](../../../tools/nonos-drive-pack/src/main.rs#L115 "FAILURE")), on a device, socket or
fifo in the tree ([`src/walk.rs:55`](../../../tools/nonos-drive-pack/src/walk.rs#L55 "neither")), an
unreadable file, a file that changes length while packed
([`pack/write.rs:109`](../../../userland/nonos_pkg_drive/src/pack/write.rs#L109 "shorter")), or a label over 32 bytes
([`pack/write.rs:49`](../../../userland/nonos_pkg_drive/src/pack/write.rs#L49 "longer")).

## What it needs

From the kernel: `MkDriveRead(role, lba, buf, len)`, whole sectors and at
most 32 KiB a read ([`data_drive/rule.rs:28`](../../../src/hardware/block_device/data_drive/rule.rs#L28 "MAX_READ")),
under the right of the role (`DrivePackages`, `DriveModels`,
[`checks/drive.rs:24`](../../../src/syscall/caps/checks/drive.rs#L24 "drive_right")). The kernel keeps a drive
only once its header verifies
([`data_drive/verify.rs:28`](../../../src/hardware/block_device/data_drive/verify.rs#L28 "signed_by_anchor")), and
answers reads of the sectors of the header from that verified copy
([`data_drive/mod.rs:87`](../../../src/hardware/block_device/data_drive/mod.rs#L87 "overlay")). Nothing else: the
crate holds no device, no allocator beyond `alloc`, and no clock
([`reader/sectors.rs:24`](../../../userland/nonos_pkg_drive/src/reader/sectors.rs#L24 "Sectors")).

## /pkg in the vfs

`userland/capsule_vfs/src/pkg` mounts the packages drive at `/pkg` the
first time a path under it is asked for, and again at most once a second
while no drive answers ([`pkg/attach.rs:30`](../../../userland/capsule_vfs/src/pkg/attach.rs#L30 "RETRY_MS")). The store hands every path under `/pkg`, and every
handle from `0x4000_0000` up, to the mount
([`pkg/mod.rs:37`](../../../userland/capsule_vfs/src/pkg/mod.rs#L37 "FD_BASE")); the handlers refuse a write
intent under `/pkg`
([`path/is_read_only.rs:21`](../../../userland/capsule_vfs/src/server/handlers/path/is_read_only.rs#L21 "READ_ONLY_ROOTS")). A listing of `/pkg` gives
the drive paths; a listing of a directory above it shows `/pkg/` alone.
Checked chunks are kept in a 32 MiB cache
([`pkg/mod.rs:39`](../../../userland/capsule_vfs/src/pkg/mod.rs#L39 "CACHE_BYTES")). Without a drive, or
without the vfs `DrivePackages` right, `/pkg` is absent
([`pkg/attach.rs:51`](../../../userland/capsule_vfs/src/pkg/attach.rs#L51 "mk_cap_check")).
