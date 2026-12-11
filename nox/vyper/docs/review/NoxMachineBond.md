# Internal review: NoxMachineBond

Internal code review. See `docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Commit | `ebb52b99e3` (kernel-full main) |
| Files | `src/NoxMachineBond.vy`, `bond_state.vy`, `bond_admit.vy`, `bond_exit.vy`, `bond_slash.vy`, `bond_reward.vy`, `bond_draw.vy` (the quote path `bond_tpm.vy`, `bond_blake3.vy` and `NoxQuoteCheck.vy` has its own review) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Bond.lean`, `BondLedger.lean`, `Reward.lean`; `docs/specification-bond.md` |
| Audit-scope questions | 1, 2, 5, 6, 7 |

## Method

Line by line read of every external function and the internal functions
they reach; each status transition checked (UNREGISTERED, ACTIVE,
EXITING, CLOSED, SLASHED); the reward index traced through every
distribute and harvest; the draw tree traced through every change of
weight; the registration read for what the quote binds.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `register(r, posture, quote, ...)` | anyone | a machine enrolled, quoted and bonded; owner and operator from `r` |
| `reattest(...)` | the operator | a new attestation and release |
| `topUpBond`, `warm` | anyone, owner | more bond; warming bond joins the draw after 7 days |
| `requestExit`, `withdrawBond` | the owner | out of the draw at once; bond to credit after 21 days with nothing locked |
| `claimRewards`, `withdrawCredit` | the owner, a credit holder | reward share to credit; credit sent |
| `proveEquivocation`, `proveContradiction` | anyone | the whole bond slashed: half to the prover, half to the active bond |
| `lock`, `unlock`, `slashFor`, `forfeit` | the paired lockers, slasher and jury only | seat and stake locks, slashes on verdicts, forfeited seats |

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### B1 (Medium) A registration can be taken by another owner

Registration does not bind control of the machine to its intended owner. A conflicting first registration can deny the intended owner access. Bind registration approval to the owner and machine identity, and test that a different owner cannot consume it.

### B2 (Medium) An exit removes draw weight at once

`requestExit` and a slash take the weight out of the draw tree in the
same transaction. Together with a draw seed that is public before the
draw is called, this lets an owner steer jury seats; see `NoxJury.md`
J1, where the fix is recommended.

### B3 (Note) A slash costs the owner half when it proves first

The prover of an equivocation or contradiction gets half the bond. An
operator who equivocates and then proves it first, from an address its
owner controls, loses half rather than all. The threat model states the
prover share; the effective penalty for a self-proved lie is half the
bond. Test: `test_equivocation_and_contradiction_take_the_whole_bond`.

### B4 (Note) A statement ahead of the attestation count is a lie

`proveContradiction` slashes a signed statement whose attestation index
does not exist, as well as one that names another release. Honest
statements always name the current attestation (`settle_listings` holds
them to it), so an operator must never sign ahead of a reattestation.

### B5 (Note) A slashed or closed machine id is spent

A machine id that is SLASHED or CLOSED cannot register again. This is
what makes a slash final, and it is also what makes B1 permanent.

### B6 (Note) Rewards never pay more than was set aside

`_distribute` raises the index by the floor of pot times ACC over the
active bond and sets aside the ceiling of what that index owes, which is
at most the pot; the rest stays undistributed for the next call, or goes
to the treasury when no bond is active. Debts round up, so a harvest
never takes more than was set aside (`Reward.lean`, `pending_le_owed`;
the halmos slash checks are carried by these theorems,
`tests/test_carried_checks.py`). Tests: `tests/test_bond_reward.py`,
`tests/test_bond_invariant.py`.

### B7 (Note) Paired callers only

`lock`, `unlock`, `slashFor` and `forfeit` check that the caller is a
locker, the slasher or the jury fixed at construction. `unlock` on a
slashed machine returns without effect, so a client can close its
records after a slash. `forfeit` takes only free bond, after the jury
has unlocked the seats. Test:
`test_only_lockers_lock_and_slash_and_only_the_jury_forfeits`.

### B8 (Note) Enrolment proof

The enrolment leaf is a hash of a hash of the TPM keys, 32 bytes into
the last hash, and a node hashes 64 bytes, so a node cannot pass as a
leaf. The root must be one of the roots fixed at deployment. Test:
`test_a_machine_registers_and_every_refusal_holds`.

### B9 (Note) Admission checks

A registration needs a release that counts (genesis within 180 days, or
reproduced in the registry), a posture with confined DMA, room under the
cap, a solvent bond, and a quote from the pinned quote check. Tests:
`test_genesis_releases_count_for_180_days_only`,
`test_a_release_outside_genesis_needs_the_registry`,
`test_a_posture_without_confined_dma_is_refused`, `test_the_cap_holds`,
`test_a_balance_that_moves_without_a_transfer_stops_new_bonds`,
`test_the_bond_takes_only_the_pinned_quote_check`.

## Open

- B1 needs a contract change and an owner decision before deployment.
- B2 is closed by the fix for `NoxJury.md` J1.

## Residual assumptions

- The quote check accepts only what the kernel definition accepts (its
  own review).
- $NOX transfers move the exact amount.
