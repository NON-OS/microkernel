# NOX work settlement: the jury

The third contract of [SPEC.md](SPEC.md), which gives the parameters and
the other two contracts it works with.

**open** (settlement only).
- `juryId` comes from the subject and its round.
- `drawBlock = block.number + DRAW_DELAY`.
- An exclusion set is recorded: the subject machine and any claimants.

**draw.** Anyone may call it once `block.number > drawBlock`.
- If `blockhash(drawBlock)` is zero, more than 256 blocks have passed, so
  the draw block moves forward and nothing else happens.
- Otherwise the seed is `keccak(blockhash, juryId)`. Five distinct machines
  are sampled from the bond-weighted tree, skipping:
  - excluded machines;
  - machines without `seatLock` free.
- Each juror `seatLock` is locked.
- After 64 tries, the jury fails if it does not have five jurors.

**commitVote** and **revealVote.** Each is sent by the juror operator
within its window. The reveal must match the commit.

**resolve.** Anyone may call it after the reveal window, or once all five
have revealed.
- **Outcome:** bit i passes when ≥ 3 reveals set it.
- **Majority jurors:** those whose revealed vote equals the outcome. Each
  earns one work-pool unit for the epoch and an equal share of the jury
  fee.
- **Too few reveals:** with fewer than 3, the seats are released and every
  juror that did not reveal forfeits its seat lock (below). Round 0 then
  reopens as round 1; in round 1, the jury fails and its client is told at
  once.
- **A verdict waits.** The seats stay locked, and the client is not told
  until the verdict is final: after `APPEAL_WINDOW` with no appeal, by
  anyone calling `finalize`, or when the appeal panel resolves.

**Forfeits.** When the verdict of a panel is final, or it fails for want of
reveals, its seats are released and every juror of that panel that did not
reveal, or revealed other than the final verdict, forfeits up to its seat
lock from its free bond (`NoxMachineBond.forfeit`, jury only). The total is
credited in equal shares to the panel jurors that kept their seats; the
remainder, or all of it when none did, goes to every active bond. The
machine stays registered; a slashed or exited machine gives nothing, and a
forfeit never reverts a verdict. Forfeited bond comes off warming bond
first, then off the draw tree.

**appeal.** Anyone, within `APPEAL_WINDOW` of a verdict, once per panel.
- Pulls `APPEAL_SEATS × seatLock` from the appellant into the jury (the jury
  must be fee exempt).
- Opens an appeal panel for the same subject (round 2), excluding the first
  panel exclusions and its five jurors. It is drawn, voted and resolved as
  any panel, but never redrawn.
- Its verdict is final. Upheld: the deposit is credited in equal shares to
  the majority of the appeal panel (to the appellant when there is none).
  Reversed: the deposit is credited back to the appellant and the client is
  told the appeal outcome and majority. If the appeal panel fails, the
  deposit is credited back and the first verdict stands.
- The seats of the first panel are then charged against the final verdict, so a
  reversal charges the first majority and rewards the first minority.
- `withdrawCredit(to)` pays out jury credit. The jury holds only deposits
  and credit (I21).
