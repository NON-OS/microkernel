# Private transfers: what Lean proves

[Private NOX transfers](../private-transfers.md) · the theorems, what they
assume, and what they do not cover.

FORMAL owns `formal/Formal/Nox/Shield*.lean`, which
builds on `verification/lean/Nonos/Stark/Pool.lean` and `NullifierSet.lean`.
Every statement is closed without placeholders or new axioms.

1. Conservation: for any witness satisfying the relation with values below
   2^62, per-asset input value equals output value plus withdrawal plus fee
   and tip minus deposit, as integers.
2. No double spend: over every trace of the operations of the pool, each
   nullifier is accepted at most once. Taking the nullifier as
   an injective function of (nk, cm, position) is a stated hypothesis, not an
   axiom. Under it, each leaf is spent at most once.
3. Solvency: over every trace, each asset the pool holds equals its unspent
   notes plus credited payouts not yet claimed.
4. The roots: the ring holds the last 8,192 roots, each following the one
   before it by one subtree insert, with the insert relation of the AIR as the
   hypothesis.

Proved so far, against the previous version of the pool (af457f22, with
`settle` and an ERC-4337 `execute`, a gas reserve and a keccak frontier),
in `formal/Formal/Nox/Shield.lean` and `ShieldLedger.lean`, over a state
machine bound to `nox/vyper/src/NoxShieldPool.vy`, with the
hashes as parameters and their injectivity as hypotheses. A record runs by
`settle` (deposit taken, fee and tip sent to the payee) or by the ERC-4337
`execute` (no deposit, fee to the reserve, tip paid or credited), and each
payout is either paid or credited, as `shield_reserve.vy` `pay` does:

- `exec_nodup`: no nullifier is accepted twice.
- `paid_from_notes`: an executed record spends only unspent leaves of the
  tree, two different ones, and per asset pays out (withdrawal, fee, tip)
  at most their value plus its deposit.
- `pool_ledger`: over every run, per asset, the pool holds exactly the
  unspent notes, plus payouts credited but not claimed, plus for ETH the
  gas reserve, plus `burned`; and never less than zero.

`burned` exists because of a design gap the model found: a dummy input
nullifier had no path check, so a holder could name their own unspent note
as a dummy and lose it. The domain tag of the dummy nullifier, adopted for
the AIR, closes it; once the AIR carries it the model drops `burned`. The
keccak frontier of the previous version is proved in `ShieldTree.lean` over
any hash:
`close_root`, after fewer than 2^L inserts `close` returns the root of the
full depth-L tree over the inserted leaves padded with the zero leaf, and
`close_full`, at capacity the last insert leaves that root at level L. The
model is being rebound to this version, which drops the frontier, the
reserve and `execute`.

Lean does not prove that the AIR implements the relation. That is held by
differential vectors between the Rust relation, the AIR and a Python model.
It does not prove the soundness of the proof layers either, which is
NON-OS/STARKs' bound, at least 100 provable bits per layer.
