# NoxJury specification

NoxJury has no owner, timelock, guardian, pause or settable parameter. Only
the settlement and the clients fixed at construction open panels, and each
is told its panels' verdicts through `onVerdict`. Its only NOX is appeal
deposits and the credit they become.

## open and draw

- `open(subjectKind, subjectId, exclude)`: at most 9 exclusions; `juryId =
  keccak256(JURY_TAG, chainid, jury, subjectKind, subjectId, 0)` must be
  new; `drawBlock = block.number + DRAW_DELAY`, or the same delay into the
  next bond epoch (7,200 blocks) when the current one ends first. The
  panel joins the draw queue; a redraw or an appeal joins it again.
- `draw`: anyone, for the panel at the head of the queue (`NotFirst`
  otherwise), once `block.number > drawBlock`. Outside the epoch of the
  draw block, or once that hash is no longer readable, `drawBlock` moves
  forward and nothing else happens. Otherwise the seat is `seatLock()`
  and, for up to 64 tries, `keccak256(seed, t) % drawWeight` picks a
  machine by warmed bond weight as it stood when the epoch began, where
  `seed = keccak256(blockhash, juryId, round)`; an excluded, already
  seated or not `drawable` machine is skipped, and each juror is seated
  through `bond.seat`. Nothing done once the seed is public moves the
  seats (review J1). The head of the queue moves on; with fewer than 5
  seated, the seats are released and the panel fails at once.
- Jury minimum (J2): `juryReady()` asks the bond whether its `drawCount()`,
  the machines with draw weight when the epoch began less every one that
  lost it since, is at least `MIN_JURY_MACHINES` (25). A draw seats only
  while `drawCount()` is at least its exclusions plus `MIN_DRAWABLE` (11),
  and prunes every machine it samples that is not drawable.
  The settlement `buyEscrowed`, `challengeScore` and bounty `post`, the
  registry `challenge` and the proof bounty posts refuse with "too few
  machines" otherwise; a panel already open is drawn as before and, short
  of five seats, fails into its refund. Each weight lies in `[minBond, 6
  minBond]`, so one machine holds at most 1/5 of the draw among 25, and up
  to 6/16 (37.5%) of what is left to a panel that excluded 14 of 25, still
  one seat of five. Release liveness is checked at draw time, like the
  exclusions.

## Votes

`commitVote` before `commitEnd` (2 days after the draw) and `revealVote`
until `revealEnd` (2 days later), each sent by the operator of the juror. The
commit is `keccak256(juryId, machineId, vote, salt)` and the reveal must
open it.

## resolve

Anyone, after `revealEnd` or once all five revealed.
- Fewer than 3 reveals: the seats are released and every juror that did
  not reveal forfeits its seat. Round 0 reopens as round 1 with a new draw
  block; any other round fails and its client is told at once.
- Otherwise bit i of the 8-bit outcome is set when at least 3 reveals set
  it. The winners are the owners of jurors whose revealed vote equals the
  outcome. The verdict of a first panel waits `APPEAL_WINDOW` with its seats
  still locked; `finalize`, callable by anyone after that, settles the
  seats against the verdict and tells the client.

When a verdict is final, or a panel fails for want of reveals, every juror
of the panel that did not reveal, or revealed other than the final
outcome, forfeits up to its seat lock from free bond through
`NoxMachineBond.forfeit`, and the jurors that kept their seats share it.

## appeal

Anyone, once per first panel, before its `appealEnd`. The appellant
deposits `APPEAL_SEATS * seatLock()`. An appeal panel (round 2) is opened
for the same subject, excluding the first panel exclusions and its five
jurors; it is drawn and voted as any panel and never redrawn. Its verdict
is final:
- upheld: the deposit is credited in equal shares to the appeal panel
  winners, remainder to the first of them, or to the appellant when there
  is no winner;
- reversed: the deposit is credited back to the appellant, and the
  client is told the appeal outcome and winners;
- appeal panel failed: the deposit is credited back and the first verdict
  stands.

The seats of the first panel are then settled against the final verdict, so a
reversal charges the first majority. `withdrawCredit(to)` pays the
the jury credit of caller.
