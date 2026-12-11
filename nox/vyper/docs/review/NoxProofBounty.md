# Internal review: NoxProofBounty

Internal code review. See `docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Commit | `ebb52b99e3` (kernel-full main) |
| Files | `src/NoxProofBounty.vy`, `proof_state.vy`, `proof_claims.vy`, `proof_judging.vy`, `proof_seal.vy` (742 lines) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `docs/specification-proof-bounty.md` |
| Tests | `tests/test_bounty.py`, `tests/test_bounty_invariant.py`, `tests/test_differential_bounty.py`, `tests/test_fork_market.py` |
| Audit-scope questions | 1, 2, 7 |

## Surface

| Function | Caller | Effect |
|---|---|---|
| `post`, `postSealed` | anyone | a bounty: reward and jury fee held; open tests, or tests sealed to the panel |
| `commit(bountyId, machineId, commit)` | the operator of a machine, before `commitEnd` | a hidden claim; a claim lock on its bond |
| `reveal(...)` | that operator, in [commitEnd, revealEnd) | the proof hash, opened once |
| `judge(bountyId)` | anyone, after `revealEnd` | no reveal: all back to the poster; else a jury that excludes the claimants |
| `setSealKey`, `seal` | an operator for its own key; the poster before the panel commit end | wrapped test keys for the drawn jurors |
| `onVerdict(...)` | the paired jury only | the reward to the earliest passing revealed claim, to the poster, or shared among the claimants |
| `withdrawCredit(to)` | a credit holder | credit sent |

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### P1 (Note) Claims cannot be copied

A claim is committed as keccak-256 of the tag, bounty, machine, proof
hash and salt before `commitEnd`, and opened only after it, so no
claimant sees another proof hash before its own commit closes. The
earliest passing revealed claim wins. Tests:
`test_reveal_opens_a_commitment_once`,
`test_the_earliest_passing_revealed_claim_wins`.

### P2 (Low) A failed jury on an open bounty returns all to the poster

For a bounty with open tests, a failed jury returns the reward and the
fee to the poster, whatever the claims. A jury fails at once when it
cannot seat five eligible machines (`NoxJury.md` J2), so on a young
network a poster recovers the reward even when a claim passes. Test:
`test_a_failed_jury_returns_reward_and_fee`.

### P3 (Note) Sealed tests cannot be withheld for profit

A sealed bounty whose poster does not seal, or seals bytes the jurors
cannot use (only the wrap lengths are checked), defaults to the revealed
claimants: they share the reward, and the jury fee goes to the treasury
when the jury also failed. Tests:
`test_an_unsealed_sealed_bounty_defaults_to_its_claimants`,
`test_a_failed_jury_on_an_unsealed_bounty_defaults_with_the_fee_to_the_treasury`,
`test_a_sealed_bounty_follows_the_seal_failed_bit`.

### P4 (Note) Rounding

A shared reward or fee is floored per recipient and the remainder goes
to the treasury, or all of it when there is no recipient; nothing pays
more than was held (`test_bounty_invariant.py`).

### P5 (Note) Claim locks are released on every close

`_close` unlocks the claim lock of every claimant, on every outcome, so
no claimant bond stays locked after a bounty ends. A claimant whose
machine was slashed meanwhile is skipped by the bond (`unlock` on a
slashed machine returns).

### P6 (Note) No cap

The bounty holds whatever is posted; `docs/threat-model.md` states it.
Rewards are paid only by the rules above.

### P7 (Note) Pairing and reentry

`onVerdict` accepts only the paired jury; `post`, `postSealed`,
`commit`, `judge`, `onVerdict` and `withdrawCredit` are `@nonreentrant`;
`reveal`, `setSealKey` and `seal` make only static calls. Tests:
`test_construction_pairs_with_the_bond_and_the_jury`,
`test_on_verdict_refusals`.

## Residual assumptions

- The jury as its own review states, J1 and J2 included.
