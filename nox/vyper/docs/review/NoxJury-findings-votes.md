# Internal review of NoxJury: seats, votes, appeals and the draw block

This page holds findings J3 to J8 and J10. The severity scale is on
[the first findings page](NoxJury-findings-draw.md#findings).

## J3 (Note) Five distinct seats, the subject excluded

`_excluded` skips machines on the exclusion list and machines already
seated, so one machine never holds two seats. An order dispute excludes
the machine of the listing; a bounty excludes its claimants; an appeal
excludes the first panel as well (up to 14 machines). Test:
`test_draw_seats_five_distinct_and_locks`.

## J4 (Note) A juror who does not reveal loses the seat lock

A seated machine that does not reveal is among the losers in every
outcome, including a round under quorum, and `bond.forfeit` takes its
seat lock for the jurors who kept. Making a jury fail by withholding
reveals costs at least three seat locks per round, two rounds in a row.
Tests: `test_majority_verdict_and_forfeit`,
`test_no_quorum_redraws_then_fails`.

## J5 (Note) The seed moves only if nobody draws in time

When the draw block is more than 256 blocks old, or the bond epoch of
the draw block has ended, the draw block moves forward. A party that
dislikes the coming draw can only re-roll it if no one, including the
other party, calls `draw` in that time. The seed is the mix of the
draw block, which its builder cannot choose (J10); the proposer of the
slot before it can withhold its block, one bit at the cost of that
block.

## J6 (Note) Votes

A commit is `keccak256(abi_encode(jid, machine, vote, salt))`, accepted
once per seat from the operator of the machine before `commitEnd`;
reveals open only at `commitEnd`, so no reveal is visible while commits
are open. The outcome takes each of the 8 vote bits by a majority of 3.
Test: `test_verdict_matches_spec`, and `tests/test_differential_jury.py`
against the Lean model.

## J7 (Note) Appeals and rounding

An appeal deposits five seat locks. It is returned when the appeal panel
fails, reverses the decision, or has no winners; otherwise it is split
among the appeal winners, the remainder to the first. Test:
`test_appeal`.

## J8 (Note) Pairing and reentry

Only the clients fixed at construction may open a panel
(`test_only_paired_opener`, `test_pairing_refused`). `draw`, `resolve`,
`appeal`, `finalize` and `withdrawCredit` are `@nonreentrant`; the votes
make only a static call to the bond. The verdict callback goes to the
client that opened the panel and to no other address.

## J10 (High, fixed) The builder of the draw block seated the jury

Found when the audit seed of the TPM challenge (its T1) was bounded: the
same lever held here, and a panel decides more than an audit. The seed
was `blockhash(drawBlock)`, five blocks after the panel opened, and the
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
Fix (`block_mix.vy`): the seed is the RANDAO mix of the draw block
(`prevrandao`, field 13 of its header), proved by the caller of
`draw(jid, header)` with the RLP header of the block, which must hash to
`blockhash(drawBlock)`, be one whole list and carry a zero difficulty.
The builder of the block cannot choose the mix; the proposer of the slot
before it can only withhold its block, one bit at the cost of that
block. For `PROOF_BLOCKS` (128) after the draw block only a proof seeds
the draw; after that only the hash does, with no header, so no caller
picks between two seeds, and a fork that changes how a block hash is
formed delays each draw by 128 blocks instead of stopping every jury.
On the real bond, jury and TPM challenge (`tests/test_jury_draw_grind.py`):

- the builder grinds a header whose hash would seat three of its
  machines, in under 1,000 tries, and the draw seats the panel of the
  mix; the genuine machine stands
  (`test_the_builder_grinds_the_hash_and_the_mix_seats_the_jury`);
- eight headers with eight hashes seat one panel
  (`test_every_header_the_builder_can_build_seats_the_same_panel`);
- no hash seed while a proof is due, and no proof after
  (`test_no_hash_seed_while_a_proof_is_due_and_no_proof_after`).

What is left: a party that keeps every proof out of 128 blocks, by
censorship or because no one draws, seats its panel with the ground hash
(`test_a_party_that_keeps_out_every_proof_seats_its_panel`). Any machine,
the accused and every juror among them, can draw with a proof from the
first block after the draw block. `tests/test_block_mix.py` holds the
parse to an independent RLP decoder, and to headers anvil mines from
Cancun to Osaka and mainnet headers read through a fork; each of seven
mutations of `block_mix.vy` fails a test.
