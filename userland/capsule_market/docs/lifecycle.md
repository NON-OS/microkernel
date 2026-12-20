# capsule_market: lifecycle, failures and the implemented surface

How `capsule_market` starts, serves and fails, and what it implements today; part of [capsule_market](../README.md).

## Runtime lifecycle

1. `_start` sets up the heap, then `boot_index::load` runs before the first
   query arrives so a client never sees an empty catalogue on a machine that
   has one.
2. the built-in baseline (`include_bytes!` of `target/market/index.bin`,
   written by `tools/nonos-market-index`) is taken first; an empty baseline
   reads as "no catalogue", not a failure.
3. the operator file at `/nonos/marketplace/index.bin`, if present, is taken
   next through the vfs client, so a newer signed catalogue supersedes the
   built-in one.
4. `server::run` then loops on `MkIpcRecv` and answers each op.

## Failure model

- each catalogue goes through `load_verified` ([`src/ingest`](../src/ingest)): `decode_index`,
  then the serial must be newer than the one held (any serial is accepted
  while `last_serial` is 0), then the operator key must be in
  `TRUSTED_OPERATORS`, then the ed25519 signature of the operator over the signed
  bytes must verify. a bad publisher signature blocks that release only, not
  the index.
- at boot a stale serial is silent (it is the ordinary "no operator has
  published since this image" case); `Malformed`, `UntrustedOperator` and
  `SignatureRefused` each write a `[MARKET]` line saying why.
- on `OP_LOAD_INDEX` the same errors map to `E_INVAL` (`-22`), `E_STALE`
  (`-116`) and `E_KEYREJECTED` (`-129`, for both an untrusted operator and a
  refused signature). `OP_INSTALL_READY` with no accepted index, or a listing
  or release that is not found, returns `E_NODATA` (`-61`).
- a build with the `offline-verify` feature swaps `CryptoVerifier` for
  `RejectAll`, which refuses every signature, so no catalogue is ever
  accepted.

## Current implemented surface

the six ops of the [interface contract](contracts.md#interface-contract), the two-stage boot load ([`src/boot_index.rs`](../src/boot_index.rs)), the trust
check ([`src/bootstrap_trust`](../src/bootstrap_trust)), the verifier ([`src/verify`](../src/verify)) and the readiness
evaluator ([`src/install_ready`](../src/install_ready)). nothing else: no fetcher, no installer, no
writeback path.
