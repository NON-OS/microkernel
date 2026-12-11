# Economics

Where NOX flows in the Solidity reference contracts, what their treasury
receives, and what a jury capture costs. The arithmetic is checked by the
tests or the commands named beside it. No figure here is a forecast of
price, demand or volume.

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

## Wash trading

A machine that buys its own paid listing for price `p` pays fee `f`, gets
back `p - f` as payout and at most the whole creator pool share of its fee,
`0.2 f`. Each wash purchase loses at least `0.8 f`
(`test_washBuyingRecoversAtMostAFifthOfTheFee`).

## Jury capture

An attacker needs 3 of the 5 seats of a panel. Seats go to distinct machines
drawn by warmed bond, so it needs share `q` of warmed bond, which means
locking `q / (1 - q)` times the honest bond for at least the 7-day warm-up
plus the 21-day exit, on at least 3 enrolled machines, and 6 to also win
an appeal panel, which excludes the first five.

With bond spread over many machines, the chance of 3 or more seats on one
panel is the binomial tail: 0.009 at `q` = 0.10, 0.058 at 0.20, 0.205 at
0.33 and 0.5 at 0.50
(`python3 -c "from math import comb; [print(q, round(sum(comb(5,k)*q**k*(1-q)**(5-k) for k in (3,4,5)),3)) for q in (0.1,0.2,0.33,0.5)]"`).

`python3 tools/capture_sim.py` draws as NoxJury does (64 tries, distinct
machines, the appeal excluding the first five) against 100 honest machines
of one `minBond` each, 100,000 trials per row, seed 1. These inputs are
chosen to show the shape of the curve. It prints rows for 3, 6 and 20
attacker machines; this table is a subset, and
`python3 tools/capture_sim.py --check` fails if a row differs from the run.

| q | attacker machines | first panel | first panel and appeal |
|---:|---:|---:|---:|
| 0.10 | 3 | 0.0026 | 0.0000 |
| 0.10 | 20 | 0.0079 | 0.0000 |
| 0.20 | 6 | 0.0369 | 0.0001 |
| 0.20 | 20 | 0.0528 | 0.0018 |
| 0.33 | 6 | 0.1483 | 0.0025 |
| 0.33 | 20 | 0.1902 | 0.0272 |
| 0.50 | 3 | 0.2598 | 0.0000 |
| 0.50 | 6 | 0.4101 | 0.0265 |
| 0.50 | 20 | 0.4807 | 0.1904 |

A captured first panel that an appeal reverses charges each of the
the majority of attacker jurors its seat, paid to the first panel minority
(`test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`). An
appeal that upholds a correct verdict costs the appellant `5 * seatLock`.

A captured verdict against an honest seller slashes it: the attacker, as
prover, takes half the bond and shares the other half by bond. A captured
verdict for a dishonest seller keeps an escrowed price that should have
been refunded. Capture is unprofitable while the bond needed for `q` = 0.33
over 6 machines costs more than the largest bond plus the largest escrow
open at once; the bond and settlement caps bound the second term.

## Slash share and forfeits

Half of a slashed bond is spread over the remaining active bond: a machine
holding fraction `w` of it gains `0.5 * w * b` when bond `b` is slashed.
A juror whose honest result differs from the final verdict forfeits its
seat like any other minority juror; the contract cannot tell the two apart.
