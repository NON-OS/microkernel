# stark-core

The `nonos-stark` crate: a transparent, hash-based STARK engine over the Goldilocks field, `no_std` unless the `parallel` feature is on ([`Cargo.toml:2`](Cargo.toml#L2 "nonos-stark"), [`src/lib.rs:27`](src/lib.rs#L27 "no_std")). It holds the v3 membership-trailer prover and verifier, the FRI variants, and the parameter sets every prover and verifier of a profile reads, so a drift between them is a compile error ([`src/attest_params.rs:17`](src/attest_params.rs#L17 "parameter")). The design map and its assumptions are in [`src/README.md`](src/README.md); the AIR engine in [`src/air/README.md`](src/air/README.md); the project in [the stark-attest README](../../README.md).

In this tree the path crate is used by `userland/stark_proofs` and the stark-attest fuzzer ([`Cargo.toml:16`](../../../userland/stark_proofs/Cargo.toml#L16 "nonos-stark"), [`fuzz/Cargo.toml:12`](../../fuzz/Cargo.toml#L12 "nonos-stark")). Crates such as `capsule_prove` take a `nonos-stark` of the same name from the NON-OS/STARKs repository instead ([`Cargo.toml:38`](../../../userland/capsule_prove/Cargo.toml#L38 "nonos-stark")). The release gates verify v4 trailers with `nox_verify`; this crate checks v3 trailers ([`README.md:16`](../../README.md#L16 "nox_verify")).

## What it holds

| Module | Holds |
|---|---|
| [`field`](src/field/mod.rs) | Goldilocks, p = 2^64 - 2^32 + 1, and its extensions |
| [`poly`](src/poly/mod.rs) | evaluation, Lagrange low-degree extension, NTT |
| [`hash`](src/hash/mod.rs) | keccak256 for transcript and Merkle, blake3 for measurement ([`mod.rs:17`](src/hash/mod.rs#L17 "keccak256")) |
| [`merkle`](src/merkle/mod.rs), [`poseidon_merkle`](src/poseidon_merkle/mod.rs) | hash-node and Poseidon-node commitments |
| [`transcript`](src/transcript.rs) | Fiat-Shamir over Keccak256 ([`transcript.rs:17`](src/transcript.rs#L17 "Keccak256")) |
| [`poseidon_transcript`](src/poseidon_transcript.rs), [`nox_transcript`](src/nox_transcript.rs) | algebraic and NOX-profile transcripts |
| [`fri`](src/fri/mod.rs), [`fri_ext`](src/fri_ext/mod.rs) | FRI, and FRI with `Fp2` challenges and grinding |
| [`fri_poseidon`](src/fri_poseidon/mod.rs), [`fri_poseidon_ext`](src/fri_poseidon_ext/mod.rs) | FRI committed with Poseidon, so an AIR can verify it |
| [`fri_nox`](src/fri_nox/mod.rs) | FRI for the NOX profile with `Fp4` challenges |
| [`attest_params`](src/attest_params.rs), [`nox_params`](src/nox_params.rs) | the soundness parameters of each profile |
| [`air`](src/air/mod.rs) | AIR trait, DEEP prover and verifier, attestation trailers, aggregation |
| [`par`](src/par.rs) | one dispatch point for `rayon` maps |

## What the tests hold

- [`tests/golden_kernel_trailer.rs`](tests/golden_kernel_trailer.rs): the verifier accepts the real enrolled kernel trailer in `web/`, refuses it with one bit flipped, and the prover output for a fixed set hashes to a pinned BLAKE3 ([`golden_kernel_trailer.rs:17`](tests/golden_kernel_trailer.rs#L17 "kernel"), [`golden_kernel_trailer.rs:33`](tests/golden_kernel_trailer.rs#L33 "PINNED_BLAKE3")).
- Unit tests inside `src/air` and elsewhere: 32 `#[test]` functions in the crate counting the golden file, by `grep` on 2026-12-14.
- The broad properties (field, Merkle, FRI, transcript, Poseidon vectors, forgery) are checked in `userland/stark_proofs`, as [`src/README.md`](src/README.md) lists.

## Examples

| Example | Prints |
|---|---|
| [`kernel_soundness`](examples/kernel_soundness.rs) | `bench/soundness.json` from `attest_params` |
| [`nox_soundness`](examples/nox_soundness.rs) | `bench/soundness-nox.json` from `nox_params` |
| [`proof_anatomy`](examples/proof_anatomy.rs) | bytes per part of a membership trailer |
| [`soundness_table`](examples/soundness_table.rs) | soundness and size across query counts and blowups |
| [`dump_note`](examples/dump_note.rs) | Poseidon constants and MDS |

## Run it

```sh
cd stark-attest && cargo test --locked --release -p nonos-stark
cd stark-attest && cargo run --release --example proof_anatomy -p nonos-stark
```

CI runs the first line on every push through `ci.yml` ([`ci-stark-core.yml:35`](../../../.github/workflows/ci-stark-core.yml#L35 "nonos-stark"), [`ci.yml:46`](../../../.github/workflows/ci.yml#L46 "ci-stark-core")). Not run here on 2026-12-14: the offline registry lacks the `cc` crate.

## Limits

- Not the verifier the release gates link: those use `nox_verify` from NON-OS/STARKs on v4 trailers.
- Capsules on a release image are admitted by a v5 Poseidon path, not by a STARK per capsule ([`path.rs:17`](../../../src/security/capsule_attest/path.rs#L17 "NZKPATH2")).
- The crate doc says the kernel and bootloader link this code and that Fiat-Shamir is keccak; neither the kernel nor the bootloader manifest names it, and [`src/README.md`](src/README.md) says the transcript is BLAKE3 ([`src/lib.rs:22`](src/lib.rs#L22 "bootloader")).
