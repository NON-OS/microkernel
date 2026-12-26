# nonos_toolchain_bundle

The `nonos-tc/1` bundle a toolchain ships in, as
[ADR 0024](../../adr/0024-toolchains-in-a-verified-region.md) lays it out:
one file holding a header, a table of paths sorted and unique, the bytes of
each file on a 4096-byte boundary, and after that body a BLAKE3 hash of
every 64 KiB of it. One parser and one writer, `no_std`, for the packer on
the build host, for the kernel, which checks every chunk it reads, and for
vfs, which serves a bundle read only.

## What it checks

`Index::parse` admits a table only when every rule holds, and refuses the
whole bundle on the first that does not
([`index.rs:31`](src/index.rs#L31 "parse")):

- the magic, the version, an entry count of at most
  [`MAX_ENTRIES`](src/layout.rs#L42 "MAX_ENTRIES"), a table length that is
  the header and the entries, a body length equal to the one the reader
  holds and ending at the last payload, at most
  [`MAX_CHUNKS`](src/layout.rs#L36 "MAX_CHUNKS") chunks, a valid name,
  zeros where the layout keeps them;
- each path relative, printable ASCII, no empty, `.` or `..` component
  ([`path.rs:21`](src/path.rs#L21 "valid"));
- paths in strictly rising order, so none repeats, and each parent a
  directory entry ([`check.rs:17`](src/check.rs#L17 "check"));
- each kind with its mode, a directory and a part with no payload, a part
  named as a bundle is, with a root, and never the name of its own bundle
  ([`entry.rs:29`](src/entry.rs#L29 "decode"));
- each payload on the boundary, after the table and the payload before
  it, and inside the body, with checked sums.

A `Record` is what the kernel bakes for a bundle: its name, its root and
its two lengths. The root is BLAKE3 over the magic, the name, the lengths
and the chunk hashes, so `check_hashes` proves the hashes once and
`check_chunk` proves each chunk of the body, header and table included, at
every read ([`record.rs:18`](src/record.rs#L18 "Record")). `Record::of`
parses a whole file and checks every chunk; it is what the build runs to
write the records.

A record is 80 bytes as the kernel bakes it, and the records file is
those records sorted by name, at most
[`MAX_BUNDLES`](src/record_bytes.rs#L17 "MAX_BUNDLES") of them
([`record_bytes.rs:80`](src/record_bytes.rs#L80 "parse_records")).

The list at the start of `NONOS-TOOLS` names each bundle and where it
starts, nothing more. `parse_list` takes every length from the record of
its name, and refuses the whole list for a bad magic, version or count,
nonzero reserved bytes, a name with no record or one that repeats, a start
off the boundary or inside the list, a bundle past the partition, or one
over the bundle before it
([`region.rs:50`](src/region.rs#L50 "parse_list")). `lay_out` builds the
list and reads it back through the same parser.

`meet` holds a bundle and its parts to one tree before they are served
together: every part the bundle names given once, by its name and the root
the reader holds for it; no part naming a part; and no path of one tree a
path of another unless both are directories. A part entry is no path of
the tree ([`meet.rs:29`](src/meet.rs#L29 "meet")). The packer runs it on
each bundle it writes, and vfs on each bundle it mounts.

`write` sorts the items, lays the payloads out, appends the chunk hashes
and reads the result back through `Record::of`, so it cannot make a bundle
a reader refuses ([`userland/nonos_toolchain_bundle/src/write.rs:41`](src/write.rs#L41 "write")).

## Tests

- `cargo test`: a round trip of every field; each rule broken in an
  otherwise good bundle; parts; the record, the root and the chunk checks
  (`tests/round_trip.rs`, `tests/refusals.rs`, `tests/payload_refusals.rs`,
  `tests/parts.rs`, `tests/record.rs`); the records file and the region
  list, each refusal of a hostile list among them (`tests/records.rs`,
  `tests/region.rs`); a bundle and its parts merged or refused
  (`tests/meet.rs`); the start table and the span one start stages (`tests/starts.rs`, `tests/start_span.rs`).
- [`fuzz`](fuzz/README.md): any bytes, as a bundle file.
