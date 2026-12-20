# Internal review of NoxMachineBond: scope and method

This page covers what the review of NoxMachineBond read, how it read it, the
external surface, and what stays open or assumed.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Re-read | a second pass, before this tree was published: `bond_admit.vy`, `bond_draw.vy`, `bond_state.vy` (draw weight, seats, the epoch record), `bond_exit.vy` (`requestExit`, `withdrawBond`), `bond_slash.vy` (`slashFor`), and the seat and prune functions of `NoxMachineBond.vy` |
| Files | `nox/vyper/src/NoxMachineBond.vy`, `bond_state.vy`, `bond_admit.vy`, `bond_exit.vy`, `bond_slash.vy`, `bond_reward.vy`, `bond_draw.vy` (the quote path `bond_tpm.vy`, `bond_blake3.vy` and `NoxQuoteCheck.vy` has its own review) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Bond.lean`, `BondLedger.lean`, `Reward.lean`, `DrawEpoch.lean`, `DrawCap.lean`; `nox/vyper/docs/specification-bond.md` |
| Audit-scope questions | 1, 2, 5, 6, 7 |

## Method

Line by line read of every external function and the internal functions
they reach; each status transition checked (UNREGISTERED, ACTIVE,
EXITING, CLOSED, SLASHED); the reward index traced through every
distribute and harvest; the draw tree traced through every change of
weight; the registration read for what the quote binds. The re-read
traced every write to the draw tree and to the epoch record of a machine
against the reads a draw makes in the same epoch.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `register(r, posture, quote, ...)` | the operator named in `r` | a machine quoted and bonded, with no list; owner and operator from `r` |
| `reattest(...)` | the operator | a new attestation and release |
| `topUpBond`, `warm` | owner or operator, anyone | more bond; warming bond joins the draw after 7 days |
| `requestExit`, `withdrawBond` | the owner | out of the draw from the next epoch; bond to credit after 21 days with nothing locked or owed |
| `claimRewards`, `withdrawCredit` | the owner, a credit holder | reward share to credit; credit sent |
| `proveEquivocation`, `proveContradiction` | anyone | the whole bond slashed: half to the prover, half to the active bond |
| `lock`, `unlock`, `slashFor`, `forfeit` | the paired lockers, slashers (settlement, registry, TPM challenge) and jury only | stake locks, slashes on verdicts, forfeited seats |
| `seat`, `unseat`, `settleOwing` | the jury; anyone for `settleOwing` | a seat reserved on the bond of the epoch start; what is free locked, the rest owed |
| `drawable`, `drawWeight`, `sample`, `drawCounts`, `prune` | views; anyone for `prune` | the draw as it stood when the epoch began; `prune` brings one machine to its weight now |

## Open

- None in this review that needs a contract change.

## Residual assumptions

- The quote check accepts only what the kernel definition accepts (its
  own review).
- $NOX transfers move the exact amount.
- A majority of bonded stake is genuine machines with honest jurors, so
  a TPM challenge decides on the evidence (B8, `NoxTpmChallenge.md`).
