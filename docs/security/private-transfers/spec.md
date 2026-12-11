# Private transfers: specification

[Private NOX transfers](../private-transfers.md) · the record, the public
words, and what `settle` checks and does.

## The record

A transfer is a fixed 1,826-byte record: fourteen big-endian 32-byte words,
then 1,378 bytes of note ciphertext (`src/shield_record.vy`).

| Word | Field | Rule |
|---:|---|---|
| 0 | insert index `n` | below 2^30; must equal the count of the pool |
| 1 | root index `i` | below 2^30; within the last 8,192 roots |
| 2 | new root `R'` | Goldilocks word |
| 3, 4 | nullifiers `nf0`, `nf1` | Goldilocks words, each unspent |
| 5, 6, 7 | commitments `cm0`, `cm1`, `cm2` | Goldilocks words |
| 8, 9 | fee, tip | units, below 2^62 |
| 10 | asset | address word: ETH (zero) or the NOX token |
| 11, 12 | amount in, amount out | units, below 2^62; at most one nonzero |
| 13 | counterparty | address word |

A Goldilocks word is four 64-bit limbs, each below p = 2^64 - 2^32 + 1, so no
value has two encodings. An address word has its top 12 bytes zero. A unit
is 10^9 base units of the asset.

## The public words

The proof is checked against 66 words, each below p, which the pool builds
from the record and its own state (`src/shield_statement.vy`), in order:

chain id (1) · pool address (5) · payee (5) · current root `R_old` (4) ·
membership root `R_mem` (4) · `R'` (4) · `n` (1) · `nf0`, `nf1`, `cm0`,
`cm1`, `cm2` (4 each) · fee, tip, amount in, amount out (1 each) · asset
(5) · counterparty (5) · `c` = keccak256(ciphertext) (8).

Goldilocks words enter as their four 64-bit limbs, low first. Addresses and
`c` enter as 32-bit limbs, low first, so they need no reduction. No circuit
computes a hash to bind the record. The reference model and pinned vectors
are `tests/shield_record.py` and `tests/vectors/shield_record.json`.

## settle(record, proof, payee)

In this order; any failure reverts the whole transaction:

1. The record is exactly 1,826 bytes.
2. `n` equals the count of the pool, else "stale". A transfer that lost a race
   reverts here, before anything costly.
3. `i` is within the window: `count - 8191 <= i <= count`. `R_mem` is
   `root_i`; `R_old` is `root_count`.
4. Every Goldilocks limb is canonical, values are below 2^62, indices below
   2^30, address words clean, at most one amount nonzero, and the asset ETH
   or NOX.
5. The counterparty of a deposit is the sender. `msg.value` equals the ETH
   deposited, else "value".
6. Both nullifiers are unspent, and are marked spent. A record naming one
   nullifier twice is refused at its second.
7. `c = keccak256(ciphertext)`; the 66 words are assembled; the verifier,
   fixed at deployment by address and code hash, must accept the proof.
8. `root_{n+1} = R'` is stored at ring slot `(n + 1) mod 8192`; count
   becomes `n + 1`; the event `Transfer(index = n, record = keccak256(record))`
   is logged.
9. A token deposit is taken from the sender by `transferFrom`.
10. The payout, `amount out` units of the asset, goes to the counterparty
    with bounded gas (2,300 for ETH, 60,000 for the token); if refused, it
    is credited to the counterparty, and `claim(to, asset)` pays it later.
11. Fee plus tip, in ETH units, are sent to `payee`.

## Roots

`root_0` is the root of the empty Poseidon2 tree, a constant in
`src/shield_ring.vy`: Poseidon2 over Goldilocks, width 8, x^7, node(l, r)
the first four lanes of perm(l || r), the zero leaf [0, 0, 0, 0], height 32
(NON-OS/STARKs `spec/poseidon2`; `tests/vectors/poseidon2`). The proof of each transfer shows its own insertion of the
subtree `[cm0, cm1, cm2, 0]` at position `n` takes `R_old` to `R'`; the pool
computes no tree hash. A root stays usable for exactly the next 8,191
transfers; a wallet sees the window before it proves.

## Events and discovery

The event carries the index and a hash of the record, not the ciphertext. A
wallet finds each transfer by its event, fetches the transaction calldata
(one more RPC call per transfer), checks it against the hash of the event, and
reads the ciphertext and commitments from it.
