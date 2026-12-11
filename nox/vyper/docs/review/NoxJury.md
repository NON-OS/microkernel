# Internal review: NoxJury

Internal code review. See `docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Commit | `ebb52b99e3` (kernel-full main) for the first pass |
| Re-read | `82ef8a79f` (kernel-full main): `NoxJury.vy`, `jury_state.vy`, `jury_draw.vy`, `draw` in `jury_verdict.vy`, and the bond draw (`bond_draw.vy`, `seat`, `drawable`, `prune`) |
| Files | `src/NoxJury.vy`, `jury_state.vy`, `jury_draw.vy`, `jury_seats.vy`, `jury_votes.vy`, `jury_verdict.vy`, `jury_appeal.vy` (752 lines), and the bond views and calls it uses (`seatLock`, `drawWeight`, `sample`, `drawable`, `seat`, `prune`, `drawCounts`, `forfeit`, `ownerOf`, `operatorOf`) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Jury.lean`, `DrawEpoch.lean`, `DrawCap.lean`, `DrawCount.lean`; `docs/specification-jury.md` |
| Audit-scope questions | 1, 2, 6 |

## Method

Line by line read of every external function and the internal functions
they reach; the draw read together with the bond functions that change
draw weight (`bond_draw.vy`, `bond_state.vy`, `bond_exit.vy`,
`bond_slash.vy`); every path to a failed jury traced to its effect on the
client contracts.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `open(kind, subject, exclude)` | a paired client only | panel opened and queued; draw block fixed 5 blocks ahead, inside one bond epoch |
| `draw(jid)` | anyone, after the draw block, for the oldest panel queued | in the epoch of the draw block: five distinct machines drawable at the epoch start seated, or the jury fails; past that epoch or 256 blocks, the draw block moves |
| `juryReady`, `drawCount` | views | whether new jury work may start: at least 25 machines with draw weight |
| `commitVote`, `revealVote` | the operator of a seated machine | commit before `commitEnd`, reveal in [commitEnd, revealEnd) |
| `resolve(jid)` | anyone, after `revealEnd` or once all five revealed | verdict by bit majority of 3; under 3 reveals redraws once, then fails |
| `appeal(jid)` | anyone, inside the appeal window, with a deposit of five seat locks | a second panel that excludes the first |
| `finalize(jid)` | anyone, after the appeal window | the client is told the verdict |
| `withdrawCredit(to)` | a credit holder | credit sent |

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### J1 (Medium, fixed) Draw weight can be removed after the seed is public

At `ebb52b99e3` the draw read live weight, so an owner who saw the seed
could exit, warm or move bond to steer the seats. A panel is now drawn
only in the bond epoch of its draw block (`jury_draw.vy`, `_draw`), on
the tree as it stood when that epoch began (`bond_draw.vy`, `_read`),
and `drawable` reads the status and free bond of the epoch start. Past
the epoch, or once the hash is gone, the draw block moves. A seat
reserves against the bond of the epoch start; a lock taken after the
seed leaves a debt paid from bond as it frees. In the tree since
`9941cd2d0`; the Solidity reference follows in `0370e7b62` ("the
reference jury draws as J1 does"). Tests:
`test_an_exit_after_the_seed_leaves_the_seats`,
`test_a_warm_after_the_seed_leaves_the_seats`,
`test_a_forfeit_resolved_after_the_seed_leaves_the_seats`,
`test_a_draw_past_its_epoch_moves_its_draw_block`
(`tests/test_jury_epoch.py`), and
`test_the_first_seat_exits_after_the_seed_and_both_seat_it`
(`tests/test_differential_draw.py`). One live read remains: `drawable`
asks whether the release counts now, so a refutation that lands between
the seed and the draw unseats that machine. Only a jury verdict does
that, not an owner.

### J2 (Medium, fixed) A draw that cannot seat five fails the jury at once

At `ebb52b99e3` every jury on a young network failed, and each client
then decided for the party who opened it. Since `52bbf91ef` the jury
publishes `juryReady`: at least `MIN_JURY_MACHINES` (25) machines had
draw weight when the epoch began, less those that lost it since. Every
client refuses new jury work while it is false: escrowed orders, score
challenges, bounty posts, release challenges and TPM challenges. A draw
also seats only when at least 11 drawable machines remain beyond its
exclusions (`MIN_DRAWABLE`), and each machine weighs at most 6 times the
minimum bond, so with 25 counted no machine holds more than a fifth of
the draw. Both constants have no setter. Tests:
`test_settlement_starts_no_jury_work_while_short`,
`test_proof_bounty_posts_no_bounty_while_short`,
`test_a_draw_needs_eleven_machines_beyond_its_exclusions`,
`test_no_setter_moves_the_minimum_or_the_cap`
(`tests/test_jury_minimum.py`), and
`test_both_bonds_weigh_count_and_gate_alike`.

What remains: a panel opened while ready still fails when the count
falls before its draw, and the client then decides as before
(`test_an_open_dispute_is_not_refused_and_a_failed_panel_refunds`). The
cap counts machines, not parties; it holds against a party that splits
its bond across fake TPMs only once each is challenged
(`NoxMachineBond.md` B8).

### J9 (High, fixed) One machine could empty the jury count

Found by the independent review of the jury floor. The bond recorded one
loss each time a machine lost its draw weight, and the count of J2 took
every recorded loss of the epoch from the machines of the epoch start. A
machine that lost its weight and took it back was recorded again at the
next loss. An operator who listed with a stake that left less than a seat
lock free and then delisted paid gas only, kept the bond and the weight,
and took one machine out of `drawCount()` a cycle. With N machines
counted, N - 24 cycles closed `juryReady()` for the epoch, and more turned
every draw of the epoch short: the buyer of an escrowed order could
contest it, fail its own panel and take the refund; a challenge of a
false release failed until the release counted as reproduced; an appeal
failed and left the first verdict final.

The bond now records a machine once an epoch, at its first loss
(`bond_state.vy`, `downAt`, read in `_sync`). The first loss of a machine
already takes it out of both regimes of the count, so the count stays at
most the machines a draw can seat (`count_bound`), and k machines lower
it by at most k (`one_loss`, `loss_bound`, `Formal/Nox/DrawCount.lean`).
What remains is the bound itself: an operator of k machines can still
take k out of the count of one epoch for gas, the same k that an exit of
those machines takes. The Solidity reference holds the same rule
(`BondState._sync`). Tests, each failing on the source before the rule:
`test_cycles_of_one_machine_lower_the_count_by_one`,
`test_the_count_never_exceeds_the_machines_with_weight`,
`test_k_machines_lower_the_count_by_k_and_no_more`,
`test_a_contested_order_is_judged_whatever_the_buyer_cycles`,
`test_a_release_challenge_seats_after_the_cycles`,
`test_an_appeal_seats_after_the_cycles`
(`tests/test_jury_count_cycles.py`), and
`test_aMachineThatCyclesItsWeightCountsOutOnce` (`JuryMinimum.t.sol`).

### J3 (Note) Five distinct seats, the subject excluded

`_excluded` skips machines on the exclusion list and machines already
seated, so one machine never holds two seats. An order dispute excludes
the machine of the listing; a bounty excludes its claimants; an appeal
excludes the first panel as well (up to 14 machines). Test:
`test_draw_seats_five_distinct_and_locks`.

### J4 (Note) A juror who does not reveal loses the seat lock

A seated machine that does not reveal is among the losers in every
outcome, including a round under quorum, and `bond.forfeit` takes its
seat lock for the jurors who kept. Making a jury fail by withholding
reveals costs at least three seat locks per round, two rounds in a row.
Tests: `test_majority_verdict_and_forfeit`,
`test_no_quorum_redraws_then_fails`.

### J5 (Note) The seed moves only if nobody draws in time

When the draw block is more than 256 blocks old, or the bond epoch of
the draw block has ended, the draw block moves forward. A party that
dislikes the coming draw can only re-roll it if no one, including the
other party, calls `draw` in that time. The proposer of the draw block
can withhold it, and its builder can choose among block contents to
pick its hash; J10 states what that lever is worth.

### J6 (Note) Votes

A commit is `keccak256(abi_encode(jid, machine, vote, salt))`, accepted
once per seat from the operator of the machine before `commitEnd`;
reveals open only at `commitEnd`, so no reveal is visible while commits
are open. The outcome takes each of the 8 vote bits by a majority of 3.
Test: `test_verdict_matches_spec`, and `tests/test_differential_jury.py`
against the Lean model.

### J7 (Note) Appeals and rounding

An appeal deposits five seat locks. It is returned when the appeal panel
fails, reverses the decision, or has no winners; otherwise it is split
among the appeal winners, the remainder to the first. Test:
`test_appeal`.

### J8 (Note) Pairing and reentry

Only the clients fixed at construction may open a panel
(`test_only_paired_opener`, `test_pairing_refused`). `draw`, `resolve`,
`appeal`, `finalize` and `withdrawCredit` are `@nonreentrant`; the votes
make only a static call to the bond. The verdict callback goes to the
client that opened the panel and to no other address.

### J10 (High, open) The builder of the draw block seats the jury

Found when the audit seed of the TPM challenge (its T1) was bounded: the
same lever holds here, and a panel decides more than an audit. The seed
is `blockhash(drawBlock)`, five blocks after the panel opened, and the
weights it lands on are fixed when the epoch began. Whoever builds the
draw block, or wins its auction, computes the panel of every candidate
hash off chain (any free header byte gives a new one) and publishes one
that seats three machines of its own. No withholding is needed, and the
party need not be a validator. For a party with a share `f` of the draw
weight, a hash seats three of five with probability `P3(f)`, so it needs
about `1 / P3(f)` tries:

| `f` | `P3(f)` | tries |
|---:|---:|---:|
| 0.05 | 0.0012 | 863 |
| 0.10 | 0.0086 | 117 |
| 0.20 | 0.058 | 17 |
| 0.33 | 0.205 | 5 |

Each try is a few hashes and five `sample` reads, so all fit in one slot.
Three bonded machines then decide a first panel: an order dispute, a
release challenge, or a TPM challenge of a genuine machine, which the
party slashes and takes half of as challenger, with the seat locks of
the honest jurors it outvoted. An appeal excludes the jurors of the
first panel and draws from a new draw block, which the party can buy
again, so three more machines decide the appeal.
`test_the_builder_of_the_draw_block_seats_three_and_slashes`
(`tests/test_jury_draw_grind.py`, on the real bond, jury and TPM
challenge) does it with three machines of 28 in under 1,000 tries; the
hash the chain gives leaves the party a minority
(`test_the_chain_hash_leaves_the_party_a_minority`).

A fix needs a seed the builder cannot choose. The `prevrandao` of the
draw block, proved by the caller of `draw` with the RLP header of that
block checked against `blockhash`, leaves only the proposer of the block
before it a lever, one bit at the cost of its block. Its price is a
dependence on the header encoding: a fork that changes how a block hash
is formed would stop every draw, and with it every jury, since the
contract has no setter. The same choice is open for the audit seed
([the audit seed](tpm-audit-seed.md)). Not applied: a decision before
deployment.

## Open

- J10: the seed of the draw, a decision before deployment. Until it is
  made, the honest majority that J2 rests on does not hold against a
  party that can build or buy the draw block.

## Residual assumptions

- The EVM blockhash rule (256 blocks) and keccak-256 as specified.
- The bond implements `seat`, `forfeit` and the draw tree as its own
  review states.
- A majority of bonded stake is genuine machines with honest jurors
  (`NoxMachineBond.md` B8).
