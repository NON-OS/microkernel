# payment_proofs

`payment_proofs` is the host lane of the meter capsule `capsule_payment`: its order handlers, server frame and refusal codes, keccak and wipe are the real capsule files mounted by `#[path]`, and only the modules that ask the kernel (clock, random source, sealed offer and order files, job table) answer from host stand-ins ([`lib.rs:17`](src/lib.rs#L17 "meter")). The capsule is a `no_std` binary whose libc carries the panic handler and allocator, so it has no host test build of its own ([`lib.rs:23`](src/lib.rs#L23 "no_std")). It is used by no other crate.

## What it proves

| File | Property | Cite |
|---|---|---|
| `order_new_tests.rs` | ORDER_NEW parses the body, requires a matching kept offer, a chain with NOX, the escrow and a pinned forwarder initcode hash, and only then draws the salt; a chain without the pinned hash is ENOENT before any draw | [`order_new_tests.rs:17`](src/order_new_tests.rs#L17 "ORDER_NEW") |
| same, release build | a build without `devnet` pins no forwarder hash for any chain | [`a_release_build_pins_no_forwarder_hash`](src/order_new_tests.rs#L86 "a_release_build_pins_no_forwarder_hash") |
| same, `devnet` | chain 31337 alone is pinned; each draw is a different order; a failed draw starts nothing; a deadline inside the minimum lead is ETIME | [`the_local_chain_is_pinned`](src/order_new_tests.rs#L124 "the_local_chain_is_pinned") |
| `order_status_tests.rs` | ORDER_STATUS takes exactly one orderId; unknown is ENOENT; a kept order starts its status job | [`order_status_tests.rs:17`](src/order_status_tests.rs#L17 "ORDER_STATUS") |
| `helper_tests.rs` | every refusal is a nonzero status; replies echo the request; keccak is keccak-256; wipe zeroes every byte | [`helper_tests.rs:17`](src/helper_tests.rs#L17 "helpers") |

The stand-ins answer from a per-thread [`Rig`](src/stand_ins.rs#L30 "Rig") a test sets and note what they were asked.

## Run it

```
cargo test --manifest-path userland/payment_proofs/Cargo.toml
cargo test --manifest-path userland/payment_proofs/Cargo.toml --features devnet
```

Run here on 2026-12-14: 14 tests passed without the feature and 19 with `devnet`, 0 failed.

## Limits

- No chain is reached; the escrow and forwarder are named by configuration only. No Agora contract is deployed, NOX contracts are unaudited, and 0.9.4 is not yet released.
- The job table, clock and sealed files are stand-ins, so the order jobs themselves do not run here.
