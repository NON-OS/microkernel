# world_record

The `no_std` crate of the signed records the world carries between machines over Nym: a publisher HELLO, a LISTING and a TOMBSTONE, each signed by both the ed25519 and the ML-DSA-65 key of its publisher ([`lib.rs`](src/lib.rs#L17 "publisher")). It guarantees that a record is decoded only within its bounds and taken only once both signatures, its expiry and, for a LISTING, its id against the publisher key all check; any failure refuses the record whole ([`verify.rs`](src/verify.rs#L17 "another")). It also holds the store rules and the range-based reconciliation two machines run to agree on a set. No crate depends on it yet: the [world roadmap](../../docs/roadmap/world.md) plans a capsule `net.world` over `net.nym` to keep the store, and the release rows that depend on it, such as DC-4 in [privacy](../../docs/release/0.9.4/privacy.md), are open.

The fixed sizes, from [`layout.rs:23`](src/layout.rs#L23 "DOMAIN") to line 31:

```rust
pub const DOMAIN: &[u8; 16] = b"nonos.world.v1\0\0";

pub const ED25519_PUB: usize = 32;
pub const MLDSA65_PUB: usize = nonos_mldsa65::PUBLIC_LEN;
pub const ED25519_SIG: usize = 64;
pub const MLDSA65_SIG: usize = nonos_mldsa65::SIG_LEN;
/// magic 4, kind 1, version 1, zero 2, keys, seq 8, expiry 8, body length 4.
pub const HEAD: usize = 8 + ED25519_PUB + MLDSA65_PUB + 8 + 8 + 4;
pub const SIGS: usize = ED25519_SIG + MLDSA65_SIG;
```

A record is at most 512 KiB, the Nym reassembly cap ([`layout.rs:34`](src/layout.rs#L34 "RECORD_MAX")). A HELLO lives at most 24 hours and a LISTING or TOMBSTONE at most 30 days ([`layout.rs:47`](src/layout.rs#L47 "LISTING_LIFE_MS")). A store keeps at most 64 listings per publisher ([`store_rules.rs:26`](src/store_rules.rs#L26 "PER_PUBLISHER")), and reconciliation sends a bucket whole once it holds at most 32 pairs ([`recon.rs:30`](src/recon.rs#L30 "LEAF: usize")).

## What it holds

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "publisher"), [`record.rs`](src/record.rs#L17 "publisher"), [`error.rs`](src/error.rs#L17 "reconciliation") | Crate root, the decoded `Record` (publisher, seq, expiry, body), and why a step is refused |
| [`layout.rs`](src/layout.rs#L17 "record") | Fixed sizes and bounds |
| [`wire.rs`](src/wire.rs#L17 "checked"), [`decode.rs`](src/decode.rs#L17 "record") | A bounds-checked cursor, and bytes to a `Record` and where the signed part ends; no signature check |
| [`encode.rs`](src/encode.rs#L17 "signatures") | A `Record` to bytes, unsigned; `message()` is what both keys sign, `attach()` appends the signatures |
| [`verify.rs`](src/verify.rs#L17 "another") | Decode, both signatures over `DOMAIN` and the signed part, expiry against now and the kind life, listing id against the key |
| [`listing_id.rs`](src/listing_id.rs#L17 "publisher") | The listing id: keccak256 of the listing tag, publisher key and keccak256 of the app id, the `marketplace_abi` rule |
| [`store.rs`](src/store.rs#L17 "TOMBSTONE"), [`store_rules.rs`](src/store_rules.rs#L17 "TOMBSTONE") | Per listing id the LISTING or TOMBSTONE with the highest seq, the latest HELLO per publisher, kept as received bytes; expired records dropped |
| [`recon.rs`](src/recon.rs#L17 "reconciliation") | Range reconciliation: ids split into 16 buckets by nibble, BLAKE3 per bucket, descend only where hashes differ |
| [`testing.rs`](src/testing.rs#L17 "publisher") | Feature `testing`: a publisher with throwaway keys from a seed; nothing here is a real key |
| [`world_decode.rs`](fuzz/fuzz_targets/world_decode.rs#L17 "decode"), [`world_verify.rs`](fuzz/fuzz_targets/world_verify.rs#L17 "flipped"), [`world_recon.rs`](fuzz/fuzz_targets/world_recon.rs#L17 "Reconciliation") | Fuzz: decode over any bytes re-encodes exactly; any flip in a signed record is refused; two stores filled at random converge |

## What it proves

- [`records.rs`](tests/records.rs#L17 "Records") (5 tests): each kind round-trips and verifies; a flip in the signed part or either signature is refused; expiry is held to now and to the kind life; a listing id not the publisher one is refused; bytes that end early or run long are refused
- [`store.rs`](tests/store.rs#L17 "tombstone") (4 tests): a higher seq replaces and an equal or lower one is stale; a tombstone delists until a higher seq; expired records are dropped; a publisher holds at most 64 listings
- [`converge.rs`](tests/converge.rs#L17 "reconcile") (2 tests): two stores that reconcile end with the same set and a second pass sends nothing; a bucket past `LEAF` is split again and only the missing records are sent

## Run it

```sh
cargo test --manifest-path userland/world_record/Cargo.toml --features testing --release
```

The tests need feature `testing` ([`Cargo.toml`](Cargo.toml#L37 "required-features")); without it `cargo test` runs none. Run here on 2026-12-14 with `--offline`: in release, 11 tests passed. In the debug profile 10 passed and `two_stores_that_reconcile_end_with_the_same_set` failed with `attempt to multiply with overflow` at [`userland/world_record/tests/converge.rs:53`](tests/converge.rs#L53 "two_stores_that_reconcile_end_with_the_same_set"), where the seed is multiplied without wrapping.

The three fuzz targets are registered in [`fuzz/targets.json:1273`](../../fuzz/targets.json#L1273 "world_record") and run with `cargo fuzz run <target>` from `userland/world_record/fuzz` (not run here).

## Limits

- No capsule links the crate yet; the store, peer book and exchange over Nym are planned in the roadmap and not built.
- The receipt and the bond of a publisher are not checked here; the crate leaves that check to the capsule that keeps the store ([`lib.rs:30`](src/lib.rs#L30 "receipt and the bond")).
- Records are signed, not encrypted; what they reveal in transit is up to the Nym transport.
- The converge property is tested on four fixed seeds of 30 operations per store, not proved for all inputs.
