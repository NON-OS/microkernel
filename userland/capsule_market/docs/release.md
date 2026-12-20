# capsule_market: the wire format, state, operating rules, release and verification

The wire format of `capsule_market`, the state it owns, its operating rules, and what a release must show; part of [capsule_market](../README.md).

## Wire format

magic `0x4E4D_4B54`, version 1, a 20-byte little-endian header: magic `u32`,
version `u16`, op `u16`, flags `u16`, two pad bytes, `request_id` `u32`,
`payload_len` `u32`. a reply reuses the header, then a 4-byte `i32` status,
then the body. `OP_INSTALL_READY` returns a 7-byte body: `install_ready`, then
the index signature, package (a URL and both hashes), publisher signature,
validation, arch (and `kernel_abi_min` at most 1) and attestation gates, one
byte each. attestation passes on a `zk_trailer_hash`, or on a `linux.` listing
whose arch includes `x86_64-linux`, whose proof the machine mints after the
installer authenticates the bytes.

The last byte is the code of the bond gate (`nonos_market_proto::BondCode`). For
a sold listing it is read from the bond cache: views 30, 31 and 33 through
settle. For a listing sold under the Work mode it is the work gate
([`src/work`](../src/work), nox/package/contracts/spec/INSTALL-GATE.md): the work listing by
view 80, the meter OWNED answer (payment_proto op 23), and the order
that answer names by view 82. It is Active only for a paid order of this
machine for that listing, NotBought before the purchase, and WorkDiffers
when the listing on chain is not the one the commerce block describes.
The meter is asked only after a request is answered, with a 300 ms
timeout, so neither capsule waits on the other.

`OP_GET_COMMERCE` takes the same listing and release pair and returns: the
commerce verdict (0 matches, 1 schema 2, 2 mismatch), the binding verdict (0
valid, 1 no commerce, 2 wrong bond, 3 no bond contract on that chain, 4 wrong
signer), the on-chain `listing_id`, `release_id` and `release_hash` (zero for
schema 2), the token chain id, the token contract and the commerce block,
each length-prefixed. A release whose publisher signature did not verify is
reported as a mismatch: an unsigned commerce hash is the word of nobody. The
hashes and the secp256k1 recovery run in this process from pure libraries
(`blake3`, `sha3`, `nonos_secp256k1`), so the capsule needs no Crypto
capability for them.

## State ownership

one `Store` in the capsule heap: the current accepted `MarketplaceIndex`, the
per-release publisher-verified flags, and `last_serial`. it is replaced whole
when a newer catalogue is accepted and is never persisted; the local indexes
and trusted keys beside it are (see privacy and persistence). no file handles, no
sessions, no shared memory.

## Operating rules

- one operator key. there is no rotation list beyond `TRUSTED_OPERATORS`
  ([`src/bootstrap_trust/keys.rs`](../src/bootstrap_trust/keys.rs)), which holds `NOX_OPERATOR_V1`, the 32-byte
  public key embedded at build from the committed
  `.keys/marketplace_operator_ed25519.pub`.
- any serial is accepted while nothing has been accepted yet; after that only
  a strictly newer serial is taken.
- a newer catalogue reaches a machine only by a rebuild or by a file at
  `/nonos/marketplace/index.bin`. there is no network fetcher.
- readiness is reported, not enforced: the store and the Linux installer act
  on the verdict.

## Release target

0.9.2.

## Release evidence

`userland/market_proofs` drives the index decoder and the request readers with
arbitrary bytes and checks the readiness gates and release selection. `make
nonos-mk-market-smoke` and `make nonos-mk-market-fixtures` build the host smoke
test and its fixtures.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x59`.
- [ ] `TRUSTED_OPERATORS` carries only the committed operator public key and
      the build embeds `.keys/marketplace_operator_ed25519.pub`.
- [ ] the six ops and the readiness gates pass `userland/market_proofs`.
- [ ] no network fetcher and no writeback path have been added.

## Verification

[`src/ingest/load/load_verified.rs`](../src/ingest/load/load_verified.rs) is the trust gate end to end: decode,
serial, trusted operator, operator signature, then per-release publisher
signatures. [`src/install_ready/checks.rs`](../src/install_ready/checks.rs) fixes the readiness flags and
[`src/server/handlers/load_index.rs`](../src/server/handlers/load_index.rs) fixes the errno mapping. every number,
op, endpoint and errno in [the parts of this README](../README.md#parts) is set in those files and in `nonos_market_proto`,
and `userland/market_proofs` exercises them on the host.
