# Private transfers: what Lean proves

[Private NOX transfers](../private-transfers.md) · the theorems, what they
assume, and what they do not cover.

FORMAL owns `formal/Formal/Nox/Shield*.lean`, which
builds on `verification/lean/Nonos/Stark/Pool.lean` and `NullifierSet.lean`.
Every statement is closed without placeholders or new axioms.

1. Conservation: for any witness satisfying the relation with values below
   2^61, per-asset input value equals output value plus withdrawal plus fee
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

Theorem 1 is proved in `formal/Formal/Nox/ShieldConserve.lean`:
[`eth_conserves`](../../../formal/Formal/Nox/ShieldConserve.lean#L33 "eth_conserves") for an ETH transfer summed equation of six terms a side,
[`token_conserves`](../../../formal/Formal/Nox/ShieldConserve.lean#L44 "token_conserves") for the two equations of a token transfer, each from the
equation mod the Goldilocks prime and every term below 2^61.
[`wrap_without_bound`](../../../formal/Formal/Nox/ShieldConserve.lean#L55 "wrap_without_bound") shows the bound is needed.

The rest is proved in `formal/Formal/Nox/Shield.lean` and `ShieldLedger.lean`, over a
state machine bound to this version of `nox/vyper/src/NoxShieldPool.vy`,
with the hashes as parameters and their injectivity as hypotheses. Its calls
are `settle` (the deposit taken, the fee and the tip sent to the payee, the
payout paid or, when refused, credited, as `shield_payout.vy`
[`pay`](../../../nox/vyper/src/shield_payout.vy#L19 "pay") does)
and `claim`:

- [`exec_nodup`](../../../formal/Formal/Nox/Shield.lean#L162 "exec_nodup"): no nullifier is accepted twice.
- [`paid_from_notes`](../../../formal/Formal/Nox/Shield.lean#L200 "paid_from_notes"): a settled record spends only unspent leaves of the
  tree, two different ones, and per asset pays out (withdrawal, fee, tip)
  at most their value plus its deposit.
- [`pool_ledger`](../../../formal/Formal/Nox/ShieldLedger.lean#L568 "pool_ledger"): over every run, per asset, the pool holds exactly the
  unspent notes plus payouts credited but not claimed, and never less than
  zero. Its statement names the hypothesis `DummyTag H`: a dummy input
  nullifier (tag 3, from its seed) is never a real one (tag 2), which the
  The domain separation of AIR gives.

Before the dummy tag, a holder could name their own unspent note as a
dummy and lose it, so the ledger carried a `burned` term. Under the tag a
dummy spends no leaf, and no new leaf is born spent, so that term is zero.
Theorem 4, the root ring, is not proved yet. `ShieldTree.lean` proves the
keccak frontier of the previous version ([`close_root`](../../../formal/Formal/Nox/ShieldTree.lean#L188 "close_root"), [`close_full`](../../../formal/Formal/Nox/ShieldTree.lean#L224 "close_full")), which
this version replaces by a proved insert per transfer.

Lean does not prove that the AIR implements the relation. That is held by
differential vectors between the Rust relation, the AIR and a Python model.
It does not prove the soundness of the proof layers either, which is
NON-OS/STARKs' bound, at least 100 provable bits per layer.
