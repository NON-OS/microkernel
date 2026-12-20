# NoxMachineBond specification: slash, forfeit, seats and releases

This page covers how a bond is slashed or forfeited, how the jury seats a
juror against it, and how releases are published and revoked.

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

## Releases

`publishRelease` (timelock) sets `releases[keccak256(IMAGE_TAG,
pcrSelectHash, pcrDigest)]` to published and not revoked; publishing a
revoked release again restores it. `revokeRelease` (timelock or guardian)
marks a published release revoked and moves no funds.
