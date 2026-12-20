# Economics: where NOX goes

This page covers how the reference moves and holds NOX, the fee split, and
what its treasury receives.

## The Vyper set differs

The reference keeps a timelock and a treasury so the differential tests
can compare it with the Vyper set in `nox/vyper/src`, which is the set
meant for deployment. The Vyper set has no timelock, no treasury and no
setter:

- The fee is fixed at 10% of each payment (`fee_split.vy`). Of the fee,
  `fee * 3 / 10` is credited to the team address fixed at deployment,
  `fee / 5` to the creator pool and the rest to the work pool.
- What the reference credits its treasury beyond that share is burned
  with `burn` on $NOX through `nox_flow.burn`, which requires the balance
  to drop by exactly the amount: the remainders of jury fee, stake and
  share splits; the pot of a slash or forfeit when no bond is active; the
  fee of a failed release jury or of a release verdict with no named
  juror; and the jury fee of a sealed-tests proof bounty whose unsealed
  panel fails.
- The differential tests compare what the reference credits its treasury
  with what the Vyper set burns, as one figure.

## Token handling

- The reference contracts mint and burn nothing; every NOX paid out was
  paid in (I3).
- Value moves only through the ERC-20 `transferFrom` and `transfer`, in
  `lib/NoxFlow.sol`. A pull reverts `FeeCharged` unless the full amount
  arrives, and no zero amount is pulled or sent. No function is payable.
- NOX leaves only through `withdrawCredit` or `claimPool` (I4).
- A bond, a price, a fee, a stake and a deposit are all amounts of NOX, so
  a slash or forfeit pays the harmed side in the unit it paid, without a
  price oracle. The value of a bond in any other unit, and with it the cost
  of a capture, moves with the price of NOX; `minBond` and the caps are
  timelock parameters.

## Where NOX is held

| Held | Amount | For how long |
|---|---|---|
| Machine bonds | at least `minBond` per machine | while Active, plus 21 days after `requestExit` |
| Warming bond | every registration and top-up | 7 days before it has draw weight |
| Escrow | the price | the 3-day delivery window, or until a final verdict |
| Channels | the deposit | until `expiry + 1 day` |
| Settlement bounties | reward plus jury fee | until judged or lapsed |
| Proof bounties | reward plus jury fee | until judged |
| Release challenges | stake plus jury fee | until a final verdict |
| Score challenges | listing stake plus jury fee | until a final verdict |
| Appeal deposits | `5 * seatLock` | until the verdict of the appeal panel |

`seatLock` is `minBond / 10`. A seat, claim, listing stake or attestation
locks bond already deposited; it is not paid in.

## The fee

`feeBps` is at most 1000 and is set by the timelock. A settled sale,
channel payment or settlement bounty reward pays `fee = amount * feeBps /
10000`, split exactly (`check_feePartsSumExactlyToTheFee`):

| Part | Share | Paid to |
|---|---|---|
| treasury | `fee / 10` | treasury credit |
| creator pool | `fee * 2 / 10` | the creators of the epoch by fee their listings paid |
| work pool | the rest | the jurors of the epoch by seats on the winning side |

Pools are per 7-day epoch and claimable once it ends. An epoch pool with
no weight is never paid out. Jury fees, stakes, appeal deposits and proof
bounty rewards pay no protocol fee.

## What the reference treasury receives

- 10% of each fee, so at most 1% of fee-bearing volume at the 1000 bps cap.
- Division remainders of jury fee, stake and default splits.
- Jury fees of verdicts with no winning juror.
- The second half of a slashed bond when no active bond remains.
- The jury fee of a sealed-tests proof bounty whose unsealed panel fails.

The treasury address is fixed at deployment and receives only credit; no
contract pays it anything else.
