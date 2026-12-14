# nonos_app_image

The prebuilt image of an app: the files of the app and every package under
it, built once offline, fetched whole, and installed with no package index
and no resolution on the device. It defines two objects: the image
(`NONOSAI1`), a header, member table, names and one tar per package, stored or
xz-compressed; and its chunk list (`NONOSAC1`), whose own BLAKE3 is the
measurement of the image and the pin the market signs, so every chunk is
checked against a signed digest before use ([`src/lib.rs:17`](src/lib.rs#L17 "prebuilt")).
It is `no_std` with pure BLAKE3; `capsule_linux` uses it and `app_image_proofs`
tests it ([`Cargo.toml`](Cargo.toml)).

## What it holds

| Module | Role |
|---|---|
| [`format`](src/format.rs#L24 "IMAGE_MAGIC") | the layouts: little-endian, offsets from the start; at most 1024 members and 1 GiB an image; version 2 marks members that carry pieces |
| [`header`](src/header.rs#L25 "Header"), [`head`](src/head.rs#L30 "Head") | the 64-byte header, then the member table and names, held to the format before any member is read; members tile the image |
| [`member`](src/member.rs#L28 "Role"), [`name`](src/name.rs#L23 "valid") | one member, its place, codec and tar digest; an Alpine package name with no path in it |
| [`chunks`](src/chunks.rs#L29 "ChunkList") | the list is taken only when it hashes to the pin, a chunk only when it hashes to its row |
| [`span`](src/span.rs#L27 "covering") | the chunks that hold a stretch, so a member is read without the whole image in memory |
| [`plan`](src/plan.rs#L23 "next") | the next chunk to fetch: the lowest not held and not in flight, under a width |
| [`build`](src/build.rs#L29 "Codec"), [`build_list`](src/build_list.rs#L24 "chunk_list") | the reference writer; `tools/nonos_linux_pack/image_format.py` writes the same bytes |
| [`refused`](src/refused.rs#L21 "Refused") | why an object is refused; nothing of a refused object is used |

Decompression is the caller; a raw member is held to the digest the table
gives it.

## What its tests prove

| File | Property | Cite |
|---|---|---|
| `tests/image/chunk_list.rs` | a list is taken by its pin alone; a chunk by its row; lists off the layout are refused | [chunks](tests/image/chunk_list.rs#L26 "a_list_is_taken_by_its_pin_alone") |
| `tests/image/head_refusals.rs` | every head the format does not describe is refused whole, by reason | [refusals](tests/image/head_refusals.rs#L33 "magic_version_and_reserved_bytes") |
| `tests/image/round_trip.rs` | every member reads back as it went in; the same members build the same bytes | [round trip](tests/image/round_trip.rs#L26 "every_member_reads_back_as_it_went_in") |
| `tests/image/plan_order.rs` | chunks are asked one at a time in order, never more than the width in flight | [plan](tests/image/plan_order.rs#L23 "one_at_a_time_in_order") |
| `tests/image/sweep.rs` | every byte of a valid head changed, and seeded truncations: no panic, and anything accepted lies inside its input | [sweep](tests/image/sweep.rs#L51 "every_byte_of_a_head_changed") |

The fuzz targets `image_head` and `chunk_list` run the parsers on any bytes.
`tests/vectors/small.*` are read by `app_image_proofs` and the Python pack
tool tests, so both writers agree byte for byte.

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/nonos_app_image/Cargo.toml
```

Run on 2026-12-14: 21 tests passed, 0 failed.

## Limits

It parses and builds; it fetches nothing, decompresses nothing and installs
nothing. See [app images](../../docs/market/app-images.md).
