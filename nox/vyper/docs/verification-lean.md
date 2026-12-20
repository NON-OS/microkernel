# Verification: Lean theorems

This page covers the Lean theorems held against the contracts.

## Lean theorems

The specification is in `formal/Formal/Nox`, built with Lean
4.15.0 (`formal/lean-toolchain`):

```sh
cd formal
lake build
scripts/check_axioms.sh
```

`check_axioms.sh` fails if any headline theorem rests on an axiom other
than `propext`, `Classical.choice` and `Quot.sound`, or if the sources
contain `sorry`, `admit` or an axiom declaration.

| Module | Theorems |
|---|---|
| `Fee.lean` | `split_sum`, `team_bounds`, `creators_bounds`, `work_bounds`, `split_exact`, `no_overflow`, `no_underflow` |
| `Cap.lean`, `Solvency.lean` | `capAt_le_ceiling`, `capAt_saturates`, `capAt_mono`, `capAt_eq`, `reachable_solvent`, `reachable_held_le_cap` |
| `Privilege.lean` | `caller_irrelevant`, `team_no_power`, `withdraw_own`, `team_only_receives`, `settle_pays` |
| `Reward.lean` | `distribute`, `harvest`, `pending_le_owed`, `ceilDiv_le`, `join`, `leave` |
| `BondLedger.lean`, `BondCover.lean` | `bond_ledger`, `bond_solvent`; `bond_cov`, `claim_ok`, `slash_ok`, `forfeit_ok` |
| `BondPair.lean` | `lock_only_lockers`, `lockers_fixed`, `locked_le_bond`, `unpaired_cannot_lock` |
| `Jury.lean` | `majority_decides`, `no_quorum_no_verdict`, `jury_fee_conserved` |
| `Deploy.lean` | `verifiers_stateless`, `gates_name_only_the_set`, `every_call_is_admitted`, `every_call_starts_in_public`, `every_admission_is_exercised` |
| `Token.lean` | `transfer_keeps_sum`, `note_holds_supply` |
| `Shield.lean`, `ShieldLedger.lean`, `ShieldTree.lean`, `ShieldConserve.lean` | `paid_from_notes`, `pool_ledger`, `insList_good`, `eth_conserves`, `token_conserves`, `six_lt` |
| `Escrow.lean`, `EscrowInv.lean`, `EscrowRun.lean`, `Forwarder.lean` | `held_exact`, `esc_solvent`, `never_stuck`, `refund_whole`, `settles_once`; `fwd_own`, `fundFrom_exact`, `fwd_inv`, `fwd_solv` (held to `NoxChunkEscrow` by `test_escrow_invariant.py`) |
| `Bounty.lean`, `BountyInv.lean`, `BountyRun.lean` | `bounty_balance`, `bounty_held`, `bounty_cover`, `payout_whole`, `closes_once`, `no_proof_refund`, `default_pays_claimants` (held to `NoxProofBounty` by `test_bounty_invariant.py`) |

The theorem names are listed by `grep -oE "^theorem [A-Za-z_0-9']+"
formal/Formal/Nox/*.lean`. What the set assumes of the token is the
hypothesis `Token.Assumed` (18 decimals, supply below 2^61 * 10^9),
never an axiom.
