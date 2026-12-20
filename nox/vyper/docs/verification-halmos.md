# Verification: halmos checks

This page covers the halmos checks run against the compiled bytecode.

## Halmos checks

halmos runs on the bytecode in `symbolic/src/VyperBytecode.sol`, which
`nox/vyper/tools/gen_bytecode.py` writes from the pinned compiler (`--check`
compares). The checks are in `symbolic/test/Ledger.t.sol` (fee split,
cap, privilege, on `tests/harness/ledger_harness.vy`) and
`symbolic/test/BondReward.t.sol` (slash shares, on
`tests/harness/bond_reward_harness.vy`, bonds below 2^64) and
`symbolic/test/BountyShare.t.sol` (the equal shares of the proof bounty, on
`tests/harness/proof_share_harness.vy`) and `symbolic/test/ProofAnchor.t.sol`
(on `nox/vyper/src/NoxProofAnchor.vy` itself).

```sh
tools/run_halmos.sh
```

runs the nineteen checks below and fails unless each passes. Fifteen run
on the default solver of halmos; the three share checks run with
`--storage-layout generic --loop 4` and fail if a loop is left
unexplored, and `check_first_anchor_kept` with `--storage-layout
generic`. The three split bounds and `check_slash_two_covered` run under
`nox/vyper/tools/halmos_solver.sh`, described in
[the integer solver](verification-solver.md).

| Check | Property | Lean |
|---|---|---|
| `check_split_sum` | the parts sum to a tenth of the amount | `split_sum` |
| `check_split_is_lean_parts` | the bytecode fee and parts equal `feeOf` and `parts` for every amount | `parts`, `feeOf` |
| `check_split_team` | the team part is 30% of the fee, under one wei short | `team_bounds` |
| `check_split_creators` | the creators part is 20% of the fee, under one wei short | `creators_bounds` |
| `check_split_work` | the work part is 50% of the fee, at most 1.8 wei over | `work_bounds` |
| `check_cap_bounds` | start <= cap <= ceiling at every time | `capAt_le_ceiling` |
| `check_cap_monotone` | the cap never falls | `capAt_mono` |
| `check_cap_doubles` | one more year doubles the cap, up to the ceiling | `capAt_eq` |
| `check_no_caller_changes_parameters` | no caller, through any ledger function or an unknown selector with any arguments, changes `team` or the cap schedule | `caller_irrelevant` |
| `check_slash_two_accounted`, `check_slash_three_accounted` | after a slash with two or three stakers, every token is a bond, credit, reserve or carry | `Reward.lean` |
| `check_slash_two_covered` | two stakers, one slashed: what the survivor may harvest is within the reserve | `Reward.pending_le_owed` |
| `check_slash_last_burns` | slashing the last active staker credits half to the prover and burns the rest; the supply drops by exactly that (review T1) | `Reward.lean` |
| `check_harvest_two_covered` | after the survivor harvests, what it is still owed is within the reserve | `Reward.lean`, `harvest` |
| `check_harvest_two_accounted` | the same, every token accounted | `Reward.lean` |
| `check_shares_whole` | three equal shares and the remainder make exactly the amount, out of exactly as much held, for any recipients | `Bounty.lean`, `shares_amt` |
| `check_shares_equal` | two distinct recipients get `amount / 2` each and the remainder, burned by the caller, is the rest, under two wei | `shares`, `evenSplit` |
| `check_shares_none` | with no recipient all of it is the remainder, burned by the caller | `evenSplit` |
| `check_first_anchor_kept` | after any caller anchors a nonzero hash under kind 1, any later `anchor` call by any caller with any arguments, at a later block, leaves that the block of triple unchanged | none |

The money moves of the chunk escrow are `settle_ledger.vy`, whose split and
cap the checks above cover; no escrow-specific halmos check is added.
`NoxListingRegistry` has no halmos check: its rules depend on answers of
the bond, which the stateful suite of
[the test suites](verification-tests.md#stateful-fuzzing) covers with the test bond.
