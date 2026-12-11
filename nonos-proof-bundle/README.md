# nonos-proof-bundle

NPSB1, the file "Prove this machine" writes and `nonos-proof-verify` reads.
One parser and one writer, `no_std` and allocation free, so the device and
the verifier frame a bundle the same way.

## Layout

All words little endian.

| Field | Bytes | Value |
|---|---|---|
| magic | 5 | `NPSB1` |
| version | 2 | 1 |
| flags | 2 | 0 |
| nonce | 32 | the verifier challenge the bundle answers |
| n | 2 | entries, 1 to 256 |
| entry | 6 + len | kind u16, len u32, then len bytes, len at least 1 |
| digest | 32 | sha256 of every byte before it |

At most 4 MiB in all, and nothing after the digest.

| Kind | Entry | Count | Status |
|---|---|---|---|
| 1 | the anonymous device statement (`nonos-device-attest`) | exactly 1 | proven |
| 2 | an NPRF v1 isolation container | 0 or 1 | proven |
| 3 | one running capsule v4 trailer | 0 to 254 | reported |

The digest is integrity only: it carries no authority, and trust comes
from the proven entries alone.

Entries run in kind order. The capsule entries are reported, not proven: no
STARK covers the running capsule set as a whole.

## Scope

The crate checks the frame: magic, version, flags, count, kinds, order,
lengths, trailing bytes and the digest. It verifies no proof and does not
decide where a statement binds the nonce; the verifier does both.

## Sample

`sample/sample.npsb` is a bundle of three stand-in entries, one of each
kind, answering the nonce in `sample/nonce.hex` (the sha256 of
`NPSB1 sample nonce`). It frames no real proof. It was written by an
encoder separate from this crate, and a test requires the crate writer to
give the same 199 bytes.

## Verification

```sh
cargo test --release
cargo +nightly-2026-01-16 build --release -Zbuild-std=core --target x86_64-unknown-none
```

The tests write a bundle and parse it back, check the layout byte for byte,
refuse every single bit flip of a bundle, and name each frame fault.
`fuzz/` holds the target `parse`: any input, no panic, and every bundle it
accepts is written back to the same bytes, so no second encoding of one
bundle parses (`cargo +nightly-2026-01-16 fuzz run parse`).
