# Package drive: interfaces

## The crate

`userland/nonos_pkg_drive` is `no_std` with `alloc`. Its checks are pure
functions over bytes: the caller reads the drive, by whatever path it has,
and hands the bytes in.

| Item | What it does |
|---|---|
| `Header::parse(&[u8]) -> Result<Header, Error>` | the fields of the header, checked for shape |
| `Header::chunks()` | the chunk count of the data |
| `Header::fits(capacity)` | whether the image fits a drive of that many bytes |
| `Groups::check(&Header, &[u8])` | the group list, held to the digest of the header |
| `Groups::span(g) -> (u64, usize)` | group `g` offset from `digests_off`, and its length |
| `Groups::group(g, &[u8]) -> Group` | group `g` digests, held to the list |
| `Group::of(c)` | the group chunk `c` is in |
| `Group::chunk(c, &[u8])` | chunk `c` bytes, held to their digest |
| `Table::check(&Header, Vec<u8>)` | the entry table, held to the digest of the header and every rule |
| `Table::find(path)` | the entry at a path |
| `Table::children(dir)` | the entries directly in a directory, `""` for the root |
| `Table::by_sha256(&[u8; 32])` | the file whose catalogue SHA-256 that is |
| `Table::entry(i)` | entry `i`, in path order |
| `sig::verify(block, &Keys)` | both header signatures, against the ed25519 of the anchor and ML-DSA-65 keys |
| `sig::at_least(&Header, floor)` | the serial at or above the floor |

The reader, over a device `Sectors` (`read(lba, out)` of whole sectors,
at most `MAX_BYTES`):

| Item | What it does |
|---|---|
| `Drive::open(dev, capacity, &Keys, floor, cache_bytes)` | the drive, signed, at or above the floor, its group list and table checked |
| `Drive::file(path) -> Option<Span>` | the place of a file, by path |
| `Drive::model(&sha256) -> Option<Span>` | the place of a file, by its catalogue SHA-256 |
| `Drive::read_at(span, at, out)` | bytes through the cache of checked chunks |
| `Drive::stream_at(span, at, out)` | bytes straight into `out`, checked in place, nothing cached |
| `Drive::cached()` | the bytes of checked chunks held |

An `Entry` gives `path`, `kind`, `mode`, `offset`, `size`, `link` and
`sha256`. Every refusal is an `Error`: `Magic`, `Unsupported`, `Geometry`,
`Length`, `Digest`, `Range`, `Signature`, `Rollback`, or `Table` with the
rule broken.

The fixed sizes are in `layout`: `CHUNK_BYTES`, `GROUP_CHUNKS`,
`HEADER_BYTES`, `SIGNED_BYTES`, and the signatures' places
`ED25519_AT` and `MLDSA65_AT`.

With feature `pack` (host only), `pack(items, role, label, out)` writes an
image to anything `Write + Seek`, and `pack::sign::sign` signs its header. `items` are `(path, Item)` pairs sorted by
path; an `Item` is a `File` (from `Source::Bytes` or `Source::Path`, with a
mode and an optional SHA-256), a `Dir` or a `Link`.

## The packing tool

```
nonos-drive-pack DIR OUT --serial N [--role packages|models] [--label TEXT] [--sha256]
```

- `DIR`: the tree; every path is taken from it.
- `OUT`: the image to write.
- `--role`: `packages` (the default) or `models`.
- `--label`: up to 32 bytes, for people.
- `--sha256`: record the SHA-256 of each file, which a models drive needs.
- `--serial`: the serial of the image, above every earlier image of those of the drive.

It exits 1, saying why, on a device, socket or fifo in the tree, an
unreadable file, a file that changes length while packed, or a label over
32 bytes.

## What it needs

From the kernel: `MkDriveRead(role, lba, buf, len)`, whole sectors and at
most 32 KiB a read, under the right of the role (`DrivePackages`,
`DriveModels`). The kernel keeps a drive only once its header verifies, and
answers reads of the sectors of the header from that verified copy. Nothing else:
the crate holds no device, no allocator beyond `alloc`, and no clock.

## /pkg in the vfs

`userland/capsule_vfs/src/pkg` mounts the packages drive at `/pkg` the
first time a path under it is asked for, and again at most once a second
while no drive answers. The store hands every path under `/pkg`, and every
handle from `0x4000_0000` up, to the mount; the handlers refuse a write
intent under `/pkg` (`path/is_read_only.rs`). A listing of `/pkg` gives
the drive paths; a listing of a directory above it shows `/pkg/` alone.
Checked chunks are kept in a 32 MiB cache. Without a drive, or without the
vfs `DrivePackages` right, `/pkg` is absent.
