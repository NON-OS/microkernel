# Internal review of NoxTpmChallenge: accounting, guards and votes

This page holds findings T8 to T15. The severity scale is on
[the first findings page](NoxTpmChallenge-findings-audit.md#findings).

## T8 (Note, fixed) A slashed fake spent the machine id

A not-genuine verdict left the machine id SLASHED, which no later
registration could use, so a fake under the `ekHash` of a real TPM shut
that TPM out for good. The key now moves to a fresh id on such a
verdict. See `NoxMachineBond.md` B10.

## T9 (Note) Fee and credit accounting

`held` rises by the fee at `challenge` and falls by the same fee at the
verdict: split among the winners, the remainder burned, or all of it
burned when the jury fails or the panel reached neither verdict (T12). Credits are zeroed before
the transfer in `withdrawCredit`, and `nox_flow.burn` reverts unless the
balance drops by exactly the amount. The contract holds exactly `held`
plus `totalCredit`. Tests: `test_a_fake_machine_is_slashed_for_the_challenger`,
`test_a_genuine_machine_is_cleared_and_may_be_asked_again`,
`test_a_failed_jury_burns_the_fee`.

## T10 (Note) Guards, pairing and reentry

One open challenge per machine, none on a machine with no bond or while
too few machines can be drawn; at most 2^32 challenges per machine, each
on a distinct jury subject. `_open` writes the challenge, the count and
`held` before it calls the jury. `challenge`, `audit`, `onVerdict` and
`withdrawCredit` are `@nonreentrant`. Only the jury delivers a verdict,
and only for a jury this contract opened. Tests:
`test_one_open_challenge_per_machine`,
`test_no_challenge_without_bond_or_jury`, `test_only_the_jury_delivers`,
`test_a_challenge_the_bond_does_not_name_is_refused`,
`test_one_audit_per_epoch_and_only_in_its_window`,
`test_no_audit_without_draw_weight`,
`test_the_bond_admits_with_no_list_and_its_challenge_slashes`.

## T11 (Note) Which tests use stubs

`test_tpm_challenge.py` and `test_tpm_audit.py` run against
`tpm_bond_stub.vy` and `jury_stub.vy`, whose `sample` returns one
machine. `test_tpm_split_panel.py`, `test_tpm_key_moves.py` and
`test_tpm_audit_world.py` run the real bond, jury and TPM challenge
together (`tpm_world_kit.py`): a challenge goes through a drawn panel to
its verdict, and the audit draws by weight in the tree of the epoch
start, checked against a model written from the specification.

## T12 (Medium, fixed) A minority of not-genuine votes slashed a genuine machine

Found by the independent review of the TPM challenge. The jury gives a
TPM challenge one bit, GENUINE, set only by three revealed votes, and
`onVerdict` slashed on any outcome without it. Two jurors who voted not
genuine, against two who voted genuine and one silent, slashed the
machine; with two silent, one such juror did. Jurors who cannot reach a
machine vote not genuine, so honest jurors alone could do it, and an
attacker needed two seats of five and one silent juror instead of three.
The challenger took half the bond.

A slash now needs three jurors who voted not genuine: `onVerdict` counts
the winners the jury hands it, one entry a juror who voted with the
outcome, against `SLASH_VOTES` (3, the same three the GENUINE bit needs).
A panel that reaches neither decides nothing: the whole fee is burned,
the bond stays, and the machine may be challenged again. The appeal path
hands over the winners of the final panel, so it holds the same rule. No
juror vote changes: genuine is still 1 and not genuine 0. Tests:
`test_a_split_panel_slashes_nobody_and_burns_the_fee` (three vote
patterns), `test_three_not_genuine_votes_slash_for_the_challenger`,
`test_three_genuine_votes_clear_the_machine`
(`tests/test_tpm_split_panel.py`, on the real bond, jury and TPM
challenge), and `test_fewer_than_three_not_genuine_votes_slash_nothing`
(`tests/test_tpm_challenge.py`).

What remains is in the jury: a juror whose vote differs from the outcome
forfeits its seat lock to those who match it, so in a split panel the
jurors who voted genuine still lose their seat locks to the minority,
though no machine is slashed.

## T13 (Low) The owner of a fake takes each fresh id first

The next id of a key is known before the verdict that frees it, and
`register` has no delay and no priority. The owner of a fake can
register the fresh id in the block of the verdict and challenge it at
once, so the real owner is refused (`"pending"`) and is never the
challenger who takes half. Each round of at least four days costs the
attacker half a bond less its share of the other half, and a fee. A
start in a contested state, with no rights until a panel finds the
registrant genuine, would give the real TPM priority; it is not applied.

## T14 (Low) A machine that keeps no draw weight is never audited

The audit samples draw weight. A machine with none, because its owner
tops up its bond before each warmup ends or keeps less than a seat lock
free, is active and can sell work, and the audit never draws it. Only a
paid challenge reaches it.

## T15 (Note) Smaller points of the independent review

- A machine slashed while seated on a panel can still commit and reveal
  its vote there, with nothing at stake (a matter of the jury).
- The slash share a fake earned from other slashes goes to its owner
  inside the slash that ends it.
- NOX sent to the contract by a plain transfer is in neither `held` nor
  a credit, and no path moves it.
