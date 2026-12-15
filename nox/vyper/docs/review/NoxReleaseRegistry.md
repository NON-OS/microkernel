# Internal review: NoxReleaseRegistry

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Re-read | a second pass, before this tree was published: `registry_challenges.vy`, `reproduced` in `registry_anchors.vy`, the claim state in `registry_state.vy` |
| Files | `nox/vyper/src/NoxReleaseRegistry.vy`, `registry_state.vy`, `registry_anchors.vy`, `registry_challenges.vy` (484 lines), and how `NoxMachineBond` reads `reproduced` |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `nox/vyper/docs/specification-releases.md` |
| Tests | `tests/test_registry.py`, `tests/test_registry_challenge.py`, `tests/test_registry_rechallenge.py`, `tests/test_market_invariant.py` |
| Audit-scope questions | 1, 2, 5 |

## Surface

| Function | Caller | Effect |
|---|---|---|
| `publish(sourceHash, recipeDigest, digest)` | anyone | an anchor of a source and recipe under the caller |
| `attest(anchorId, machineId, digest)` | the operator of a machine | a claim that the anchor reproduces to `digest`; locks a seat lock for 7 days |
| `releaseLock(anchorId, machineId)` | anyone, after 7 days, claim not challenged | the attester lock released |
| `reproduced(anchorId, digest)` | view | true for an upheld claim, an open claim with 3 or more attesters whose window has ended, or a challenged claim that counted so when challenged |
| `challenge(anchorId, digest)` | anyone, claim open, jury ready, with the jury fee and stake | a jury that excludes the attesters, one at a time per claim |
| `onVerdict(...)` | the paired jury only | upheld: stake to the attester owners; refuted: attesters slashed, stake back; failed: claim open again, stake back, fee burned |
| `withdrawCredit(to)` | a credit holder | credit sent |

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### R1 (Medium, fixed) Repeated challenges can keep a release suspended

At the first pass a challenge suspended the release at once, and a failed
jury refunded the challenger in full, so repeated challenges with
failing juries kept the machines of a release inactive at no cost. Now
a claim that counted when challenged keeps counting until a refutation
lands (`counted`); a failed jury burns the fee and returns
only the stake, so each challenge costs its fee; a claim whose jury
failed may face a new challenge, one jury at a time, each with a
distinct jury subject; and `challenge` writes its effects
before it calls the jury. Tests:
`test_repeated_challenges_keep_the_machines_active_and_each_costs_its_fee`,
`test_a_claim_whose_jury_failed_is_challenged_again_one_jury_at_a_time`,
`test_a_challenge_writes_its_effects_before_it_calls_the_jury`,
`test_a_failed_jury_then_a_second_challenge_match`.

### R2 (Note) A refuted release stops its machines at once

The bond does not cache the answer: `isActive` asks `reproduced` (or
the genesis rule) for the latest attestation of the machine each time,
so a refuted release, or a genesis release past 180 days, makes its
machines inactive in the same block. This answers audit question 5
for machines already bonded.

### R3 (Note) Attesters can leave before a late challenge

An attester lock lasts 7 days and is then released if no challenge is
open; the machine may exit 21 days after that. A challenge after that still
refutes the claim, but `slashFor` finds no bond to take
(`machineOf(m).bond == 0`) and skips it. The deterrent covers the 7-day
window and the exit delay, not the life of the release.

### R4 (Note) Quorum by any three machines

Three attesting machines, each locking one seat lock for 7 days, make a
digest count. They need not be independent; a challenge with a jury
that excludes them is the remedy, and a refuted claim slashes the whole
bond of each attester that still has one. Tests:
`test_a_release_counts_after_quorum_and_window_and_locks_then_release`,
`test_a_refuted_release_slashes_its_attesters_and_returns_the_stake`,
`test_an_upheld_release_pays_the_stake_to_its_attesters_and_a_failed_jury_returns_the_stake`.
A split remainder is burned (review T1).

### R5 (Note) Pairing, reentry and fixed parameters

`onVerdict` accepts only the paired jury; `attest`, `releaseLock`,
`challenge`, `onVerdict` and `withdrawCredit` are `@nonreentrant`; the
quorum, window, fee and stake are fixed at deployment
(`test_constants_fixed_and_no_setter`). Up to 9 attesters, which the
jury exclusion list holds.

## Open

- None.

## Residual assumptions

- The jury as its own review states.
