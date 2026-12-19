# wallet_screen_proofs libc_shim

A host stand-in for `nonos_libc` under the wallet that [`wallet_screen_proofs`](../README.md) mounts ([`Cargo.toml:33`](../Cargo.toml#L33 "wallet_screen_proofs_libc")). It re-exports everything the `demo_screen_proofs` shim answers and adds the one call of the wallet that the demo apps do not make ([`lib.rs:20`](src/lib.rs#L20 "demo_libc")).

| Item | Answer |
|---|---|
| [`keccak256_into`](src/lib.rs#L23 "keccak256_into") | -1; the kernel hashes, and a drawn frame never asks it |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-19). No capsule and no image links it.
