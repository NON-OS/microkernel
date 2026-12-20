# Internal review of NoxJury: scope and method

This page covers what the review of NoxJury read, how it read it, the
external surface, and what stays open or assumed.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Re-read | a second pass, before this tree was published: `NoxJury.vy`, `jury_state.vy`, `jury_draw.vy`, `draw` in `jury_verdict.vy`, and the bond draw (`bond_draw.vy`, `seat`, `drawable`, `prune`) |
| Files | `nox/vyper/src/NoxJury.vy`, `jury_state.vy`, `jury_draw.vy`, `jury_seats.vy`, `jury_votes.vy`, `jury_verdict.vy`, `jury_appeal.vy` (752 lines), and the bond views and calls it uses (`seatLock`, `drawWeight`, `sample`, `drawable`, `seat`, `prune`, `drawCounts`, `forfeit`, `ownerOf`, `operatorOf`) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Jury.lean`, `DrawEpoch.lean`, `DrawCap.lean`, `DrawCount.lean`; `nox/vyper/docs/specification-jury.md` |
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
| `draw(jid, header)` | anyone, after the draw block, for the oldest panel queued | seeded by the mix of the draw block, proved by `header`, or after 128 blocks by its hash; in the epoch of the draw block: five distinct machines drawable at the epoch start seated, or the jury fails; past that epoch or 256 blocks, the draw block moves |
| `juryReady`, `drawCount` | views | whether new jury work may start: at least 25 machines with draw weight |
| `commitVote`, `revealVote` | the operator of a seated machine | commit before `commitEnd`, reveal in [commitEnd, revealEnd) |
| `resolve(jid)` | anyone, after `revealEnd` or once all five revealed | verdict by bit majority of 3; under 3 reveals redraws once, then fails |
| `appeal(jid)` | anyone, inside the appeal window, with a deposit of five seat locks | a second panel that excludes the first |
| `finalize(jid)` | anyone, after the appeal window | the client is told the verdict |
| `withdrawCredit(to)` | a credit holder | credit sent |

## Open

- None of the draw. The residual of
  [J10](NoxJury-findings-votes.md#j10-high-fixed-the-builder-of-the-draw-block-seated-the-jury)
  is a stated assumption: some party draws with a proof within 128
  blocks.

## Residual assumptions

- The EVM blockhash rule (256 blocks) and keccak-256 as specified.
- A block hash is the keccak of the RLP header, and the mix is field 13
  of it, as from London to Osaka; if that changes, draws wait 128 blocks
  for the hash seed.
- Some party draws with a proof within 128 blocks of a draw block.
- The bond implements `seat`, `forfeit` and the draw tree as its own
  review states.
- A majority of bonded stake is genuine machines with honest jurors
  (`NoxMachineBond.md` B8).
