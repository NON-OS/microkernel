# shield_core/verified

The crate `nox_verified`: the arithmetic and layout under the NOX shielded wallet, written so Charon can translate it and Aeneas can turn it into Lean ([`lib.rs:3`](src/lib.rs#L3 "Charon")). Every function is pure, with explicit loops, fixed-size arrays, integer arithmetic and a `match` for every fallible step; no closures, iterators, allocation or panics ([`Cargo.toml:5`](Cargo.toml#L5 "closures")). Its one user is [`shield_core`](../README.md) ([`Cargo.toml:28`](../Cargo.toml#L28 "nox_verified")); it knows nothing of wallets.

## What it holds

| File | Role |
|---|---|
| [`amount.rs`](src/amount.rs#L18 "split") | base units to whole and fraction and back; one token is [`SCALE`](src/amount.rs#L14 "SCALE") = 10^18 units, and `combine` refuses a product that would wrap |
| [`base32.rs`](src/base32.rs#L31 "encode5"), [`base32_tail.rs`](src/base32_tail.rs#L24 "decode3") | lower-case RFC 4648 base32 without padding; a set padding bit is refused, so an address has one spelling |
| [`limbs.rs`](src/limbs.rs#L14 "low") | the 64-bit note value split into two 32-bit limbs, low first, as the commitment hashes it |
| [`transfer.rs`](src/transfer.rs#L15 "balance") | two in, two out: inputs equal outputs plus fee, with no wrap and no negative |
| [`fee.rs`](src/fee.rs#L10 "split_fee") | token fee, offered gas price (at most 1,000 gwei, tip 5 gwei), next nonce, balance cover |

## Run it

```sh
cargo test --manifest-path userland/shield_core/verified/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none. It is exercised through `shield_core` and `wallet_proofs`.

## Limits

- The module docs say machine-checked proofs live in `lean/` and `Base32Proofs.lean` ([`lib.rs:5`](src/lib.rs#L5 "lean"), [`base32.rs:4`](src/base32.rs#L4 "Base32Proofs")); no such files are in this tree, so no proof of this crate can be checked here.
- For `fee.rs` the module doc says the extraction exists and its proofs are not written yet; that extraction is not in the tree either ([`fee.rs:3`](src/fee.rs#L3 "proofs")).
- No NOX contract is deployed and none has been audited ([NOX](../../../docs/nox/README.md)); see also [the wallet](../../../docs/using/wallet.md).
