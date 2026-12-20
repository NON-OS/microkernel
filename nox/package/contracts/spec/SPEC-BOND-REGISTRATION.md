# NoxMachineBond specification: registration, bond and locks

This page covers how a machine registers and reattests, how much bond it
holds and for how long, and how locks take it.

## register and registerBound

Paused: refused. Anyone may send the call and pays the bond.
1. `operator` and `owner` are not zero.
2. `machineId` has status None, so a TPM that registered once, whatever
   happened since, is refused (`AlreadyRegistered`).
3. `amount >= minBond` and `totalBonded + amount <= cap`.
4. `refBlock` is below the current block and its hash is readable (the
   last 256 blocks).
5. The release is published and not revoked; the quote parses; its
   `extraData` equals the expected value; its PCR selection and digest
   give the release id; the P-256 signature by `(akX, akY)` over
   `sha256(quoteInfo)` verifies ([TPM-QUOTE.md](TPM-QUOTE.md)).
6. The machine is stored as Active with attestation 0, the bond starts
   warming, and `amount` is pulled from the caller and must arrive whole.

`register` expects `extraData` to be the quote nonce; `registerBound`
expects the BLAKE3 fold of the nonce with the posture it is given, and
emits `PostureAttested`. The posture is recorded, not judged.

## reattest and reattestBound

Paused: refused. Only the operator, only for an Active machine. The quote
is checked as above under the stored attestation key. A new attestation
number is appended (`attestedRelease(machineId, n)`) and becomes the
current release, so a machine whose release was revoked becomes eligible
again by re-attesting to a live one.

## Bond size, warm-up and exit

- `topUpBond`: paused: refused. Anyone, for an Active machine, within the
  cap. The amount joins the slash-share base at once and starts warming;
  every top-up restarts the wait for all of the machine warming bond
  (`warmAt = now + WARMUP`).
- `warm`: anyone, for an Active machine, once `now >= warmAt`, moves all
  of its warming bond into the draw tree. Before then it reverts
  `NotWarm(warmAt)`, and with nothing warming `NothingWarming`.
- `requestExit`: the owner of the machine, for an Active machine. The machine draw
  weight and warming bond leave the draw and the slash-share base, its
  status becomes Exiting and `exitAt = now + EXIT_DELAY`. It can take no
  new lock and stays slashable.
- `withdrawBond`: the machine owner, once Exiting, `now >= exitAt` and nothing is
  locked. The bond is credited to the owner of the machine and the machine becomes Closed.
- `withdrawCredit(to)`: sends the whole credit of the caller to `to`, which must
  not be zero.

None of `warm`, `requestExit`, `withdrawBond`, `claimRewards` or
`withdrawCredit` can be paused.

## Locks

`lock` and `unlock` are callable by the settlement, the jury and the
clients fixed at construction (the release registry and the proof bounty).
`lock` needs an eligible machine with `bond - locked >= amount`. `unlock`
of a slashed machine does nothing, since the slash voided its locks.
