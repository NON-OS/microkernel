# Internal review: NoxJury

Internal code review. See `docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Commit | `ebb52b99e3` (kernel-full main) |
| Files | `src/NoxJury.vy`, `jury_state.vy`, `jury_draw.vy`, `jury_seats.vy`, `jury_votes.vy`, `jury_verdict.vy`, `jury_appeal.vy` (752 lines), and the bond views and calls it uses (`seatLock`, `drawWeight`, `sample`, `freeBond`, `isActive`, `lock`, `forfeit`, `ownerOf`, `operatorOf`) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Jury.lean`; `docs/specification-jury.md` |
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
| `open(kind, subject, exclude)` | a paired client only | panel opened; draw block fixed 5 blocks ahead |
| `draw(jid)` | anyone, after the draw block | five distinct eligible machines seated and their seat lock locked, or the jury fails |
| `commitVote`, `revealVote` | the operator of a seated machine | commit before `commitEnd`, reveal in [commitEnd, revealEnd) |
| `resolve(jid)` | anyone, after `revealEnd` or once all five revealed | verdict by bit majority of 3; under 3 reveals redraws once, then fails |
| `appeal(jid)` | anyone, inside the appeal window, with a deposit of five seat locks | a second panel that excludes the first |
| `finalize(jid)` | anyone, after the appeal window | the client is told the verdict |
| `withdrawCredit(to)` | a credit holder | credit sent |

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### J1 (Medium) Draw weight can be removed after the seed is public

The draw uses mutable weight after the seed becomes public. This can mix the draw with changes in eligibility and compromise seat selection. Bind each draw to a committed eligibility and weight snapshot, and test that changes after the commitment do not change the selected seats.

### J2 (Medium) A draw that cannot seat five fails the jury at once

`draw` fails the jury, with no penalty and no redraw, when 64 samples do
not find five distinct, active, unexcluded machines with a free bond of
at least the seat lock. On a young network with few bonded machines,
every jury fails. A failed order jury refunds the buyer
(`NoxWorkSettlement` W4), a failed bounty jury returns the pot to the
poster, and a failed score challenge returns the deposit. The OS and the
release notes should state the number of eligible machines below which
contests decide for the party who opened them.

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

### J5 (Note) The seed moves only if nobody draws for 256 blocks

When the draw block is more than 256 blocks old, its hash is no longer
readable and the draw block moves forward. A party that dislikes the
coming draw can only re-roll it if no one, including the other party,
calls `draw` for 256 blocks. Besides J1, a block proposer chooses
whether to publish the draw block, as with any blockhash seed.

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

## Open

- J1 needs a contract change and an owner decision before deployment.
- J2 needs a stated minimum of eligible machines in the OS and the
  release notes.

## Residual assumptions

- The EVM blockhash rule (256 blocks) and keccak-256 as specified.
- The bond implements `lock`, `forfeit` and the draw tree as its own
  review states.
