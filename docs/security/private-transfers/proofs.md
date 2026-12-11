# Private transfers: proofs and gas

[Private NOX transfers](../private-transfers.md) · the proof layers, the statement, and the gas per transfer as measured.

## The layers

All proof layers are written in NON-OS/STARKs, which owns the prover,
recursion, soundness parameters and the final verifier. This repository
owns the statement and the pool.

1. **Transfer proof.** A zero-knowledge STARK of the transfer relation
   ([notes, nullifiers and the tree](notes.md)), made on the machine of the user. Its only public value is the
   transfer digest `d`.
2. **Aggregation.** A recursive STARK that verifies N ≥ 1 transfer proofs and
   exposes one aggregate digest `D` (below). Anyone can produce it from
   transfer proofs, which are zero knowledge, so the aggregator learns nothing
   that does not go on chain anyway.
3. **Final layer.** A STARK tuned for EVM cost: a small field with an
   extension for challenges, a high blowup with few queries, grinding,
   keccak256 Merkle trees with path sharing, and calldata kept small. Its
   verifier is a Vyper contract, pinned at deployment by code hash, as
   `NoxV4Verifier` pins its openings contract.

A batch of one is the same shape as any other batch, so a user who finds no
aggregator proves N = 1 alone and submits that.

## The statement

A transfer is a fixed-size record of 1,762 bytes: twelve words, `root`,
`nf0`, `nf1`, `cm0`, `cm1`, `cm2`, `fee`, `tip`, `asset`, `amount_in`,
`amount_out`, `counterparty`, followed by 1,378 bytes of note ciphertext. A
record deposits from its counterparty or pays out to it, never both. Its
digest is `d = keccak256(record)`. The transfer AIR computes `d` over the
record canonical byte encoding and exposes nothing else. The layout, its
checks and pinned vectors are `nox/vyper/src/shield_record.vy`,
`nox/vyper/tests/shield_record.py` and
`nox/vyper/tests/vectors/shield_record.json`.

The digest of a batch is

    h_0 = 0,  h_i = keccak256(h_{i-1} || d_i)
    D   = keccak256(chain_id || pool || h_N || gasbind || payee)

`gasbind` is keccak256 of the ERC-4337 gas words (`accountGasLimits`,
`preVerificationGas`, `gasFees`) on that path and zero on the direct path.
`payee` is the address that receives the tips of the batch. The pool recomputes
`D` from the transaction and calls `verify(proof, D)`, a static call that
touches no storage.

## Why one transfer cannot meet 600,000 alone

A transparent proof at 100 provable bits is tens of kilobytes. Its bytes are
hashes and field elements, almost all nonzero. Under EIP-7623 a transaction
pays at least 21,000 plus 40 gas per nonzero calldata byte. A 37 KB proof
therefore costs about 1.5M gas before anything executes. A better verifier
cannot change that; only sharing one proof among several transfers can.

The model of the final layer, from NON-OS/STARKs (Goldilocks with cubic-extension
challenges, keccak trees with a 16-root cap, radix-8 FRI, a final trace of
about 2^12 rows by 80 columns, ±30% until built):

| Rate | Queries | Grind bits | Proof bytes | Verifier execution |
|---|---:|---:|---:|---:|
| 2^-4 | 39 | 24 | ~78,000 | ~1.0M |
| 2^-8 | 18 | 30 | ~50,000 | ~540,000 |
| 2^-12 | 12 | 32 | ~42,000 | ~420,000 |
| 2^-16 | 9 | 32 | ~37,000 | ~350,000 |

## Gas per transfer, measured on the pool

Each cell is a whole transaction: the pool prototype settling N transfers,
with a proof of the model size in calldata and a stand-in verifier that
burns the execution gas of the model. Pool execution, calldata and the EIP-7623
floor are measured; the share of the verifier is that of the model. Each transfer here
withdraws to an address with no ETH, the most expensive case measured.

| Rate | N = 1 | N = 2 | N = 3 | N = 8 | N = 32 | Smallest N under 600,000 |
|---|---:|---:|---:|---:|---:|---|
| 2^-4 | 3,200,540 | 1,632,745 | 1,109,856 | 456,940 | 205,880 | 6 (587,468) |
| 2^-8 | 2,083,000 | 1,074,005 | 737,763 | 326,149 | 176,998 | 4 (569,410) |
| 2^-12 | 1,764,530 | 914,815 | 631,446 | 294,656 | 169,134 | 4 (489,807) |
| 2^-16 | 1,565,270 | 815,050 | 564,786 | 275,625 | 164,369 | 3 (564,786) |

Transfers that stay inside the pool cost slightly less: at rate 2^-16,
1,564,160 at N = 1, 251,740 per transfer at N = 8 and 129,687 at N = 32.
At N ≤ 6 the calldata floor sets the price. Without a proof, the work of the pool is 98,586 gas per transfer at N = 32.

Per transfer, the cost falls under 600,000 only in batches of at least 3 to
6 transfers, depending on the rate of the final layer. Even that holds only with
the final layer modelled proof size and verifier execution, which are
±30%. A user alone pays 1.5M to 3.2M. The final layer measured figures
replace the model in this table when NON-OS/STARKs ships the layer.

## What was ruled out

- **Pairing-based wraps** (Groth16, PLONK, fflonk). A Groth16 check on
  BLS12-381 measured 194,067 gas in this prototype, but every such system
  needs a ceremony or an SRS, which requirement 1 excludes.
- **EIP-4844 blobs for the proof.** A contract reads blob data only through
  the point-evaluation precompile, a KZG commitment over the Ethereum
  the SRS of the ceremony, which is excluded for the same reason. Blob data is also
  pruned after about 18 days, and ERC-4337 bundlers do not send type-3
  transactions.
- **Aggregation by a fixed party.** [Aggregation](other-paths.md) is open to
  anyone and never required.
