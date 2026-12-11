# nonos_linux_pack

A Linux package as one read-only store object, its pack (the package-pack
design): one store name per package, however many files it holds.
`Pack::parse` holds untrusted bytes to the bounds of the format and refuses the
whole pack on any fault; `build` writes the one form the parser accepts.

It is no_std. [capsule_linux](../capsule_linux/README.md) reads packs with it,
and the host build writes them with it; the host tools that feed it are in
[docs/build/host-tools.md](../../docs/build/host-tools.md).

## Tests

```
cargo test --manifest-path userland/nonos_linux_pack/Cargo.toml
```

27 tests:

| File | Tests | What it shows |
|---|---|---|
| `tests/build_refusals.rs` | 4 | What the builder will not write: anything the parser would refuse, so a package that cannot be a pack fails its install before any of it lands |
| `tests/entry_refusals.rs` | 2 | Each entry held to the format, each bound broken on its own: a name that is not a plain path, a kind or mode the format lacks, bytes out of place |
| `tests/gap_refusals.rs` | 1 | One pack has one form: a byte that is no file and no page those of digest, set anywhere between the names and the end, refuses the whole pack, though every file in it still reads as its digest |
| `tests/header_refusals.rs` | 1 | The header held to its layout: a pack whose header is not exactly the layout is refused whole, with the reason |
| `tests/index_read.rs` | 2 | A pack read as a run reads it: its first 64 bytes, then its index, and the bytes of a file from the store only when one is served, checked then |
| `tests/pages.rs` | 9 | Version 2: the bytes of each file start on a page, one digest a page sits in the head (so the trailer over the head binds it), and a page is served only as its digest |
| `tests/piece_table.rs` | 2 | Version 3 piece table held to the format, and pieces found in several packs put together into one whole only when they make one |
| `tests/pieces.rs` | 3 | Version 3: a file larger than a pack cut into pieces, each the file of its own pack with a record of where it sits in the whole |
| `tests/round_trip.rs` | 3 | What the builder writes, the parser reads back: every entry, by name, with its kind, mode and bytes, and each file only as its digest |

The CI lane is `userland/nonos_linux_pack`. The fuzz target of the parser is in
[fuzz/](fuzz/README.md).

## Limits

A pack is checked against its own format and digests. Whether its publisher
is trusted is decided by the store and the package trust rules, not here.
