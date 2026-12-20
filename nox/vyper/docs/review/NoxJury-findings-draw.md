# Internal review of NoxJury: draw weight, failed draws and the jury count

This page holds the severity scale and findings J1, J2 and J9.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### J1 (Medium, fixed) Draw weight can be removed after the seed is public

At the first pass the draw read live weight, so an owner who saw the seed
could exit, warm or move bond to steer the seats. A panel is now drawn
only in the bond epoch of its draw block (`jury_draw.vy`, `_draw`), on
the tree as it stood when that epoch began (`bond_draw.vy`, `_read`),
and `drawable` reads the status and free bond of the epoch start. Past
the epoch, or once the hash is gone, the draw block moves. A seat
reserves against the bond of the epoch start; a lock taken after the
seed leaves a debt paid from bond as it frees. The Solidity
reference draws the same way. Tests:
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

At the first pass every jury on a young network failed, and each client
then decided for the party who opened it. Now the jury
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
