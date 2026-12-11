# NoxMachineBond specification

A machine is keyed by `machineId = keccak256(MACHINE_TAG, ekHash)`. Its
status is one of None, Active, Exiting, Closed or Slashed. `isActive` is
true only for an Active machine whose current release is published and not
revoked; only such a machine can take a lock.

## register and registerBound

Paused: refused. Anyone may send the call and pays the bond.
1. `operator` and `owner` are not zero.
2. `machineId` has status None, so a TPM that registered once, whatever
   happened since, is refused (`AlreadyRegistered`).
3. The enrolment leaf of `(ekHash, akX, akY)` proves, by OpenZeppelin
   sorted-pair Merkle proof, to a root the timelock accepted.
4. `amount >= minBond` and `totalBonded + amount <= cap`.
5. `refBlock` is below the current block and its hash is readable (the
   last 256 blocks).
6. The release is published and not revoked; the quote parses; its
   `extraData` equals the expected value; its PCR selection and digest
   give the release id; the P-256 signature by `(akX, akY)` over
   `sha256(quoteInfo)` verifies ([TPM-QUOTE.md](TPM-QUOTE.md)).
7. The machine is stored as Active with attestation 0, the bond starts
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

## Slash

The whole bond is taken: half, rounded down, is credited to the prover;
the rest is spread over every active bond through `accRewardPerBond`, or
credited to the treasury when no active bond remains. Locks are zeroed,
the status becomes Slashed, and the machine id can never register again.
Active and Exiting machines are slashable; others revert `NothingToSlash`.

- `proveEquivocation(a, sigA, b, sigB)`: anyone. Both Statements are signed
  by the operator of the machine (EIP-712 domain "NONOS Bond", version 1) and
  share machine, kind, subject and seq with different bodies.
- `proveContradiction(s, sig)`: anyone. A signed Statement names an
  attestation number the machine never made, or a release that attestation
  did not prove.
- `slashFor(machineId, prover)`: the settlement, the jury or a client,
  after a jury rules against the machine.

A machine share of slashes and forfeits is moved into its owner credit
on every change to its bond and by `claimRewards`. An Exiting machine earns
no further share.

## forfeit

Only the jury. For each losing juror it takes its seat: the part locked
now, warming bond first, then draw weight, and the part still owed as
debt, taken when bond frees. A Slashed or Closed machine gives nothing,
and the call never reverts on one. It releases the seats of the losers.

## seats (review J1)

The jury seats a juror with `seat(machineId, amount)` only when
`drawable`: Active when the bond epoch began, on a live release, with
free bond at the epoch start covering this seat and the seats already
reserved on it in the epoch. The seat locks what is free now and records
the rest as owed; `unseat` releases owed first, then the lock. Bond that
frees pays owed, then debt (`settleOwing`, anyone, and on every unlock
and unseat). `lock` takes only bond neither locked nor owed; the jury
does not lock or unlock; `withdrawBond` needs nothing owed. Each machine
keeps one word of its epoch-start free bond, status and seats, written
before any change in a later epoch, and the draw tree reads every node as
the epoch began.

Draw weight (J2): a machine weighs `min(warmed bond, DRAW_CAP_MULT *
minBond)` (`DRAW_CAP_MULT` = 6) while Active with warmed bond at least
`minBond`, free bond at least the seat lock and its release live, and
nothing otherwise; `_sync` brings its slot, and the count of slots with
weight, to that value after every change of status, bond, warming, locks,
owing or release, and on `prune(machineId)`, which anyone may call. `drawn`
is each weight now; `drawCount` is the count as the epoch began less every
slot that lost its weight since, and `juryReady` is `drawCount() >=
MIN_JURY_MACHINES` (25). A revoked release keeps its machines in the count
until each is pruned. This reference has no genesis period, so it keeps no
genesis class; the Vyper set counts that class in the jury. A later `setMinBond` (this
reference only; the Vyper bond fixes `minBond`) takes effect on each
machine at its next change.
The total is credited in equal shares to the winning addresses; the
remainder, or all of it with no winners, is spread over active bond.

## Releases and enrolment roots

`publishRelease` (timelock) sets `releases[keccak256(IMAGE_TAG,
pcrSelectHash, pcrDigest)]` to published and not revoked; publishing a
revoked release again restores it. `revokeRelease` (timelock or guardian)
marks a published release revoked and moves no funds. `setEnrolRoot`
(timelock) accepts or withdraws a root.
