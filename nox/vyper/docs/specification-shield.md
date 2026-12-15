# Shielded pool

This page specifies `NoxShieldPool`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxShieldPool

Purpose: private transfers of ETH and $NOX. One transfer is one 1,506-byte
record, one proof and one `settle`, sent from any account. The proof
verifier is not part of this set: the constructor takes its address and
the code hash it must have.

State: `count` (transfers settled), a ring of the last 8,192 note-tree
roots, `spent` nullifiers, `owed` credits per recipient and asset.
Immutables: `VERIFIER`, `TOKEN`. Constant: `EMPTY_ROOT`, the empty tree
Poseidon2 root (Goldilocks, width 8, height 32).

| Function | Caller | Effect |
|---|---|---|
| `settle(record, proof, payee)` (payable) | anyone | Decodes the 14 header fields of the record; requires the insert index to equal `count`, the membership root to be one of the last 8,192 roots, canonical field words, values below 2^61 units, value moving in or out but not both, the asset to be ETH or `TOKEN`, a depositor equal to the sender, `msg.value` equal to an ETH deposit, and both nullifiers unspent; builds the 66 public words; requires the verifier to accept; records the new root; takes a token deposit with `transferFrom`; pays the amount out with bounded gas (2,300 for ETH, 60,000 for the token), crediting the recipient if the payment fails; sends fee plus tip in ETH to `payee`. |
| `claim(to, asset)` | anyone | Pays `to` its whole credit in `asset`, ETH with 100,000 gas (`CLAIM_GAS`), so a recipient the bounded payout could not pay is paid. |

Views: `count`, `root(i)`, `EMPTY_ROOT`, `spent`, `owed`, `VERIFIER`,
`TOKEN`.

Event: `Transfer(index, record)`, with the keccak256 of the record.

Reverts: `"verifier code"`, `"record shape"`, `"index range"`,
`"stale"`, `"root window"`, `"field word"`, `"value range"`, `"both
ways"`, `"asset"`, `"depositor"`, `"value"`, `"spent"`, `"proof"`,
`"deposit"`, `"nothing owed"`, `"transfer"`.

### Amounts in the shielded pool

The record carries every value (fee, tip, amount in, amount out) in units
of 10^9 base units, each checked below 2^61. The pool multiplies by 10^9
when it moves tokens or ETH, so it never rounds and never holds a
remainder. A deposit or payout is therefore always a whole number of
units; an amount that is not a multiple of 10^9 base units cannot be
expressed in a record. `nox/vyper/tools/deploy_plan.py` refuses a token whose supply
is 2^61 * 10^9 base units or more, so one note can hold the whole supply,
and six values below 2^61 sum below the Goldilocks modulus
(`formal/Formal/Nox/Token.lean`, `note_holds_supply`;
`ShieldConserve.lean`, `six_lt`).
