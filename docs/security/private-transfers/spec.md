# Private transfers: specification

[Private NOX transfers](../private-transfers.md) · the record, the public
words, and what `settle` checks and does.

## The record

A transfer is a fixed 1,506-byte record: a 272-byte header of fourteen
big-endian fields packed with no padding, then 1,234 bytes of note
ciphertext ([`RECORD`](../../../nox/vyper/src/shield_record.vy#L19 "RECORD"), [`CIPHER`](../../../nox/vyper/src/shield_record.vy#L38 "CIPHER")).

| Bytes | Field | Rule |
|---|---|---|
| 0-3 | insert index `n` | below 2^30; must equal the count of the pool |
| 4-7 | root index `i` | below 2^30; within the last 8,192 roots |
| 8-39 | new root `R'` | Goldilocks word |
| 40-103 | nullifiers `nf0`, `nf1` | Goldilocks words, each unspent |
| 104-199 | commitments `cm0`, `cm1`, `cm2` | Goldilocks words |
| 200-215 | fee, tip, 8 bytes each | units, below 2^61 |
| 216-235 | asset | ETH (zero) or the NOX token |
| 236-251 | amount in, amount out, 8 bytes each | units, below 2^61; at most one nonzero |
| 252-271 | counterparty | address |

A Goldilocks word is four 64-bit limbs, each below p = 2^64 - 2^32 + 1, so no
value has two encodings. Every header byte belongs to a field and every
field is a public word, so no byte of the record is unbound
([header words](../../../nox/vyper/src/NoxShieldPool.vy#L80-L93 "extract32")). A unit is 10^9 base units of the asset
([`UNIT`](../../../nox/vyper/src/shield_record.vy#L21 "UNIT")). The ciphertext is the payment note sealed to its
recipient (1,186 bytes) and the outgoing seal of the sender (48 bytes); see
[notes](notes.md).

## The public words

The proof is checked against 66 words, each below p, which the pool builds
from the record and its own state ([`words`](../../../nox/vyper/src/shield_statement.vy#L26 "words"), [`PUB`](../../../nox/vyper/src/shield_statement.vy#L21 "PUB")), in order:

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

1. The record is exactly 1,506 bytes ([`record shape`](../../../nox/vyper/src/NoxShieldPool.vy#L76 "record")).
2. `n` equals the count of the pool, else "stale" ([`stale`](../../../nox/vyper/src/NoxShieldPool.vy#L94-L95 "stale")). A transfer that lost a race
   reverts here, before anything costly.
3. `i` is within the window: `count - 8191 <= i <= count`. `R_mem` is
   `root_i`; `R_old` is `root_count` ([`root_at`](../../../nox/vyper/src/shield_ring.vy#L30-L33 "root_at")).
4. Every Goldilocks limb is canonical, values are below 2^61, indices below
   2^30, at most one amount nonzero, and the asset ETH or NOX
   ([`field_ok`](../../../nox/vyper/src/shield_record.vy#L64 "field_ok"), [`value_ok`](../../../nox/vyper/src/shield_record.vy#L46 "value_ok"),
   [`index_ok`](../../../nox/vyper/src/shield_record.vy#L55-L58 "index_ok"), [`one_way`](../../../nox/vyper/src/shield_record.vy#L80 "one_way"),
   [asset](../../../nox/vyper/src/NoxShieldPool.vy#L106 "asset")).
5. The counterparty of a deposit is the sender. `msg.value` equals the ETH
   deposited, else "value" ([checks](../../../nox/vyper/src/NoxShieldPool.vy#L108-L110 "depositor")).
6. Both nullifiers are unspent, and are marked spent. A record naming one
   nullifier twice is refused at its second ([`spend`](../../../nox/vyper/src/shield_spend.vy#L16-L18 "spend")).
7. `c = keccak256(ciphertext)`; the 66 words are assembled; the verifier,
   fixed at deployment by address and code hash, must accept the proof
   ([verify](../../../nox/vyper/src/NoxShieldPool.vy#L113-L115 "keccak256")).
8. `root_{n+1} = R'` is stored at ring slot `(n + 1) mod 8192`; count
   becomes `n + 1`; the event `Transfer(index = n, record = keccak256(record))`
   is logged ([`push`](../../../nox/vyper/src/shield_ring.vy#L40-L43 "push"), [event](../../../nox/vyper/src/NoxShieldPool.vy#L116-L117 "Transfer")).
9. A token deposit is taken from the sender by `transferFrom` ([deposit](../../../nox/vyper/src/NoxShieldPool.vy#L118-L119 "transferFrom")).
10. The payout, `amount out` units of the asset, goes to the counterparty
    with bounded gas (2,300 passed for ETH, which the stipend of a call with
    value raises, 60,000 for the token); if refused, it is credited to the
    counterparty, and `claim(to, asset)` pays it later with 100,000 gas
    ([`pay`](../../../nox/vyper/src/shield_payout.vy#L19 "pay"), [`CLAIM_GAS`](../../../nox/vyper/src/NoxShieldPool.vy#L43 "CLAIM_GAS")).
11. Fee plus tip, in ETH units, are sent to `payee` ([send](../../../nox/vyper/src/NoxShieldPool.vy#L121-L122 "payee")).

## Roots

`root_0` is the root of the empty Poseidon2 tree, a constant in
[`nox/vyper/src/shield_ring.vy`](../../../nox/vyper/src/shield_ring.vy#L22 "EMPTY_ROOT"): Poseidon2 over Goldilocks, width 8, x^7, node(l, r)
the first four lanes of perm(l || r), the zero leaf [0, 0, 0, 0], height 32
(NON-OS/STARKs `spec/poseidon2`; `tests/vectors/poseidon2`). The proof of each transfer shows its own insertion of the
subtree `[cm0, cm1, cm2, 0]` at position `n` takes `R_old` to `R'`; the pool
computes no tree hash. A root stays usable for exactly the next 8,191
transfers; a wallet sees the window before it proves.

## Events and discovery

The event carries the index and a hash of the record, not the ciphertext. A
wallet finds each transfer by its event, fetches the calldata of the transaction
(one more RPC call per transfer), checks it against the hash of the event, and
reads the ciphertext and commitments from it.
